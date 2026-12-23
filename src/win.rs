//! Windows native DLL / ASI loader backend (VODKA, LARP / LarpCity, VIctory, ViceHook).

use std::collections::{HashMap, HashSet};
use std::ffi::c_void;
use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicPtr, AtomicU64, AtomicUsize, Ordering};
use std::time::Instant;

use crate::tr::{
    HotZones, LogSink, MemAccess, Prd0Sig, RwRegion, TranslationTable, CTEXT_GET_DEFAULT_RVA,
    CTEXT_GET_PROLOGUE_7, LOADER_VERSION, MAX_MAPPED_SCAN_SIZE, PRD0_MAGIC_AND_VER,
    find_ctext_get_in_slice, matches_ctext_get_body, recheck_tracked_slots, try_patch_live_prd0,
};

const DLL_PROCESS_ATTACH: u32 = 1;
const MEM_COMMIT: u32 = 0x1000;
const MEM_RESERVE: u32 = 0x2000;
const MEM_PRIVATE: u32 = 0x20000;
const MEM_MAPPED: u32 = 0x40000;
const PAGE_READWRITE: u32 = 0x04;
const PAGE_EXECUTE: u32 = 0x10;
const PAGE_EXECUTE_READ: u32 = 0x20;
const PAGE_EXECUTE_READWRITE: u32 = 0x40;
const PAGE_EXECUTE_WRITECOPY: u32 = 0x80;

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
    fn VirtualAlloc(
        lpAddress: *mut c_void,
        dwSize: usize,
        flAllocationType: u32,
        flProtect: u32,
    ) -> *mut c_void;
    fn VirtualProtect(
        lpAddress: *mut c_void,
        dwSize: usize,
        flNewProtect: u32,
        lpflOldProtect: *mut u32,
    ) -> i32;
    fn FlushInstructionCache(
        hProcess: *mut c_void,
        lpBaseAddress: *const c_void,
        dwSize: usize,
    ) -> i32;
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
static CTEXT_TABLE: AtomicPtr<TranslationTable> = AtomicPtr::new(std::ptr::null_mut());
static CTEXT_ORIG: AtomicUsize = AtomicUsize::new(0);
static CTEXT_HITS: AtomicU64 = AtomicU64::new(0);

unsafe extern "win64" fn ctext_get_detour(rcx: usize, rdx: usize, r8: usize) -> *const u8 {
    let orig_addr = CTEXT_ORIG.load(Ordering::Acquire);
    if orig_addr == 0 {
        return std::ptr::null();
    }
    let orig: unsafe extern "win64" fn(usize, usize, usize) -> *const u8 =
        std::mem::transmute(orig_addr);
    let ptr = orig(rcx, rdx, r8);
    let table_ptr = CTEXT_TABLE.load(Ordering::Acquire);
    if !table_ptr.is_null() && !ptr.is_null() {
        if let Some(tr_ptr) = (*table_ptr).translate_cstr_ptr(ptr) {
            CTEXT_HITS.fetch_add(1, Ordering::Relaxed);
            return tr_ptr;
        }
    }
    ptr
}

fn is_exec_protect(prot: u32) -> bool {
    matches!(
        prot & 0xFF,
        PAGE_EXECUTE | PAGE_EXECUTE_READ | PAGE_EXECUTE_READWRITE | PAGE_EXECUTE_WRITECOPY
    )
}

fn find_ctext_get_windows(mem: &WinMem, allow_small_exec: bool) -> Option<usize> {
    // Fast path: retail build 1.0.2.1 mapped at standard ImageBase 0x140000000.
    let fast_addr = 0x1_4000_0000usize + CTEXT_GET_DEFAULT_RVA;
    let mut hdr = [0u8; 40];
    if mem.read(fast_addr, &mut hdr) && matches_ctext_get_body(&hdr) {
        return Some(fast_addr);
    }

    // Fallback: scan committed executable regions for the unique +7..+34 body signature.
    let min_region = if allow_small_exec {
        0x1000
    } else {
        16 * 1024 * 1024
    };
    let mut addr: usize = 0x10000;
    let max_addr: usize = 0x7FFF_FFFF_0000;
    let mut mbi = MEMORY_BASIC_INFORMATION::default();
    let mbi_size = std::mem::size_of::<MEMORY_BASIC_INFORMATION>();
    let mut chunk = vec![0u8; 4 * 1024 * 1024];

    while addr < max_addr {
        let ret = unsafe { VirtualQuery(addr as *const c_void, &mut mbi, mbi_size) };
        if ret == 0 || mbi.RegionSize == 0 {
            break;
        }
        let next_addr = mbi.BaseAddress.saturating_add(mbi.RegionSize);
        if mbi.State == MEM_COMMIT
            && is_exec_protect(mbi.Protect)
            && mbi.RegionSize >= min_region
            && mbi.RegionSize <= 256 * 1024 * 1024
        {
            let mut off = 0usize;
            while off < mbi.RegionSize {
                let take = (mbi.RegionSize - off).min(chunk.len());
                if take >= 34 && mem.read(mbi.BaseAddress + off, &mut chunk[..take]) {
                    if let Some(rel) = find_ctext_get_in_slice(&chunk[..take]) {
                        let cand = mbi.BaseAddress + off + rel;
                        let mut verify = [0u8; 40];
                        if mem.read(cand, &mut verify) && matches_ctext_get_body(&verify) {
                            return Some(cand);
                        }
                    }
                }
                if take < chunk.len() {
                    break;
                }
                off += chunk.len() - 64;
            }
        }
        if next_addr <= addr {
            break;
        }
        addr = next_addr;
    }
    None
}

unsafe fn alloc_near_rwx(target: usize) -> Option<*mut u8> {
    const GRAN: usize = 0x10000;
    let base_aligned = target & !(GRAN - 1);
    let max_dist: usize = 0x6FFF_0000; // ~1.75 GiB (< 2 GiB rel32 limit)
    let mut dist: usize = 0x0100_0000; // start 16 MiB away
    while dist <= max_dist {
        for cand in [
            base_aligned.saturating_add(dist),
            base_aligned.saturating_sub(dist),
        ] {
            if cand < 0x10000 {
                continue;
            }
            let delta = (cand as i64).wrapping_sub((target + 5) as i64);
            if delta < i32::MIN as i64 || delta > i32::MAX as i64 {
                continue;
            }
            let p = VirtualAlloc(
                cand as *mut c_void,
                0x1000,
                MEM_COMMIT | MEM_RESERVE,
                PAGE_EXECUTE_READWRITE,
            );
            if !p.is_null() {
                let d2 = (p as usize as i64).wrapping_sub((target + 5) as i64);
                if d2 >= i32::MIN as i64 && d2 <= i32::MAX as i64 {
                    return Some(p as *mut u8);
                }
            }
        }
        dist += GRAN;
    }
    None
}

fn install_ctext_hook_windows(
    mem: &WinMem,
    target: usize,
    table: &'static TranslationTable,
    log: &dyn LogSink,
) -> bool {
    if target < 0x1_0000 || (target & 0x7) != 0 {
        return false;
    }
    let mut orig = [0u8; 40];
    if !mem.read(target, &mut orig) || !matches_ctext_get_body(&orig) {
        return false;
    }
    let is_standard = orig[0..7] == CTEXT_GET_PROLOGUE_7;
    let is_chained_e9 = orig[0] == 0xE9;
    if !is_standard && !is_chained_e9 {
        return false;
    }

    unsafe {
        let Some(stub) = alloc_near_rwx(target) else {
            return false;
        };
        let relay = stub as usize;
        let tramp = relay + 32;

        // Relay: FF 25 00 00 00 00 <detour_u64>
        let mut relay_code = [0u8; 14];
        relay_code[0..6].copy_from_slice(&[0xFF, 0x25, 0, 0, 0, 0]);
        relay_code[6..14]
            .copy_from_slice(&(ctext_get_detour as *const () as usize as u64).to_le_bytes());
        std::ptr::copy_nonoverlapping(relay_code.as_ptr(), relay as *mut u8, relay_code.len());

        // Trampoline: either original 7-byte prologue + jmp target+7, or chain to existing E9 target.
        if is_standard {
            let mut tramp_code = [0u8; 21];
            tramp_code[0..7].copy_from_slice(&orig[0..7]);
            tramp_code[7..13].copy_from_slice(&[0xFF, 0x25, 0, 0, 0, 0]);
            tramp_code[13..21].copy_from_slice(&((target + 7) as u64).to_le_bytes());
            std::ptr::copy_nonoverlapping(tramp_code.as_ptr(), tramp as *mut u8, tramp_code.len());
        } else {
            let prev_rel = i32::from_le_bytes([orig[1], orig[2], orig[3], orig[4]]);
            let prev_target = (target + 5).wrapping_add(prev_rel as isize as usize);
            let mut tramp_code = [0u8; 14];
            tramp_code[0..6].copy_from_slice(&[0xFF, 0x25, 0, 0, 0, 0]);
            tramp_code[6..14].copy_from_slice(&(prev_target as u64).to_le_bytes());
            std::ptr::copy_nonoverlapping(tramp_code.as_ptr(), tramp as *mut u8, tramp_code.len());
        }

        // Publish table & trampoline BEFORE the jump goes live.
        CTEXT_TABLE.store(table as *const TranslationTable as *mut TranslationTable, Ordering::Release);
        CTEXT_ORIG.store(tramp, Ordering::Release);

        let mut old_prot = 0u32;
        if VirtualProtect(
            target as *mut c_void,
            16,
            PAGE_EXECUTE_READWRITE,
            &mut old_prot,
        ) == 0
        {
            return false;
        }

        let rel32 = (relay as i64 - (target + 5) as i64) as i32;
        let rb = rel32.to_le_bytes();
        let mut patch8 = [0u8; 8];
        patch8[0] = 0xE9;
        patch8[1..5].copy_from_slice(&rb);
        if is_standard {
            patch8[5] = 0x90;
            patch8[6] = 0x90;
        } else {
            patch8[5] = orig[5];
            patch8[6] = orig[6];
        }
        patch8[7] = orig[7];
        // Aligned 8-byte store on x86-64 is hardware-atomic (no torn instruction).
        std::ptr::write_volatile(target as *mut u64, u64::from_le_bytes(patch8));

        let mut dummy = 0u32;
        let _ = VirtualProtect(target as *mut c_void, 16, old_prot, &mut dummy);
        let _ = FlushInstructionCache(GetCurrentProcess(), target as *const c_void, 16);

        log.log(&format!(
            "[HOOK] CText::Get hooked @ 0x{:x} (relay=0x{:x}, mode={}, 0 ms instant translation active)",
            target,
            relay,
            if is_standard { "inline-7B" } else { "chained-E9" }
        ));
        true
    }
}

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

struct FileLogger {
    path: PathBuf,
}

impl FileLogger {
    fn new(dir: &Path) -> Self {
        let path = dir.join("gta6_tr.log");
        let _ = File::create(&path);
        Self { path }
    }
}

impl LogSink for FileLogger {
    fn log(&self, msg: &str) {
        if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(&self.path) {
            let _ = writeln!(f, "{}", msg);
        }
    }
}

struct WinMem {
    proc_h: *mut c_void,
}

impl MemAccess for WinMem {
    fn read(&self, addr: usize, out: &mut [u8]) -> bool {
        if addr < 0x10000 || out.is_empty() {
            return false;
        }
        let mut read = 0usize;
        let ok = unsafe {
            ReadProcessMemory(
                self.proc_h,
                addr as *const c_void,
                out.as_mut_ptr() as *mut c_void,
                out.len(),
                &mut read,
            )
        };
        ok != 0 && read == out.len()
    }

    fn write(&self, addr: usize, data: &[u8]) -> bool {
        if addr < 0x10000 || data.is_empty() {
            return false;
        }
        let mut written = 0usize;
        let ok = unsafe {
            WriteProcessMemory(
                self.proc_h,
                addr as *mut c_void,
                data.as_ptr() as *const c_void,
                data.len(),
                &mut written,
            )
        };
        ok != 0 && written == data.len()
    }

    fn read_fast(&self, addr: usize, out: &mut [u8]) -> bool {
        // Route header/pointer validation probes through ReadProcessMemory instead of SEH memcpy
        // so host VEH handlers (VODKA/LARP) never log first-chance 0xc0000005 on page boundaries.
        self.read(addr, out)
    }

    fn fast_copy_in_place(&self, dst: usize, src: *const u8, len: usize) -> bool {
        if dst < 0x10000 || len == 0 {
            return false;
        }
        #[cfg(has_seh_scan)]
        {
            unsafe { gta6_tr_seh_copy(dst as *mut u8, src, len) != 0 }
        }
        #[cfg(not(has_seh_scan))]
        {
            let slice = unsafe { std::slice::from_raw_parts(src, len) };
            self.write(dst, slice)
        }
    }
}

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
                size: mbi.RegionSize,
                tier,
            });
        }
        if next_addr <= addr {
            break;
        }
        addr = next_addr;
    }
    regions.sort_unstable_by_key(|r| (r.tier, r.base));
    regions
}

fn scan_range(
    mem: &WinMem,
    region: &RwRegion,
    start: usize,
    len: usize,
    stride_qwords: usize,
    gentle_yield: bool,
    table: &TranslationTable,
    tracked: &mut HashMap<usize, Prd0Sig>,
    hot: &mut HotZones,
    buf: &mut [u64],
    log: &dyn LogSink,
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
                            try_patch_live_prd0(mem, base, table, tracked, log)
                        {
                            hot.record(base);
                            if is_new {
                                new_prd0 += 1;
                                total_patched += patched;
                            }
                        }
                    }
                }
                if fault_off != usize::MAX {
                    cur = (probe_start + fault_off + 0x1000) & !0xFFF;
                    continue;
                }
            }

            cur = slice_end;
            if gentle_yield {
                since_yield += slice_raw_len;
                if since_yield >= 128 * 1024 * 1024 {
                    since_yield = 0;
                    unsafe {
                        Sleep(1);
                    }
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
            if qwords > 0 && mem.read(cur_addr, byte_slice) {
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
                                    try_patch_live_prd0(mem, base, table, tracked, log)
                                {
                                    hot.record(base);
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
                    let mut qi =
                        ((0x10usize.wrapping_sub(cur_addr & align_mask)) & align_mask) / 8;
                    while qi < qwords {
                        if buf[qi] == PRD0_MAGIC_AND_VER {
                            let match_addr = cur_addr + qi * 8;
                            if match_addr < buf_start || match_addr >= buf_end {
                                if match_addr >= region.base + 0x10 {
                                    let base = match_addr - 0x10;
                                    if let Some((is_new, n)) =
                                        try_patch_live_prd0(mem, base, table, tracked, log)
                                    {
                                        hot.record(base);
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
                    unsafe {
                        Sleep(1);
                    }
                }
            }
        }
        (new_prd0, total_patched)
    }
}

fn scan_process_full(
    mem: &WinMem,
    regions: &[RwRegion],
    stride_qwords: usize,
    gentle_yield: bool,
    table: &TranslationTable,
    tracked: &mut HashMap<usize, Prd0Sig>,
    hot: &mut HotZones,
    buf: &mut [u64],
    log: &dyn LogSink,
) -> (usize, usize) {
    let mut new_prd0 = 0usize;
    let mut total_patched = 0usize;
    for r in regions {
        let (f, p) = scan_range(
            mem,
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

fn scan_hot_full(
    mem: &WinMem,
    regions: &[RwRegion],
    table: &TranslationTable,
    tracked: &mut HashMap<usize, Prd0Sig>,
    hot: &mut HotZones,
    buf: &mut [u64],
    log: &dyn LogSink,
) -> (usize, usize) {
    let mut new_prd0 = 0usize;
    let mut total_patched = 0usize;
    for r in regions {
        if !hot.is_hot_region(r) {
            continue;
        }
        // Only scan the 1 GiB slabs within `r` that are hot so giant reservations never bloat scan time.
        let r_end = r.base.saturating_add(r.size);
        let g0 = r.base >> 30;
        let g1 = r_end.saturating_sub(1) >> 30;
        for g in g0..=g1 {
            if !hot.gigs.contains(&g) {
                continue;
            }
            let s = r.base.max(g << 30);
            let e = r_end.min((g + 1) << 30);
            if e > s {
                let (f, p) =
                    scan_range(mem, r, s, e - s, 256, false, table, tracked, hot, buf, log);
                new_prd0 += f;
                total_patched += p;
            }
        }
    }
    (new_prd0, total_patched)
}

fn scan_new_and_cold(
    mem: &WinMem,
    regions: &[RwRegion],
    seen_regions: &mut HashMap<usize, usize>,
    table: &TranslationTable,
    tracked: &mut HashMap<usize, Prd0Sig>,
    hot: &mut HotZones,
    cold_cursor: &mut usize,
    do_cold: bool,
    buf: &mut [u64],
    log: &dyn LogSink,
) -> (usize, usize) {
    let mut new_prd0 = 0usize;
    let mut total_patched = 0usize;
    const NEW_BUDGET_MAX: usize = 512 * 1024 * 1024;
    const COLD_BUDGET: usize = 512 * 1024 * 1024;

    let mut new_budget = NEW_BUDGET_MAX;
    for r in regions {
        let prev_size = seen_regions.get(&r.base).copied().unwrap_or(0);
        if r.size > prev_size && new_budget > 0 {
            let s = r.base.saturating_add(prev_size);
            let avail = r.size - prev_size;
            let take = avail.min(new_budget);
            let (f, p) = scan_range(mem, r, s, take, 256, false, table, tracked, hot, buf, log);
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

    if do_cold {
        let mut c_budget = COLD_BUDGET;
        let mut c_cur = *cold_cursor;
        for r in regions {
            let r_end = r.base.saturating_add(r.size);
            if r_end <= c_cur {
                continue;
            }
            // Walk only non-hot 1 GiB slices inside each region
            let g0 = r.base.max(c_cur) >> 30;
            let g1 = r_end.saturating_sub(1) >> 30;
            for g in g0..=g1 {
                if hot.gigs.contains(&g) {
                    continue;
                }
                let s = r.base.max(c_cur).max(g << 30);
                let e = r_end.min((g + 1) << 30);
                if e <= s {
                    continue;
                }
                let take = (e - s).min(c_budget);
                if take > 0 {
                    let (f, p) =
                        scan_range(mem, r, s, take, 256, true, table, tracked, hot, buf, log);
                    new_prd0 += f;
                    total_patched += p;
                    c_cur = s + take;
                    c_budget -= take;
                }
                if c_budget == 0 {
                    break;
                }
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

unsafe extern "system" fn worker_thread(_param: *mut c_void) -> u32 {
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
    let log = FileLogger::new(&dir);
    log.log("========================================");
    log.log(&format!(
        "gta6_tr v{} loaded! ({})",
        LOADER_VERSION,
        if cfg!(has_seh_scan) {
            "Hybrid CText::Get 0ms hook + SEH hot-gig PRD0 fallback"
        } else {
            "Hybrid CText::Get 0ms hook + PRD0 fallback"
        }
    ));
    log.log(&format!(
        "[INFO] Mod directory: {} ({})",
        dir.display(),
        affinity_desc
    ));

    let table: &'static TranslationTable = Box::leak(Box::new(TranslationTable::load(&[dir], &log)));
    if table.map.is_empty() {
        log.log("[STOP] No translations found (.trbin / *_tr.tsv / *_tr.json). Exiting.");
        return 0;
    }

    let mem = WinMem {
        proc_h: GetCurrentProcess(),
    };
    let fast_test = std::env::var("GTA6_TR_FAST_SCAN").is_ok();
    let disable_hook = std::env::var("GTA6_TR_NO_HOOK").is_ok();
    let mut hook_active = false;
    let mut hook_attempts = 0u32;
    let mut hook_logged_hits = 0u64;

    if !disable_hook {
        hook_attempts += 1;
        if let Some(ctext_addr) = find_ctext_get_windows(&mem, fast_test) {
            hook_active = install_ctext_hook_windows(&mem, ctext_addr, table, &log);
        }
    }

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

    if !fast_test {
        Sleep(500);
    }

    let mut pass = 0u32;
    let mut tick = 0u32;
    loop {
        if !disable_hook && !hook_active && hook_attempts < 40 {
            hook_attempts += 1;
            if let Some(ctext_addr) = find_ctext_get_windows(&mem, fast_test) {
                hook_active = install_ctext_hook_windows(&mem, ctext_addr, table, &log);
            }
        }
        if hook_active {
            let hits = CTEXT_HITS.load(Ordering::Relaxed);
            if (hook_logged_hits == 0 && hits > 0)
                || (hook_logged_hits < 1000 && hits >= 1000)
                || (hook_logged_hits < 10000 && hits >= 10000)
            {
                hook_logged_hits = hits;
                log.log(&format!("[HOOK] CText::Get live translations: {} hits", hits));
            }
        }

        let (reused, reused_patched) = recheck_tracked_slots(&mem, table, &mut tracked, &log);
        if reused > 0 {
            log.log(&format!(
                "[FAST-RECHECK] reused PRD0s={}, patched={}, tracked={}",
                reused,
                reused_patched,
                tracked.len()
            ));
        }

        // Refresh VirtualQuery map every 12 ticks (~300 ms, or ~3 s when hook is active)
        let refresh_regions =
            fast_test || hot.is_empty() || cached_regions.is_empty() || tick % 12 == 0;
        if refresh_regions {
            cached_regions = collect_rw_regions();
        }

        pass += 1;
        let scan_t0 = Instant::now();
        let (found, patched) = if fast_test {
            scan_process_full(
                &mem,
                &cached_regions,
                1,
                false,
                table,
                &mut tracked,
                &mut hot,
                &mut scan_buf,
                &log,
            )
        } else if hot.is_empty() {
            let stride_q = if pass % 15 == 0 { 32 } else { 256 };
            let (f, p) = scan_process_full(
                &mem,
                &cached_regions,
                stride_q,
                false,
                table,
                &mut tracked,
                &mut hot,
                &mut scan_buf,
                &log,
            );
            if !hot.is_empty() {
                for r in &cached_regions {
                    seen_regions.insert(r.base, r.size);
                }
            }
            (f, p)
        } else {
            let (mut f, mut p) = scan_hot_full(
                &mem,
                &cached_regions,
                table,
                &mut tracked,
                &mut hot,
                &mut scan_buf,
                &log,
            );
            if refresh_regions {
                let do_cold = tick % 24 == 0;
                let (nf, np) = scan_new_and_cold(
                    &mem,
                    &cached_regions,
                    &mut seen_regions,
                    table,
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
                "[SCAN #{}] new/updated PRD0s={}, patched={}, tracked={}, hot_gigs={}, hook={}, ms={}",
                pass,
                found,
                patched,
                tracked.len(),
                hot.gigs.len(),
                hook_active,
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
        // When CText::Get hook is active, PRD0 scanner acts as a low-overhead safety net (250 ms).
        let sleep_ms = if hot.is_empty() {
            200
        } else if hook_active {
            250
        } else {
            25
        };
        Sleep(sleep_ms);
    }
    0
}
