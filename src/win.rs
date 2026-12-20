//! Windows native DLL / ASI loader backend (VODKA, LARP / LarpCity, VIctory, ViceHook).

use std::collections::{HashMap, HashSet};
use std::ffi::c_void;
use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use crate::tr::{
    HotZones, LogSink, MemAccess, Prd0Sig, RwRegion, TranslationTable, LOADER_VERSION,
    MAX_MAPPED_SCAN_SIZE, PRD0_MAGIC_AND_VER, recheck_tracked_slots, try_patch_live_prd0,
};

const DLL_PROCESS_ATTACH: u32 = 1;
const MEM_COMMIT: u32 = 0x1000;
const MEM_PRIVATE: u32 = 0x20000;
const MEM_MAPPED: u32 = 0x40000;
const PAGE_READWRITE: u32 = 0x04;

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
    fn gta6_tr_seh_read(src: *const u8, dst: *mut u8, len: usize) -> i32;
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
        if addr < 0x10000 || out.is_empty() {
            return false;
        }
        #[cfg(has_seh_scan)]
        {
            unsafe { gta6_tr_seh_read(addr as *const u8, out.as_mut_ptr(), out.len()) != 0 }
        }
        #[cfg(not(has_seh_scan))]
        {
            self.read(addr, out)
        }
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
            "SEH instant hot-gig scanner + bulk patcher"
        } else {
            "bulk patcher"
        }
    ));
    log.log(&format!(
        "[INFO] Mod directory: {} ({})",
        dir.display(),
        affinity_desc
    ));

    let table = TranslationTable::load(&[dir], &log);
    if table.map.is_empty() {
        log.log("[STOP] No translations found (.trbin / *_tr.tsv / *_tr.json). Exiting.");
        return 0;
    }

    let mem = WinMem {
        proc_h: GetCurrentProcess(),
    };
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
        let (reused, reused_patched) = recheck_tracked_slots(&mem, &table, &mut tracked, &log);
        if reused > 0 {
            log.log(&format!(
                "[FAST-RECHECK] reused PRD0s={}, patched={}, tracked={}",
                reused,
                reused_patched,
                tracked.len()
            ));
        }

        // Refresh VirtualQuery map every 12 ticks (~300 ms) or before first PRD0 discovery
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
                &table,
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
                &table,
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
                &table,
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
        Sleep(if hot.is_empty() { 200 } else { 25 });
    }
    0
}
