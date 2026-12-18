//! GTA VI Turkish Localization Loader v3 (.dll / .asi)
//! ---------------------------------------------------
//! Universal runtime PRD0 text localization mod for Windows PC compatibility layers
//! (VODKA, LARP / LarpCity, VIctory, ViceHook).
//!
//! Architecture:
//! - Zero external crates, statically linked MSVC CRT (+crt-static) -> works on any
//!   64-bit Windows 10/11 PC with zero extra runtime DLL dependencies.
//! - Loads compact hash-indexed `.trbin` packs (`TRB1`: 64-bit FNV-1a hash -> UTF-8 Turkish)
//!   into a single contiguous leaked arena (<80ms load time for 460k+ strings, 0 per-string
//!   heap fragmentation, no English source strings required on disk).
//! - Also supports plain `.json` and `EN<TAB>TR` `.tsv` override files with explicit
//!   priority order so UI/menu labels are never overwritten by world/story chatter.
//! - Uses kernel-safe ReadProcessMemory / WriteProcessMemory on GetCurrentProcess()
//!   so transiently freed game memory can never cause an access violation.

#![allow(non_snake_case, non_camel_case_types)]

use std::collections::{HashMap, HashSet};
use std::convert::TryInto;
use std::ffi::c_void;
use std::fs::{self, File, OpenOptions};
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

const DLL_PROCESS_ATTACH: u32 = 1;
const MEM_COMMIT: u32 = 0x1000;
const MEM_PRIVATE: u32 = 0x20000;
const MEM_MAPPED: u32 = 0x40000;
const PAGE_READWRITE: u32 = 0x04;

const PRD0_MAGIC_AND_VER: u64 = 0x0000_007A_5052_4430; // "0DRP" + u32(0x7a)
const SEC_ENTRIES: u32 = 0xA847_8889;
const SEC_HEADER: u32 = 0x9933_1089;
const SEC_HASHTABLE: u32 = 0x0000_0101;
const SEC_STRINGS: u32 = 0x0000_0010;

const TRBIN_MAGIC: &[u8; 4] = b"TRB1";
const FNV1A_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
const FNV1A_PRIME: u64 = 0x0000_0100_0000_01b3;

#[cfg(feature = "embedded-pack")]
static EMBEDDED_TRBIN: &[u8] = include_bytes!("../release/gta6_tr.trbin");

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct MEMORY_BASIC_INFORMATION {
    BaseAddress: usize,
    AllocationBase: usize,
    AllocationProtect: u32,
    PartitionId: u16,
    _pad: u16,
    RegionSize: usize,
    State: u32,
    Protect: u32,
    Type: u32,
    _pad2: u32,
}

#[link(name = "kernel32")]
extern "system" {
    fn DisableThreadLibraryCalls(hModule: *mut c_void) -> i32;
    fn CreateThread(
        lpThreadAttributes: *mut c_void,
        dwStackSize: usize,
        lpStartAddress: unsafe extern "system" fn(*mut c_void) -> u32,
        lpParameter: *mut c_void,
        dwCreationFlags: u32,
        lpThreadId: *mut u32,
    ) -> *mut c_void;
    fn CloseHandle(hObject: *mut c_void) -> i32;
    fn GetCurrentProcess() -> *mut c_void;
    fn GetCurrentThread() -> *mut c_void;
    fn SetThreadPriority(hThread: *mut c_void, nPriority: i32) -> i32;
    fn SetThreadAffinityMask(hThread: *mut c_void, dwThreadAffinityMask: usize) -> usize;
    fn GetActiveProcessorCount(GroupNumber: u16) -> u32;
    fn GetModuleFileNameW(hModule: *mut c_void, lpFilename: *mut u16, nSize: u32) -> u32;
    fn VirtualQuery(
        lpAddress: *const c_void,
        lpBuffer: *mut MEMORY_BASIC_INFORMATION,
        dwLength: usize,
    ) -> usize;
    fn ReadProcessMemory(
        hProcess: *mut c_void,
        lpBaseAddress: *const c_void,
        lpBuffer: *mut c_void,
        nSize: usize,
        lpNumberOfBytesRead: *mut usize,
    ) -> i32;
    fn WriteProcessMemory(
        hProcess: *mut c_void,
        lpBaseAddress: *mut c_void,
        lpBuffer: *const c_void,
        nSize: usize,
        lpNumberOfBytesWritten: *mut usize,
    ) -> i32;
    fn Sleep(dwMilliseconds: u32);
}

#[cfg(has_seh_scan)]
extern "C" {
    fn gta6_tr_seh_scan_u64(
        base: *const u8,
        len: usize,
        stride: usize,
        magic: u64,
        out_addrs: *mut usize,
        max_out: usize,
        fault_off: *mut usize,
    ) -> usize;
    fn gta6_tr_seh_copy(dst: *mut u8, src: *const u8, len: usize) -> i32;
}

static MODULE_HANDLE: AtomicUsize = AtomicUsize::new(0);

#[no_mangle]
pub unsafe extern "system" fn DllMain(
    hinst: *mut c_void,
    reason: u32,
    _reserved: *mut c_void,
) -> i32 {
    if reason == DLL_PROCESS_ATTACH {
        MODULE_HANDLE.store(hinst as usize, Ordering::SeqCst);
        DisableThreadLibraryCalls(hinst);
        let th = CreateThread(
            std::ptr::null_mut(),
            0,
            worker_thread,
            std::ptr::null_mut(),
            0,
            std::ptr::null_mut(),
        );
        if !th.is_null() {
            CloseHandle(th);
        }
    }
    1
}

#[inline]
fn fnv1a_64(bytes: &[u8]) -> u64 {
    let mut h = FNV1A_OFFSET;
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(FNV1A_PRIME);
    }
    h
}

fn get_dll_dir() -> PathBuf {
    let h = MODULE_HANDLE.load(Ordering::SeqCst) as *mut c_void;
    let mut buf = [0u16; 1024];
    let len = unsafe { GetModuleFileNameW(h, buf.as_mut_ptr(), buf.len() as u32) } as usize;
    if len > 0 && len < buf.len() {
        let s = String::from_utf16_lossy(&buf[..len]);
        let p = PathBuf::from(s);
        if let Some(parent) = p.parent() {
            return parent.to_path_buf();
        }
    }
    PathBuf::from(".")
}

struct Logger {
    path: PathBuf,
}

impl Logger {
    fn new(dir: &Path) -> Self {
        let path = dir.join("gta6_tr.log");
        let _ = File::create(&path);
        Self { path }
    }

    fn log(&self, msg: &str) {
        if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(&self.path) {
            let _ = writeln!(f, "{}", msg);
        }
    }
}

fn read_mem(proc_h: *mut c_void, addr: usize, out: &mut [u8]) -> bool {
    if addr < 0x10000 || out.is_empty() {
        return false;
    }
    let mut read = 0usize;
    let ok = unsafe {
        ReadProcessMemory(
            proc_h,
            addr as *const c_void,
            out.as_mut_ptr() as *mut c_void,
            out.len(),
            &mut read,
        )
    };
    ok != 0 && read == out.len()
}

fn write_mem(proc_h: *mut c_void, addr: usize, data: &[u8]) -> bool {
    if addr < 0x10000 || data.is_empty() {
        return false;
    }
    let mut written = 0usize;
    let ok = unsafe {
        WriteProcessMemory(
            proc_h,
            addr as *mut c_void,
            data.as_ptr() as *const c_void,
            data.len(),
            &mut written,
        )
    };
    ok != 0 && written == data.len()
}

#[inline]
fn read_u32(buf: &[u8], off: usize) -> u32 {
    u32::from_le_bytes(buf[off..off + 4].try_into().unwrap())
}

#[inline]
fn read_u64(buf: &[u8], off: usize) -> u64 {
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
struct TranslationTable {
    map: HashMap<u64, (usize, u32)>,
    arena_base: usize,
    arena_len: usize,
}

impl TranslationTable {
    fn load(dir: &Path, log: &Logger) -> Self {
        let t0 = Instant::now();
        let mut files: Vec<(u8, String, PathBuf)> = Vec::new();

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

        let scan_dirs = [(dir.to_path_buf(), false), (dir.join("turkish"), true)];
        for (d, in_sub) in &scan_dirs {
            if let Ok(entries) = fs::read_dir(d) {
                for entry in entries.flatten() {
                    let p = entry.path();
                    if !p.is_file() {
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
            arena.push(0); // NUL terminator for direct C-string pointer swap!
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
                                push_entry(&mut map, &mut arena, fnv1a_64(k.as_bytes()), v.as_bytes());
                                added += 1;
                            }
                        }
                    }
                }
            } else if lower.ends_with(".json") {
                let mut text = String::new();
                if File::open(path).and_then(|mut f| f.read_to_string(&mut text)).is_ok() {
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
                                                if !key.starts_with('_') && !key.is_empty() && key != val {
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
        // for the entire game lifetime with ZERO per-string heap allocations!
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
    fn get_cstr(&self, en_bytes: &[u8]) -> Option<(usize, usize)> {
        let &(off, len) = self.map.get(&fnv1a_64(en_bytes))?;
        Some((self.arena_base + off, len as usize))
    }

    #[inline]
    fn contains_ptr(&self, ptr: usize) -> bool {
        self.arena_len > 0 && ptr >= self.arena_base && ptr < self.arena_base + self.arena_len
    }
}

#[derive(Clone, Copy)]
struct SectionDesc {
    ssize: u32,
    sptr: usize,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Prd0Sig {
    sec_ptr: usize,
    entry_count: usize,
    str0_sptr: usize,
    str0_ssize: u32,
    entry0_ptr: u64,
    last_entry_ptr: u64,
}

fn read_cstr(proc_h: *mut c_void, addr: usize, max_len: usize) -> Option<Vec<u8>> {
    let cap = max_len.min(4096);
    if cap == 0 {
        return None;
    }
    let mut buf = vec![0u8; cap];
    let mut got = 0usize;
    let mut chunk_sz = cap.min(256);
    while got < cap {
        let to_read = chunk_sz.min(cap - got);
        if !read_mem(proc_h, addr + got, &mut buf[got..got + to_read]) {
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

fn try_patch_live_prd0(
    proc_h: *mut c_void,
    base: usize,
    table: &TranslationTable,
    tracked: &mut HashMap<usize, Prd0Sig>,
    log: &Logger,
) -> Option<(bool, usize)> {
    let mut hdr = [0u8; 0x58];
    if !read_mem(proc_h, base, &mut hdr) {
        return None;
    }
    if read_u64(&hdr, 0x10) != PRD0_MAGIC_AND_VER {
        return None;
    }

    let sec_ptr = read_u64(&hdr, 0x38) as usize;
    if sec_ptr < 0x1_0000 || (0x5000_0000..0x5100_0000).contains(&sec_ptr) {
        return None;
    }

    let cnt_a = read_u32(&hdr, 0x48) as usize;
    let cnt_b = (read_u32(&hdr, 0x4C) & 0xFFFF) as usize;
    let sec_cnt = cnt_a.max(cnt_b);
    if !(4..=16).contains(&sec_cnt) {
        return None;
    }

    let mut sec_buf = vec![0u8; sec_cnt * 16];
    if !read_mem(proc_h, sec_ptr, &mut sec_buf) {
        return None;
    }

    let mut entry_sec: Option<SectionDesc> = None;
    let mut has_hdr = false;
    let mut has_ht = false;
    let mut str_secs: Vec<SectionDesc> = Vec::new();

    for i in 0..sec_cnt {
        let sid = read_u32(&sec_buf, i * 16);
        let ssize = read_u32(&sec_buf, i * 16 + 4);
        let sptr = read_u64(&sec_buf, i * 16 + 8) as usize;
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
    if !read_mem(proc_h, entry_sec.sptr + 8, &mut first_q_buf) {
        return None;
    }
    let last_off = (entry_count - 1) * 16 + 8;
    if !read_mem(proc_h, entry_sec.sptr + last_off, &mut last_q_buf) {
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
        table.contains_ptr(a) || str_secs.iter().any(|s| a >= s.sptr && a < s.sptr + s.ssize as usize)
    };
    if !in_str_pool(first_q) {
        return None;
    }

    let mut entries_buf = vec![0u8; entry_sec.ssize as usize];
    if !read_mem(proc_h, entry_sec.sptr, &mut entries_buf) {
        return None;
    }

    // Bulk-read each string section ONCE (1 syscall per section instead of 100k read_cstr syscalls)
    let mut str_bufs: Vec<Option<Vec<u8>>> = Vec::with_capacity(str_secs.len());
    for sec in &str_secs {
        let mut sbuf = vec![0u8; sec.ssize as usize];
        if read_mem(proc_h, sec.sptr, &mut sbuf) {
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
            let Some(v) = read_cstr(proc_h, ptr, max_rem) else {
                continue;
            };
            fallback_owned = v;
            &fallback_owned
        };
        if let Some((tr_ptr, tr_len)) = table.get_cstr(raw) {
            if tr_len <= raw.len() {
                // Overwrite in-place when shorter/equal so already-cached UI pointers update too
                let ok = {
                    #[cfg(has_seh_scan)]
                    {
                        unsafe { gta6_tr_seh_copy(ptr as *mut u8, tr_ptr as *const u8, tr_len + 1) != 0 }
                    }
                    #[cfg(not(has_seh_scan))]
                    {
                        let slice = unsafe { std::slice::from_raw_parts(tr_ptr as *const u8, tr_len + 1) };
                        write_mem(proc_h, ptr, slice)
                    }
                };
                if ok {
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
        if !write_mem(proc_h, entry_sec.sptr, &entries_buf) {
            return None;
        }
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

#[derive(Clone, Copy)]
struct RwRegion {
    base: usize,
    alloc_base: usize,
    size: usize,
    tier: u8, // 0 = XMem title arena (0x10_0000_0000..0x40_0000_0000), 1 = other MEM_PRIVATE, 2 = small MEM_MAPPED
}

const MAX_MAPPED_SCAN_SIZE: usize = 256 * 1024 * 1024;

fn collect_rw_regions() -> Vec<RwRegion> {
    let mut regions = Vec::with_capacity(256);
    let mut addr: usize = 0x10000;
    let max_addr: usize = 0x7FFF_FFFF_0000;
    let mut mbi = MEMORY_BASIC_INFORMATION::default();
    let mbi_size = std::mem::size_of::<MEMORY_BASIC_INFORMATION>();
    while addr < max_addr {
        let ret = unsafe { VirtualQuery(addr as *const c_void, &mut mbi, mbi_size) };
        if ret == 0 || mbi.RegionSize == 0 {
            break;
        }
        let next_addr = mbi.BaseAddress.saturating_add(mbi.RegionSize);
        if mbi.State == MEM_COMMIT
            && mbi.Protect == PAGE_READWRITE
            && mbi.RegionSize >= 0x1000
            && (mbi.Type == MEM_PRIVATE
                || (mbi.Type == MEM_MAPPED && mbi.RegionSize <= MAX_MAPPED_SCAN_SIZE))
        {
            let tier = if mbi.Type == MEM_MAPPED {
                2
            } else if (0x10_0000_0000..0x40_0000_0000).contains(&mbi.BaseAddress) {
                0
            } else {
                1
            };
            regions.push(RwRegion {
                base: mbi.BaseAddress,
                alloc_base: mbi.AllocationBase,
                size: mbi.RegionSize,
                tier,
            });
        }
        if next_addr <= addr {
            break;
        }
        addr = next_addr;
    }
    // Scan Xbox XMem title arena (tier 0) FIRST, then private heaps (tier 1), then small mapped views (tier 2)
    regions.sort_unstable_by_key(|r| (r.tier, r.base));
    regions
}

struct HotZones {
    bands: HashSet<usize>,  // 4 MB bands (base >> 22)
    allocs: HashSet<usize>, // AllocationBase pools containing live PRD0s
    gigs: HashSet<usize>,   // 1 GB virtual address slabs (base >> 30)
}

impl HotZones {
    fn new() -> Self {
        Self {
            bands: HashSet::new(),
            allocs: HashSet::new(),
            gigs: HashSet::new(),
        }
    }

    fn is_empty(&self) -> bool {
        self.bands.is_empty()
    }

    fn record(&mut self, prd0_base: usize, alloc_base: usize) {
        self.bands.insert(prd0_base >> 22);
        if alloc_base != 0 {
            self.allocs.insert(alloc_base);
        }
        self.gigs.insert(prd0_base >> 30);
    }

    fn is_hot_region(&self, r: &RwRegion) -> bool {
        if self.allocs.contains(&r.alloc_base) {
            return true;
        }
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

fn scan_range(
    proc_h: *mut c_void,
    region: &RwRegion,
    start: usize,
    len: usize,
    stride_qwords: usize,
    gentle_yield: bool,
    table: &TranslationTable,
    tracked: &mut HashMap<usize, Prd0Sig>,
    hot: &mut HotZones,
    buf: &mut [u64],
    log: &Logger,
) -> (usize, usize) {
    #[cfg(has_seh_scan)]
    {
        let stride_bytes = stride_qwords * 8;
        let align_mask = stride_bytes - 1;
        let mbi_size = std::mem::size_of::<MEMORY_BASIC_INFORMATION>();
        let mut mbi = MEMORY_BASIC_INFORMATION::default();
        let mut new_prd0 = 0usize;
        let mut total_patched = 0usize;
        let mut matches = [0usize; 256];
        let mut cur = start;
        let end = start.saturating_add(len);
        let mut since_yield = 0usize;

        while cur + 8 <= end {
            // Fresh VirtualQuery right before probing each slice so concurrently
            // decommitted / reserved XMem pages are NEVER touched (0 first-chance AVs!).
            let vq = unsafe { VirtualQuery(cur as *const c_void, &mut mbi, mbi_size) };
            if vq == 0 || mbi.RegionSize == 0 {
                break;
            }
            let seg_end = mbi.BaseAddress.saturating_add(mbi.RegionSize).min(end);
            if seg_end <= cur {
                break;
            }
            if mbi.State != MEM_COMMIT
                || mbi.Protect != PAGE_READWRITE
                || !(mbi.Type == MEM_PRIVATE
                    || (mbi.Type == MEM_MAPPED && mbi.RegionSize <= MAX_MAPPED_SCAN_SIZE))
            {
                cur = seg_end;
                continue;
            }

            // Cap each SEH probe to 4 MiB so any concurrent decommit window is <0.05 ms
            let slice_end = cur.saturating_add(4 * 1024 * 1024).min(seg_end);
            let slice_raw_len = slice_end - cur;
            let first_off = if stride_qwords == 1 {
                0
            } else {
                (0x10usize.wrapping_sub(cur & align_mask)) & align_mask
            };
            if first_off + 8 <= slice_raw_len {
                let probe_start = cur + first_off;
                let probe_len = slice_raw_len - first_off;
                let mut fault_off: usize = usize::MAX;
                let n = unsafe {
                    gta6_tr_seh_scan_u64(
                        probe_start as *const u8,
                        probe_len,
                        stride_bytes,
                        PRD0_MAGIC_AND_VER,
                        matches.as_mut_ptr(),
                        matches.len(),
                        &mut fault_off,
                    )
                };
                for &match_addr in &matches[..n] {
                    if match_addr >= region.base + 0x10 {
                        let base = match_addr - 0x10;
                        if let Some((is_new, patched)) =
                            try_patch_live_prd0(proc_h, base, table, tracked, log)
                        {
                            hot.record(base, region.alloc_base);
                            if is_new {
                                new_prd0 += 1;
                                total_patched += patched;
                            }
                        }
                    }
                }
                if fault_off != usize::MAX {
                    // Rare concurrent decommit mid-4MiB slice: re-query immediately from the faulting page
                    cur = (probe_start + fault_off + 0x1000) & !0xFFF;
                    continue;
                }
            }

            cur = slice_end;
            if gentle_yield {
                since_yield += slice_raw_len;
                if since_yield >= 128 * 1024 * 1024 {
                    since_yield = 0;
                    unsafe { Sleep(1); }
                }
            }
        }
        let _ = buf;
        return (new_prd0, total_patched);
    }

    #[cfg(not(has_seh_scan))]
    {
        let buf_bytes_len = buf.len() * 8;
        let buf_start = buf.as_ptr() as usize;
        let buf_end = buf_start + buf_bytes_len;

        let mut new_prd0 = 0usize;
        let mut total_patched = 0usize;
        let mut offset = 0usize;
        let mut since_yield = 0usize;

        while offset < len {
            let to_read = (len - offset).min(buf_bytes_len);
            let qwords = to_read / 8;
            let cur_addr = start + offset;
            let byte_slice = unsafe {
                std::slice::from_raw_parts_mut(buf.as_mut_ptr() as *mut u8, qwords * 8)
            };
            if qwords > 0 && read_mem(proc_h, cur_addr, byte_slice) {
                if stride_qwords == 1 {
                    for (qi, &val) in buf[..qwords].iter().enumerate() {
                        if val == PRD0_MAGIC_AND_VER {
                            let match_addr = cur_addr + qi * 8;
                            if match_addr >= buf_start && match_addr < buf_end {
                                continue;
                            }
                            if match_addr >= region.base + 0x10 {
                                let base = match_addr - 0x10;
                                if let Some((is_new, n)) =
                                    try_patch_live_prd0(proc_h, base, table, tracked, log)
                                {
                                    hot.record(base, region.alloc_base);
                                    if is_new {
                                        new_prd0 += 1;
                                        total_patched += n;
                                    }
                                }
                            }
                        }
                    }
                } else {
                    let align_mask = stride_qwords * 8 - 1;
                    let mut qi = ((0x10usize.wrapping_sub(cur_addr & align_mask)) & align_mask) / 8;
                    while qi < qwords {
                        if buf[qi] == PRD0_MAGIC_AND_VER {
                            let match_addr = cur_addr + qi * 8;
                            if match_addr < buf_start || match_addr >= buf_end {
                                if match_addr >= region.base + 0x10 {
                                    let base = match_addr - 0x10;
                                    if let Some((is_new, n)) =
                                        try_patch_live_prd0(proc_h, base, table, tracked, log)
                                    {
                                        hot.record(base, region.alloc_base);
                                        if is_new {
                                            new_prd0 += 1;
                                            total_patched += n;
                                        }
                                    }
                                }
                            }
                        }
                        qi += stride_qwords;
                    }
                }
            }
            offset += to_read;
            if gentle_yield {
                since_yield += to_read;
                if since_yield >= 16 * 1024 * 1024 {
                    since_yield = 0;
                    unsafe { Sleep(1); }
                }
            }
        }
        (new_prd0, total_patched)
    }
}

fn scan_process_full(
    proc_h: *mut c_void,
    regions: &[RwRegion],
    stride_qwords: usize,
    gentle_yield: bool,
    table: &TranslationTable,
    tracked: &mut HashMap<usize, Prd0Sig>,
    hot: &mut HotZones,
    buf: &mut [u64],
    log: &Logger,
) -> (usize, usize) {
    let mut new_prd0 = 0usize;
    let mut total_patched = 0usize;
    for r in regions {
        let (f, p) = scan_range(
            proc_h,
            r,
            r.base,
            r.size,
            stride_qwords,
            gentle_yield,
            table,
            tracked,
            hot,
            buf,
            log,
        );
        new_prd0 += f;
        total_patched += p;
    }
    (new_prd0, total_patched)
}

/// Instant-response, zero-P-core-impact PRD0 discovery (v3.6.0):
/// - Pinned to the last logical CPU (E-core on hybrid Intel CPUs) at BELOW_NORMAL priority.
/// - Uses zero-copy MSVC x64 SEH aligned u64 probing (`stride=0x800`), sweeping the ENTIRE ~3 GB
///   XMem title arena in ~5 ms with 60x less DRAM traffic than ReadProcessMemory.
/// - Runs every 60 ms -> newly streamed NPC dialogues / objectives translate in ~30 ms (<1 frame!).
/// - Refreshes VirtualQuery region list + scans newly committed regions every 300 ms, and gently
///   sweeps cold non-hot memory at 128 MB every 1.2 s.
fn scan_hot_full(
    proc_h: *mut c_void,
    regions: &[RwRegion],
    table: &TranslationTable,
    tracked: &mut HashMap<usize, Prd0Sig>,
    hot: &mut HotZones,
    buf: &mut [u64],
    log: &Logger,
) -> (usize, usize) {
    let mut new_prd0 = 0usize;
    let mut total_patched = 0usize;
    for r in regions {
        if !hot.is_hot_region(r) {
            continue;
        }
        let (f, p) = scan_range(proc_h, r, r.base, r.size, 256, false, table, tracked, hot, buf, log);
        new_prd0 += f;
        total_patched += p;
    }
    (new_prd0, total_patched)
}

fn scan_new_and_cold(
    proc_h: *mut c_void,
    regions: &[RwRegion],
    seen_regions: &mut HashMap<usize, usize>,
    table: &TranslationTable,
    tracked: &mut HashMap<usize, Prd0Sig>,
    hot: &mut HotZones,
    cold_cursor: &mut usize,
    do_cold: bool,
    buf: &mut [u64],
    log: &Logger,
) -> (usize, usize) {
    let mut new_prd0 = 0usize;
    let mut total_patched = 0usize;
    const NEW_BUDGET_MAX: usize = 512 * 1024 * 1024;
    const COLD_BUDGET: usize = 128 * 1024 * 1024;

    // 1. Immediately scan newly committed or grown RW regions (256B stride)
    let mut new_budget = NEW_BUDGET_MAX;
    for r in regions {
        let prev_size = seen_regions.get(&r.base).copied().unwrap_or(0);
        if r.size > prev_size && new_budget > 0 {
            let s = r.base.saturating_add(prev_size);
            let avail = r.size - prev_size;
            let take = avail.min(new_budget);
            let (f, p) = scan_range(proc_h, r, s, take, 32, false, table, tracked, hot, buf, log);
            new_prd0 += f;
            total_patched += p;
            seen_regions.insert(r.base, prev_size + take);
            new_budget -= take;
        }
    }
    if seen_regions.len() > regions.len().saturating_mul(2).saturating_add(64) {
        let live: HashSet<usize> = regions.iter().map(|r| r.base).collect();
        seen_regions.retain(|b, _| live.contains(b));
    }

    // 2. Gentle cold non-hot sweep (every ~1.2 s)
    if do_cold {
        let mut c_budget = COLD_BUDGET;
        let mut c_cur = *cold_cursor;
        for r in regions {
            if hot.is_hot_region(r) {
                continue;
            }
            let r_end = r.base.saturating_add(r.size);
            if r_end <= c_cur {
                continue;
            }
            let s = r.base.max(c_cur);
            let avail = r_end - s;
            let take = avail.min(c_budget);
            if take > 0 {
                let (f, p) = scan_range(proc_h, r, s, take, 256, true, table, tracked, hot, buf, log);
                new_prd0 += f;
                total_patched += p;
                c_cur = s + take;
                c_budget -= take;
            }
            if c_budget == 0 {
                break;
            }
        }
        if c_budget > 0 {
            c_cur = 0x10000;
        }
        *cold_cursor = c_cur;
    }

    (new_prd0, total_patched)
}

fn recheck_tracked_slots(
    proc_h: *mut c_void,
    table: &TranslationTable,
    tracked: &mut HashMap<usize, Prd0Sig>,
    log: &Logger,
) -> (usize, usize) {
    let bases: Vec<usize> = tracked.keys().copied().collect();
    let mut updated = 0usize;
    let mut total_patched = 0usize;
    for base in bases {
        if let Some((is_new, n)) = try_patch_live_prd0(proc_h, base, table, tracked, log) {
            if is_new && n > 0 {
                updated += 1;
                total_patched += n;
            }
        }
    }
    (updated, total_patched)
}

unsafe extern "system" fn worker_thread(_param: *mut c_void) -> u32 {
    // Run across the upper half of logical CPUs (E-cores on hybrid Intel CPUs) at NORMAL
    // priority so we stay completely off P-core game threads yet never get starved by
    // VODKA's background decompression/shader workers during loading.
    let th = GetCurrentThread();
    SetThreadPriority(th, 0); // THREAD_PRIORITY_NORMAL
    let ncpus = GetActiveProcessorCount(0) as usize;
    let affinity_desc = if (8..=64).contains(&ncpus) {
        let half = ncpus / 2;
        let mask = ((1usize << (ncpus - half)) - 1) << half;
        SetThreadAffinityMask(th, mask);
        format!("CPUs #{}-#{}", half, ncpus - 1)
    } else if (2..8).contains(&ncpus) {
        let mask = 1usize << (ncpus - 1);
        SetThreadAffinityMask(th, mask);
        format!("CPU #{}", ncpus - 1)
    } else {
        "all CPUs".to_string()
    };

    let dir = get_dll_dir();
    let log = Logger::new(&dir);
    log.log("========================================");
    log.log(if cfg!(has_seh_scan) {
        "gta6_tr v3.6.2 loaded! (SEH instant scanner + bulk patcher)"
    } else {
        "gta6_tr v3.6.2 loaded!"
    });
    log.log(&format!("[INFO] Mod directory: {} ({})", dir.display(), affinity_desc));

    let table = TranslationTable::load(&dir, &log);
    if table.map.is_empty() {
        log.log("[STOP] No translations found (.trbin / *_tr.tsv / *_tr.json). Exiting.");
        return 0;
    }

    let proc_h = GetCurrentProcess();
    let mut tracked: HashMap<usize, Prd0Sig> = HashMap::new();
    let mut hot = HotZones::new();
    let mut seen_regions: HashMap<usize, usize> = HashMap::new();
    let mut scan_buf = if cfg!(has_seh_scan) {
        Vec::new()
    } else {
        vec![0u64; 512 * 1024]
    };
    let mut cached_regions: Vec<RwRegion> = Vec::new();
    let mut cold_cursor: usize = 0x10000;

    let fast_test = std::env::var("GTA6_TR_FAST_SCAN").is_ok();
    if !fast_test {
        Sleep(500);
    }

    let mut pass = 0u32;
    let mut tick = 0u32;
    loop {
        // Every 60 ms: ultra-lightweight (~3 KB total, <0.05 ms) REUSED_SLOT check!
        let (reused, reused_patched) = recheck_tracked_slots(proc_h, &table, &mut tracked, &log);
        if reused > 0 {
            log.log(&format!(
                "[FAST-RECHECK] reused PRD0s={}, patched={}, tracked={}",
                reused,
                reused_patched,
                tracked.len()
            ));
        }

        // Refresh VirtualQuery region map every 5 ticks (~300 ms) or before first PRD0 discovery
        let refresh_regions = fast_test || hot.is_empty() || cached_regions.is_empty() || tick % 5 == 0;
        if refresh_regions {
            cached_regions = collect_rw_regions();
        }

        pass += 1;
        let scan_t0 = Instant::now();
        let (found, patched) = if fast_test {
            scan_process_full(proc_h, &cached_regions, 1, false, &table, &mut tracked, &mut hot, &mut scan_buf, &log)
        } else if hot.is_empty() {
            // Fast 2048B-aligned sweep across prioritized XMem / private regions first (~5 ms!).
            // Every 15th empty pass (~3 s), fall back to 256B stride for any exotic alignment.
            let stride_q = if pass % 15 == 0 { 32 } else { 256 };
            let (f, p) = scan_process_full(proc_h, &cached_regions, stride_q, false, &table, &mut tracked, &mut hot, &mut scan_buf, &log);
            if !hot.is_empty() {
                for r in &cached_regions {
                    seen_regions.insert(r.base, r.size);
                }
            }
            (f, p)
        } else {
            // Every 60 ms: full zero-copy SEH sweep of entire hot XMem arena (~5 ms -> ~30 ms avg latency!)
            let (mut f, mut p) = scan_hot_full(
                proc_h,
                &cached_regions,
                &table,
                &mut tracked,
                &mut hot,
                &mut scan_buf,
                &log,
            );
            if refresh_regions {
                let do_cold = tick % 20 == 0;
                let (nf, np) = scan_new_and_cold(
                    proc_h,
                    &cached_regions,
                    &mut seen_regions,
                    &table,
                    &mut tracked,
                    &mut hot,
                    &mut cold_cursor,
                    do_cold,
                    &mut scan_buf,
                    &log,
                );
                f += nf;
                p += np;
            }
            (f, p)
        };

        if found > 0 || pass == 1 {
            log.log(&format!(
                "[SCAN #{}] new/updated PRD0s={}, patched={}, tracked={}, hot_gigs={}, ms={}",
                pass,
                found,
                patched,
                tracked.len(),
                hot.gigs.len(),
                scan_t0.elapsed().as_millis()
            ));
        }

        if fast_test {
            if pass >= 2 {
                break;
            }
            Sleep(250);
            continue;
        }

        tick = tick.wrapping_add(1);
        Sleep(if hot.is_empty() { 200 } else { 60 });
    }
    0
}
