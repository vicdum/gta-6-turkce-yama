//! Platform-independent GTA VI hybrid CText::Get + PRD0 translation core (v4.0.0).
//!
//! Shared by both:
//! - Windows native `.dll` / `.asi` loader (`src/win.rs` — VODKA, LARP, LMB, VIctory, ViceHook)
//! - Linux native PengVIn ABI v1 `.so` mod (`src/pengvin.rs` — PengVIn)

use std::collections::{HashMap, HashSet};
use std::convert::TryInto;
use std::fs::{self, File};
use std::io::{BufRead, BufReader, Read};
use std::path::PathBuf;
use std::time::Instant;

pub const LOADER_VERSION: &str = "4.0.0";

/// Known `CText::Get` RVA in `game_scarlett_master.exe` (build 1.0.2.1, ImageBase `0x140000000`).
pub const CTEXT_GET_DEFAULT_RVA: usize = 0x0375_D280;
/// Original 7-byte prologue of `CText::Get` (`push rsi; push rdi; push rbx; sub rsp, 0x40`).
pub const CTEXT_GET_PROLOGUE_7: [u8; 7] = [0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x40];
/// Unique body prefix right after the 7-byte prologue (`xor r9d,r9d; xor esi,esi; call rel32`).
const CTEXT_BODY_P1: [u8; 6] = [0x45, 0x31, 0xC9, 0x31, 0xF6, 0xE8];
/// Unique body suffix right after the 4-byte `call rel32` displacement (offset `+17..+34`).
const CTEXT_BODY_P2: [u8; 17] = [
    0x48, 0x85, 0xC0, 0x74, 0x29, 0x48, 0x8D, 0x5C, 0x24, 0x20, 0x48, 0x89, 0xC7, 0x48, 0x89, 0xD9,
    0xE8,
];
/// Pattern string (offset `+7..+34`) for `host->memory.find_pattern` (matches even when bytes
/// `0..7` were already patched with an `E9 rel32` hook by `pengvin_menu` or another mod).
#[allow(dead_code)]
pub const CTEXT_GET_BODY_PATTERN: &str =
    "45 31 C9 31 F6 E8 ?? ?? ?? ?? 48 85 C0 74 29 48 8D 5C 24 20 48 89 C7 48 89 D9 E8";

/// Returns `true` if `bytes` (at least 34 bytes starting at function entry) matches the unique
/// `CText::Get` body at offsets `+7..+34` (tolerant of an existing `E9` hook in `0..7`).
#[inline]
pub fn matches_ctext_get_body(bytes: &[u8]) -> bool {
    bytes.len() >= 34 && bytes[7..13] == CTEXT_BODY_P1 && bytes[17..34] == CTEXT_BODY_P2
}

/// Scans an executable `.text` buffer for `CText::Get` and returns its entry offset (`pos - 7`).
pub fn find_ctext_get_in_slice(buf: &[u8]) -> Option<usize> {
    if buf.len() < 34 {
        return None;
    }
    let last = buf.len() - 27;
    let mut i = 7usize;
    while i <= last {
        if buf[i] == CTEXT_BODY_P1[0]
            && buf[i..i + 6] == CTEXT_BODY_P1
            && buf[i + 10..i + 27] == CTEXT_BODY_P2
        {
            return Some(i - 7);
        }
        i += 1;
    }
    None
}

pub const PRD0_MAGIC_AND_VER: u64 = 0x0000_007A_5052_4430; // "0DRP" + u32(0x7a)
pub const SEC_ENTRIES: u32 = 0xA847_8889;
pub const SEC_HEADER: u32 = 0x9933_1089;
pub const SEC_HASHTABLE: u32 = 0x0000_0101;
pub const SEC_STRINGS: u32 = 0x0000_0010;

pub const TRBIN_MAGIC: &[u8; 4] = b"TRB1";
pub const FNV1A_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
pub const FNV1A_PRIME: u64 = 0x0000_0100_0000_01b3;

pub const MAX_MAPPED_SCAN_SIZE: usize = 256 * 1024 * 1024;

#[cfg(feature = "embedded-pack")]
static EMBEDDED_TRBIN: &[u8] = include_bytes!("../release/gta6_tr.trbin");

pub trait LogSink {
    fn log(&self, msg: &str);
}

pub trait MemAccess {
    fn read(&self, addr: usize, out: &mut [u8]) -> bool;
    fn write(&self, addr: usize, data: &[u8]) -> bool;

    /// Fast guarded read for small header/signature checks (SEH on Windows,
    /// `run_guarded` or `host->memory.read` on Linux).
    fn read_fast(&self, addr: usize, out: &mut [u8]) -> bool {
        self.read(addr, out)
    }

    /// Fast guarded in-place copy for shorter/equal translations.
    fn fast_copy_in_place(&self, dst: usize, src: *const u8, len: usize) -> bool {
        let slice = unsafe { std::slice::from_raw_parts(src, len) };
        self.write(dst, slice)
    }
}

#[inline]
pub fn fnv1a_64(bytes: &[u8]) -> u64 {
    let mut h = FNV1A_OFFSET;
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(FNV1A_PRIME);
    }
    h
}

#[inline]
pub fn read_u32(buf: &[u8], off: usize) -> u32 {
    u32::from_le_bytes(buf[off..off + 4].try_into().unwrap())
}

#[inline]
pub fn read_u64(buf: &[u8], off: usize) -> u64 {
    u64::from_le_bytes(buf[off..off + 8].try_into().unwrap())
}

fn parse_json_str(b: &[u8], pos: &mut usize) -> Option<String> {
    if *pos >= b.len() || b[*pos] != b'"' {
        return None;
    }
    *pos += 1;
    let mut out = String::new();
    while *pos < b.len() {
        let ch = b[*pos];
        *pos += 1;
        if ch == b'"' {
            return Some(out);
        }
        if ch == b'\\' && *pos < b.len() {
            let esc = b[*pos];
            *pos += 1;
            match esc {
                b'"' => out.push('"'),
                b'\\' => out.push('\\'),
                b'/' => out.push('/'),
                b'n' => out.push('\n'),
                b'r' => out.push('\r'),
                b't' => out.push('\t'),
                b'u' if *pos + 4 <= b.len() => {
                    if let Ok(hex_str) = std::str::from_utf8(&b[*pos..*pos + 4]) {
                        if let Ok(code) = u32::from_str_radix(hex_str, 16) {
                            if let Some(c) = char::from_u32(code) {
                                out.push(c);
                            }
                        }
                    }
                    *pos += 4;
                }
                other => out.push(other as char),
            }
        } else {
            let start = *pos - 1;
            let mut end = start + 1;
            while end < b.len() && (b[end] & 0xC0) == 0x80 {
                end += 1;
            }
            if let Ok(s) = std::str::from_utf8(&b[start..end]) {
                out.push_str(s);
            }
            *pos = end;
        }
    }
    None
}

fn unescape_tsv(s: &str) -> String {
    if !s.contains('\\') {
        return s.to_string();
    }
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('t') => out.push('\t'),
                Some('n') => out.push('\n'),
                Some('r') => out.push('\r'),
                Some('\\') => out.push('\\'),
                Some(other) => {
                    out.push('\\');
                    out.push(other);
                }
                None => out.push('\\'),
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// Compact contiguous string table backed by a single leaked byte arena.
/// Maps `fnv1a_64(en_utf8) -> (offset_in_arena, byte_len_without_nul)`.
pub struct TranslationTable {
    pub map: HashMap<u64, (usize, u32)>,
    pub arena_base: usize,
    pub arena_len: usize,
}

impl TranslationTable {
    pub fn load(dirs: &[PathBuf], log: &dyn LogSink) -> Self {
        let t0 = Instant::now();
        let mut files: Vec<(u8, String, PathBuf)> = Vec::new();
        let mut seen_paths: HashSet<PathBuf> = HashSet::new();

        // Explicit priority order (higher priority overwrites lower priority):
        //   0: *.trbin (compiled binary pack)
        //   1: stage3_world*
        //   2: stage2_story*
        //   3: stage1_ui* / other *.tsv / *.json
        //   4: menu_tr_test.json
        //   5: settings_full_tr.json
        //   6: pause_menu_tr.json
        //   7: custom_tr.json / custom_tr.tsv (personal user overrides)
        fn classify_priority(lower: &str, in_subdir: bool) -> Option<u8> {
            if lower.ends_with(".trbin") {
                return Some(0);
            }
            let is_json = lower.ends_with(".json");
            let is_tsv = lower.ends_with(".tsv");
            if !is_json && !is_tsv {
                return None;
            }
            if !in_subdir
                && lower != "menu_tr_test.json"
                && !lower.ends_with("_tr.json")
                && !lower.ends_with("_tr.tsv")
            {
                return None;
            }
            if lower.starts_with("custom") {
                Some(7)
            } else if lower.starts_with("pause_menu") {
                Some(6)
            } else if lower.starts_with("settings") {
                Some(5)
            } else if lower == "menu_tr_test.json" {
                Some(4)
            } else if lower.starts_with("stage3") {
                Some(1)
            } else if lower.starts_with("stage2") {
                Some(2)
            } else {
                Some(3)
            }
        }

        for base_dir in dirs {
            if base_dir.as_os_str().is_empty() {
                continue;
            }
            let scan_dirs = [(base_dir.clone(), false), (base_dir.join("turkish"), true)];
            for (d, in_sub) in &scan_dirs {
                if let Ok(entries) = fs::read_dir(d) {
                    for entry in entries.flatten() {
                        let p = entry.path();
                        if !p.is_file() || !seen_paths.insert(p.clone()) {
                            continue;
                        }
                        let Some(name) = p.file_name().and_then(|n| n.to_str()) else {
                            continue;
                        };
                        let lower = name.to_ascii_lowercase();
                        if let Some(prio) = classify_priority(&lower, *in_sub) {
                            files.push((prio, lower, p));
                        }
                    }
                }
            }
        }
        files.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));

        let mut arena: Vec<u8> = Vec::with_capacity(1024 * 1024);
        let mut map: HashMap<u64, (usize, u32)> = HashMap::new();

        fn push_entry(
            map: &mut HashMap<u64, (usize, u32)>,
            arena: &mut Vec<u8>,
            hash: u64,
            tr_bytes: &[u8],
        ) {
            if tr_bytes.is_empty() || tr_bytes.len() > u32::MAX as usize - 1 {
                return;
            }
            let off = arena.len();
            arena.extend_from_slice(tr_bytes);
            arena.push(0); // NUL terminator for direct C-string pointer swap
            map.insert(hash, (off, tr_bytes.len() as u32));
        }

        fn parse_trbin_bytes(
            raw: &[u8],
            map: &mut HashMap<u64, (usize, u32)>,
            arena: &mut Vec<u8>,
        ) -> usize {
            if raw.len() < 16 || &raw[0..4] != TRBIN_MAGIC {
                return 0;
            }
            let count = read_u32(raw, 8) as usize;
            map.reserve(count);
            arena.reserve(raw.len());
            let mut pos = 16usize;
            let mut added = 0usize;
            for _ in 0..count {
                if pos + 12 > raw.len() {
                    break;
                }
                let h = read_u64(raw, pos);
                let len = read_u32(raw, pos + 8) as usize;
                pos += 12;
                if pos + len > raw.len() {
                    break;
                }
                push_entry(map, arena, h, &raw[pos..pos + len]);
                pos += len;
                added += 1;
            }
            added
        }

        #[cfg(feature = "embedded-pack")]
        {
            let added = parse_trbin_bytes(EMBEDDED_TRBIN, &mut map, &mut arena);
            log.log(&format!(
                "[LOAD] (prio=0) <embedded gta6_tr.trbin> -> {} entries",
                added
            ));
        }

        for (prio, lower, path) in &files {
            let mut added = 0usize;
            if lower.ends_with(".trbin") {
                if let Ok(raw) = fs::read(path) {
                    added = parse_trbin_bytes(&raw, &mut map, &mut arena);
                }
            } else if lower.ends_with(".tsv") {
                if let Ok(f) = File::open(path) {
                    let reader = BufReader::new(f);
                    for line in reader.lines().flatten() {
                        if line.is_empty() || line.starts_with('#') {
                            continue;
                        }
                        if let Some((en, tr)) = line.split_once('\t') {
                            let k = unescape_tsv(en);
                            let v = unescape_tsv(tr);
                            if !k.is_empty() && k != v {
                                push_entry(
                                    &mut map,
                                    &mut arena,
                                    fnv1a_64(k.as_bytes()),
                                    v.as_bytes(),
                                );
                                added += 1;
                            }
                        }
                    }
                }
            } else if lower.ends_with(".json") {
                let mut text = String::new();
                if File::open(path)
                    .and_then(|mut f| f.read_to_string(&mut text))
                    .is_ok()
                {
                    let slice = if let Some(idx) = text.find("\"translations\"") {
                        let rest = &text[idx..];
                        rest.find('{').map(|b| &rest[b..]).unwrap_or(text.as_str())
                    } else {
                        text.as_str()
                    };
                    let bytes = slice.as_bytes();
                    let mut i = 0usize;
                    let mut depth = 0i32;
                    while i < bytes.len() {
                        match bytes[i] {
                            b'{' => {
                                depth += 1;
                                i += 1;
                            }
                            b'}' => {
                                depth -= 1;
                                i += 1;
                                if depth <= 0 {
                                    break;
                                }
                            }
                            b'"' if depth == 1 => {
                                if let Some(key) = parse_json_str(bytes, &mut i) {
                                    while i < bytes.len() && bytes[i].is_ascii_whitespace() {
                                        i += 1;
                                    }
                                    if i < bytes.len() && bytes[i] == b':' {
                                        i += 1;
                                        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
                                            i += 1;
                                        }
                                        if i < bytes.len() && bytes[i] == b'"' {
                                            if let Some(val) = parse_json_str(bytes, &mut i) {
                                                if !key.starts_with('_')
                                                    && !key.is_empty()
                                                    && key != val
                                                {
                                                    push_entry(
                                                        &mut map,
                                                        &mut arena,
                                                        fnv1a_64(key.as_bytes()),
                                                        val.as_bytes(),
                                                    );
                                                    added += 1;
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            _ => i += 1,
                        }
                    }
                }
            }
            log.log(&format!(
                "[LOAD] (prio={}) {} -> {} entries",
                prio,
                path.file_name().and_then(|n| n.to_str()).unwrap_or("?"),
                added
            ));
        }

        // Leak the single contiguous arena permanently so all C-string pointers stay valid
        // for the entire game lifetime with ZERO per-string heap allocations.
        let arena_len = arena.len();
        let leaked = arena.into_boxed_slice();
        let arena_base = if arena_len > 0 {
            Box::leak(leaked).as_ptr() as usize
        } else {
            0
        };

        log.log(&format!(
            "[INFO] Ready: {} active hashes | {:.2} MB string arena | loaded in {} ms",
            map.len(),
            arena_len as f64 / (1024.0 * 1024.0),
            t0.elapsed().as_millis()
        ));

        Self {
            map,
            arena_base,
            arena_len,
        }
    }

    #[inline]
    pub fn get_cstr(&self, en_bytes: &[u8]) -> Option<(usize, usize)> {
        let &(off, len) = self.map.get(&fnv1a_64(en_bytes))?;
        Some((self.arena_base + off, len as usize))
    }

    #[inline]
    pub fn contains_ptr(&self, ptr: usize) -> bool {
        self.arena_len > 0 && ptr >= self.arena_base && ptr < self.arena_base + self.arena_len
    }

    /// Zero-allocation, single-pass C-string lookup for `CText::Get` hot-path detours.
    ///
    /// # Safety
    /// `ptr` must point to a readable NUL-terminated UTF-8 C-string returned by `CText::Get`.
    #[inline]
    pub unsafe fn translate_cstr_ptr(&self, ptr: *const u8) -> Option<*const u8> {
        let addr = ptr as usize;
        if addr < 0x1_0000 || self.contains_ptr(addr) {
            return None;
        }
        let mut h = FNV1A_OFFSET;
        let mut len = 0usize;
        while len < 4096 {
            let b = *ptr.add(len);
            if b == 0 {
                break;
            }
            h ^= b as u64;
            h = h.wrapping_mul(FNV1A_PRIME);
            len += 1;
        }
        if len == 0 || len >= 4096 {
            return None;
        }
        let &(off, _) = self.map.get(&h)?;
        Some((self.arena_base + off) as *const u8)
    }
}

#[derive(Clone, Copy)]
struct SectionDesc {
    ssize: u32,
    sptr: usize,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Prd0Sig {
    pub sec_ptr: usize,
    pub entry_count: usize,
    pub str0_sptr: usize,
    pub str0_ssize: u32,
    pub entry0_ptr: u64,
    pub last_entry_ptr: u64,
}

#[derive(Clone, Copy)]
pub struct RwRegion {
    pub base: usize,
    pub size: usize,
    /// 0 = Xbox XMem title arena, 1 = other anonymous private RW, 2 = small file-backed RW
    pub tier: u8,
}

pub struct HotZones {
    pub bands: HashSet<usize>, // 4 MiB bands (base >> 22)
    pub gigs: HashSet<usize>,  // 1 GiB virtual address slabs (base >> 30)
}

impl HotZones {
    pub fn new() -> Self {
        Self {
            bands: HashSet::new(),
            gigs: HashSet::new(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.gigs.is_empty()
    }

    pub fn record(&mut self, prd0_base: usize) {
        self.bands.insert(prd0_base >> 22);
        self.gigs.insert(prd0_base >> 30);
    }

    /// True if `r` overlaps any 1 GiB slab known to host live PRD0s.
    /// Deliberately scoped to 1 GiB slabs (not whole 16+ GiB AllocationBase pools)
    /// so hot scans stay in the ~10-25 ms range instead of sweeping unused GBs.
    pub fn is_hot_region(&self, r: &RwRegion) -> bool {
        let g0 = r.base >> 30;
        let g1 = r.base.saturating_add(r.size.saturating_sub(1)) >> 30;
        for g in g0..=g1 {
            if self.gigs.contains(&g) {
                return true;
            }
        }
        false
    }
}

fn read_cstr(mem: &dyn MemAccess, addr: usize, max_len: usize) -> Option<Vec<u8>> {
    let cap = max_len.min(4096);
    if cap == 0 {
        return None;
    }
    let mut buf = vec![0u8; cap];
    let mut got = 0usize;
    let mut chunk_sz = cap.min(256);
    while got < cap {
        let to_read = chunk_sz.min(cap - got);
        if !mem.read(addr + got, &mut buf[got..got + to_read]) {
            if got == 0 {
                return None;
            }
            break;
        }
        if let Some(nul) = buf[got..got + to_read].iter().position(|&b| b == 0) {
            buf.truncate(got + nul);
            return Some(buf);
        }
        got += to_read;
        chunk_sz = 512;
    }
    None
}

/// Fast zero-syscall check for already-tracked slots: prunes freed/overwritten slots
/// and patches reused slots immediately.
pub fn recheck_tracked_slots(
    mem: &dyn MemAccess,
    table: &TranslationTable,
    tracked: &mut HashMap<usize, Prd0Sig>,
    log: &dyn LogSink,
) -> (usize, usize) {
    let bases: Vec<usize> = tracked.keys().copied().collect();
    let mut updated = 0usize;
    let mut total_patched = 0usize;
    let mut dead: Vec<usize> = Vec::new();

    for base in bases {
        let mut magic_buf = [0u8; 8];
        if !mem.read_fast(base + 0x10, &mut magic_buf)
            || u64::from_le_bytes(magic_buf) != PRD0_MAGIC_AND_VER
        {
            dead.push(base);
            continue;
        }
        if let Some((is_new, n)) = try_patch_live_prd0(mem, base, table, tracked, log) {
            if is_new && n > 0 {
                updated += 1;
                total_patched += n;
            }
        }
    }
    for b in dead {
        tracked.remove(&b);
    }
    (updated, total_patched)
}

pub fn try_patch_live_prd0(
    mem: &dyn MemAccess,
    base: usize,
    table: &TranslationTable,
    tracked: &mut HashMap<usize, Prd0Sig>,
    log: &dyn LogSink,
) -> Option<(bool, usize)> {
    let mut hdr = [0u8; 0x58];
    if !mem.read_fast(base, &mut hdr) {
        return None;
    }
    if read_u64(&hdr, 0x10) != PRD0_MAGIC_AND_VER {
        return None;
    }

    let sec_ptr = read_u64(&hdr, 0x38) as usize;
    if sec_ptr < 0x1_0000 {
        return None;
    }

    let cnt_a = read_u32(&hdr, 0x48) as usize;
    let cnt_b = (read_u32(&hdr, 0x4C) & 0xFFFF) as usize;
    let sec_cnt = cnt_a.max(cnt_b);
    if !(4..=16).contains(&sec_cnt) {
        return None;
    }

    let mut sec_buf = [0u8; 16 * 16];
    let sec_slice = &mut sec_buf[..sec_cnt * 16];
    if !mem.read_fast(sec_ptr, sec_slice) {
        return None;
    }

    let mut entry_sec: Option<SectionDesc> = None;
    let mut has_hdr = false;
    let mut has_ht = false;
    let mut str_secs: Vec<SectionDesc> = Vec::new();

    for i in 0..sec_cnt {
        let sid = read_u32(sec_slice, i * 16);
        let ssize = read_u32(sec_slice, i * 16 + 4);
        let sptr = read_u64(sec_slice, i * 16 + 8) as usize;
        if ssize == 0 || ssize > 64 * 1024 * 1024 || sptr < 0x1_0000 {
            return None;
        }
        let desc = SectionDesc { ssize, sptr };
        match sid {
            SEC_ENTRIES => entry_sec = Some(desc),
            SEC_HEADER => has_hdr = true,
            SEC_HASHTABLE => has_ht = true,
            SEC_STRINGS => str_secs.push(desc),
            _ => {}
        }
    }

    let entry_sec = entry_sec?;
    if !has_hdr || !has_ht || str_secs.is_empty() || entry_sec.ssize % 16 != 0 {
        return None;
    }
    let entry_count = (entry_sec.ssize / 16) as usize;
    if entry_count == 0 || entry_count > 500_000 {
        return None;
    }

    let mut first_q_buf = [0u8; 8];
    let mut last_q_buf = [0u8; 8];
    if !mem.read_fast(entry_sec.sptr + 8, &mut first_q_buf) {
        return None;
    }
    let last_off = (entry_count - 1) * 16 + 8;
    if !mem.read_fast(entry_sec.sptr + last_off, &mut last_q_buf) {
        return None;
    }
    let first_q = u64::from_le_bytes(first_q_buf);
    let last_q = u64::from_le_bytes(last_q_buf);

    let pre_sig = Prd0Sig {
        sec_ptr,
        entry_count,
        str0_sptr: str_secs[0].sptr,
        str0_ssize: str_secs[0].ssize,
        entry0_ptr: first_q,
        last_entry_ptr: last_q,
    };
    if let Some(&prev) = tracked.get(&base) {
        if prev == pre_sig {
            return Some((false, 0));
        }
    }

    let in_str_pool = |addr: u64| -> bool {
        let a = addr as usize;
        table.contains_ptr(a)
            || str_secs
                .iter()
                .any(|s| a >= s.sptr && a < s.sptr + s.ssize as usize)
    };
    if !in_str_pool(first_q) {
        return None;
    }

    let mut entries_buf = vec![0u8; entry_sec.ssize as usize];
    if !mem.read(entry_sec.sptr, &mut entries_buf) {
        return None;
    }

    // Bulk-read each string section ONCE instead of 100k per-string read calls
    let mut str_bufs: Vec<Option<Vec<u8>>> = Vec::with_capacity(str_secs.len());
    for sec in &str_secs {
        let mut sbuf = vec![0u8; sec.ssize as usize];
        if mem.read(sec.sptr, &mut sbuf) {
            str_bufs.push(Some(sbuf));
        } else {
            str_bufs.push(None);
        }
    }

    let mut patched = 0usize;
    let mut entries_dirty = false;
    let mut final_first_q = first_q;
    let mut final_last_q = last_q;

    for i in 0..entry_count {
        let ptr = read_u64(&entries_buf, i * 16 + 8) as usize;
        if table.contains_ptr(ptr) {
            continue;
        }
        let Some((sec_idx, sec)) = str_secs
            .iter()
            .enumerate()
            .find(|(_, s)| ptr >= s.sptr && ptr < s.sptr + s.ssize as usize)
        else {
            continue;
        };
        let rel = ptr - sec.sptr;
        let raw_opt: Option<&[u8]> = if let Some(Some(sbuf)) = str_bufs.get(sec_idx) {
            let tail = &sbuf[rel..sbuf.len().min(rel + 4096)];
            tail.iter().position(|&b| b == 0).map(|nul| &tail[..nul])
        } else {
            None
        };
        let fallback_owned;
        let raw: &[u8] = if let Some(s) = raw_opt {
            s
        } else {
            let max_rem = (sec.sptr + sec.ssize as usize) - ptr;
            let Some(v) = read_cstr(mem, ptr, max_rem) else {
                continue;
            };
            fallback_owned = v;
            &fallback_owned
        };
        if let Some((tr_ptr, tr_len)) = table.get_cstr(raw) {
            if tr_len <= raw.len() {
                if mem.fast_copy_in_place(ptr, tr_ptr as *const u8, tr_len + 1) {
                    patched += 1;
                }
            } else {
                let ptr_u64 = tr_ptr as u64;
                entries_buf[i * 16 + 8..i * 16 + 16].copy_from_slice(&ptr_u64.to_le_bytes());
                entries_dirty = true;
                patched += 1;
                if i == 0 {
                    final_first_q = ptr_u64;
                }
                if i == entry_count - 1 {
                    final_last_q = ptr_u64;
                }
            }
        }
    }

    if entries_dirty {
        let _ = mem.write(entry_sec.sptr, &entries_buf);
    }

    let post_sig = Prd0Sig {
        sec_ptr,
        entry_count,
        str0_sptr: str_secs[0].sptr,
        str0_ssize: str_secs[0].ssize,
        entry0_ptr: final_first_q,
        last_entry_ptr: final_last_q,
    };
    let was_reused = tracked.insert(base, post_sig).is_some();

    if patched > 0 {
        log.log(&format!(
            "[OK] PRD0 @ 0x{:x} (entries={}, patched={}{})",
            base,
            entry_count,
            patched,
            if was_reused { ", REUSED_SLOT" } else { "" }
        ));
    }
    Some((true, patched))
}
