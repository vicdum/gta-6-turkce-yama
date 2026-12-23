//! Native Linux PengVIn Mod ABI v1 backend (`libgta6_tr.so`).
//!
//! Exports `pengvin_mod_entry` matching `crates/pengvin-mod/include/pengvin_mod.h`
//! (ABI v1.0+, zero external crates):
//! - Uses PengVIn's guarded `host->memory.read` / `host->memory.write` for VRAM-coherent,
//!   signal-safe PRD0 patching.
//! - On ABI v1.1+, uses PengVIn's `host->memory_ext.run_guarded` for zero-copy, zero-syscall
//!   2048B-stride scanning across title memory regions enumerated from `/proc/self/maps`
//!   (including Vulkan unified-memory `/dev/dri/renderD*` & `/dev/nvidia*` inside `[4 MiB, 128 GiB)`,
//!   `/memfd:`, `/dmabuf:`, and anonymous XMem regions, coalescing adjacent VMAs).
//! - Registers a live toggle in `Pause -> Settings -> PengVIn -> Mods` (`enabled`), logs to
//!   `.pengvin/logs/<mod-id>.log`, shows a startup toast, and joins its worker thread cleanly
//!   on `callbacks->shutdown`.

use std::collections::{HashMap, HashSet};
use std::ffi::{CStr, c_char, c_int, c_void};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::mem::size_of;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicPtr, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

#[repr(C)]
struct DlInfo {
    dli_fname: *const c_char,
    dli_fbase: *mut c_void,
    dli_sname: *const c_char,
    dli_saddr: *mut c_void,
}

extern "C" {
    fn dladdr(addr: *const c_void, info: *mut DlInfo) -> c_int;
}

fn get_so_dir() -> Option<PathBuf> {
    let mut info = DlInfo {
        dli_fname: std::ptr::null(),
        dli_fbase: std::ptr::null_mut(),
        dli_sname: std::ptr::null(),
        dli_saddr: std::ptr::null_mut(),
    };
    let ok = unsafe { dladdr(pengvin_mod_entry as *const c_void, &mut info) };
    if ok != 0 && !info.dli_fname.is_null() {
        let s = unsafe { CStr::from_ptr(info.dli_fname) }.to_string_lossy();
        let p = PathBuf::from(s.as_ref());
        if let Some(parent) = p.parent() {
            if !parent.as_os_str().is_empty() {
                return Some(parent.to_path_buf());
            }
        }
    }
    None
}

use crate::tr::{
    HotZones, LogSink, MemAccess, Prd0Sig, RwRegion, TranslationTable, CTEXT_GET_BODY_PATTERN,
    CTEXT_GET_DEFAULT_RVA, LOADER_VERSION, MAX_MAPPED_SCAN_SIZE, PRD0_MAGIC_AND_VER,
    matches_ctext_get_body, recheck_tracked_slots, try_patch_live_prd0,
};

const PENGVIN_MOD_ABI_VERSION: u32 = 1;
const PENGVIN_LOG_INFO: u8 = 2;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PengvinUtf8 {
    pub data: *const u8,
    pub len: usize,
}

impl PengvinUtf8 {
    #[inline]
    fn from_str(s: &str) -> Self {
        Self {
            data: s.as_ptr(),
            len: s.len(),
        }
    }

    unsafe fn to_string_lossy(self) -> String {
        if self.data.is_null() || self.len == 0 {
            return String::new();
        }
        let slice = std::slice::from_raw_parts(self.data, self.len);
        String::from_utf8_lossy(slice).into_owned()
    }
}

type ConfigBoolFn = unsafe extern "C" fn(user: usize, id: u32, value: bool);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PengvinConfigApi {
    pub ctx: usize,
    pub register_bool: Option<
        unsafe extern "C" fn(
            ctx: usize,
            key: PengvinUtf8,
            label: PengvinUtf8,
            description: PengvinUtf8,
            default_val: bool,
            on_change: Option<ConfigBoolFn>,
            user: usize,
        ) -> u32,
    >,
    pub _reg_other: [usize; 4],
    pub get_bool: Option<unsafe extern "C" fn(ctx: usize, id: u32) -> bool>,
    pub _rest: [usize; 7],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PengvinMemoryApi {
    pub read: Option<unsafe extern "C" fn(addr: usize, out: *mut u8, len: usize) -> bool>,
    pub write: Option<unsafe extern "C" fn(addr: usize, data: *const u8, len: usize) -> bool>,
    pub is_readable: Option<unsafe extern "C" fn(addr: usize, len: usize) -> bool>,
    pub find_pattern:
        Option<unsafe extern "C" fn(start: usize, len: usize, pattern: PengvinUtf8) -> usize>,
    pub call_win64: usize,
    pub title_tls_block: usize,
    pub win32_tid: usize,
}

type GuardedFn = unsafe extern "C" fn(arg: usize);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PengvinMemoryExtApi {
    pub ctx: usize,
    pub run_guarded: Option<
        unsafe extern "C" fn(
            ctx: usize,
            func: GuardedFn,
            arg: usize,
            out_signal: *mut u32,
            out_addr: *mut usize,
        ) -> bool,
    >,
    pub _rest: [usize; 5],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PengvinRegs {
    pub xmm: [[u64; 2]; 16],
    pub rsp: u64,
    pub r15: u64,
    pub r14: u64,
    pub r13: u64,
    pub r12: u64,
    pub rbp: u64,
    pub rdi: u64,
    pub rsi: u64,
    pub rbx: u64,
    pub r11: u64,
    pub r10: u64,
    pub r9: u64,
    pub r8: u64,
    pub rdx: u64,
    pub rcx: u64,
    pub rax: u64,
    pub flags: u64,
    pub ret: u64,
}

type PengvinHookCb = unsafe extern "C" fn(user: usize, regs: *mut PengvinRegs);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PengvinHooksApi {
    pub ctx: usize,
    pub stage_patch: Option<
        unsafe extern "C" fn(usize, usize, *const u8, *const u8, usize) -> bool,
    >,
    pub stage_entry: Option<
        unsafe extern "C" fn(
            ctx: usize,
            addr: usize,
            expected: *const u8,
            expected_len: usize,
            before: Option<PengvinHookCb>,
            after: Option<PengvinHookCb>,
            user: usize,
            gate: *const u64,
        ) -> bool,
    >,
    pub stage_call: Option<
        unsafe extern "C" fn(
            usize,
            usize,
            usize,
            Option<PengvinHookCb>,
            Option<PengvinHookCb>,
            usize,
            *const u64,
            bool,
        ) -> bool,
    >,
    pub install_detour: Option<
        unsafe extern "C" fn(
            ctx: usize,
            target: usize,
            expected: *const u8,
            expected_len: usize,
            detour: usize,
            out_trampoline: *mut usize,
        ) -> bool,
    >,
    pub remove_detour: Option<unsafe extern "C" fn(ctx: usize, target: usize) -> bool>,
    pub trampoline_for: Option<unsafe extern "C" fn(addr: usize) -> usize>,
    pub alloc_near_stub: Option<unsafe extern "C" fn(code: *const u8, len: usize) -> usize>,
}

/// Prefix of `pengvin_host_api_t` up through ABI v1.1 `memory_ext` (exact offsets verified below).
#[repr(C)]
pub struct PengvinHostApi {
    pub abi_version: u32,
    pub size: u32,
    pub title_base: usize,
    pub title_image_size: u32,
    pub title_timestamp: u32,
    pub mod_id: PengvinUtf8,
    pub data_dir: PengvinUtf8,
    pub ctx: usize,
    pub log: Option<unsafe extern "C" fn(ctx: usize, level: u8, msg: PengvinUtf8)>,
    pub toast: Option<unsafe extern "C" fn(ctx: usize, msg: PengvinUtf8, duration_ms: u32)>,
    pub actions: [usize; 2],
    pub config: PengvinConfigApi,
    pub natives: [usize; 5],
    pub memory: PengvinMemoryApi,
    pub hooks: PengvinHooksApi,
    pub input: [usize; 9],
    pub audio: [usize; 22],
    pub events: [usize; 4],
    pub world: [usize; 7],
    // ABI v1.1 extensions (check `host.size >= ABI_V1_1_MIN_SIZE` before reading!)
    pub mod_dir: PengvinUtf8,
    pub actions_ext: [usize; 4],
    pub memory_ext: PengvinMemoryExtApi,
}

#[repr(C)]
pub struct PengvinModCallbacks {
    pub size: u32,
    pub _pad: u32,
    pub user: usize,
    pub tick: Option<unsafe extern "C" fn(user: usize, frame: u32, dt: f64, player_ready: bool)>,
    pub overlay: Option<unsafe extern "C" fn(user: usize, surface: *const core::ffi::c_void)>,
    pub on_key: Option<
        unsafe extern "C" fn(user: usize, vk: u8, down: bool, repeats: u16, modifiers: u8) -> bool,
    >,
    pub on_mouse: Option<
        unsafe extern "C" fn(user: usize, buttons: u8, dx: i32, dy: i32, wheel: i32) -> bool,
    >,
    pub on_gamepad: Option<
        unsafe extern "C" fn(
            user: usize,
            slot: u32,
            connected: bool,
            pad: *mut core::ffi::c_void,
        ) -> u32,
    >,
    pub shutdown: Option<unsafe extern "C" fn(user: usize)>,
}

/// Minimum `host->size` for ABI v1.0 (everything up to `world`, before `mod_dir`).
const ABI_V1_0_MIN_SIZE: usize = 704;
/// Minimum `host->size` for `mod_dir`.
const ABI_V1_1_MOD_DIR_END: usize = 720;
/// Minimum `host->size` for `memory_ext.run_guarded`.
const ABI_V1_1_MEM_EXT_END: usize = 808;

// Compile-time ABI layout verification against `crates/pengvin-mod/include/pengvin_mod.h`.
const _: () = {
    assert!(size_of::<PengvinUtf8>() == 16);
    assert!(size_of::<PengvinConfigApi>() == 112);
    assert!(size_of::<PengvinMemoryApi>() == 56);
    assert!(size_of::<PengvinHooksApi>() == 64);
    assert!(size_of::<PengvinRegs>() == 400);
    assert!(size_of::<PengvinMemoryExtApi>() == 56);
    assert!(size_of::<PengvinModCallbacks>() == 64);
    assert!(size_of::<PengvinHostApi>() == ABI_V1_1_MEM_EXT_END);
};

#[derive(Clone, Copy)]
struct PengvinLog {
    ctx: usize,
    log_fn: Option<unsafe extern "C" fn(usize, u8, PengvinUtf8)>,
    toast_fn: Option<unsafe extern "C" fn(usize, PengvinUtf8, u32)>,
}

impl PengvinLog {
    fn toast(&self, msg: &str, duration_ms: u32) {
        if let Some(f) = self.toast_fn {
            unsafe {
                f(self.ctx, PengvinUtf8::from_str(msg), duration_ms);
            }
        }
    }
}

impl LogSink for PengvinLog {
    fn log(&self, msg: &str) {
        if let Some(f) = self.log_fn {
            unsafe {
                f(self.ctx, PENGVIN_LOG_INFO, PengvinUtf8::from_str(msg));
            }
        }
    }
}

#[derive(Clone, Copy)]
struct PengvinMem {
    read_fn: unsafe extern "C" fn(usize, *mut u8, usize) -> bool,
    write_fn: unsafe extern "C" fn(usize, *const u8, usize) -> bool,
    guard_ctx: usize,
    run_guarded_fn: Option<
        unsafe extern "C" fn(usize, GuardedFn, usize, *mut u32, *mut usize) -> bool,
    >,
}

struct GuardReadArgs {
    src: usize,
    dst: *mut u8,
    len: usize,
}

unsafe extern "C" fn guard_read_cb(arg: usize) {
    let a = &*(arg as *const GuardReadArgs);
    std::ptr::copy_nonoverlapping(a.src as *const u8, a.dst, a.len);
}

struct GuardScanArgs {
    base: usize,
    len: usize,
    stride: usize,
    out: *mut usize,
    max_out: usize,
    found: usize,
    /// Offset of the probe currently being read so a SIGSEGV/SIGBUS skips only the
    /// faulting 4 KiB page (`run_guarded`'s `out_addr` reports RIP, not si_addr).
    last_off: usize,
}

unsafe extern "C" fn guard_scan_cb(arg: usize) {
    let a = &mut *(arg as *mut GuardScanArgs);
    let mut off = 0usize;
    while off + 8 <= a.len {
        std::ptr::write_volatile(&mut a.last_off, off);
        let val = std::ptr::read_volatile((a.base + off) as *const u64);
        if val == PRD0_MAGIC_AND_VER && a.found < a.max_out {
            *a.out.add(a.found) = a.base + off;
            a.found += 1;
        }
        off += a.stride;
    }
}

impl MemAccess for PengvinMem {
    fn read(&self, addr: usize, out: &mut [u8]) -> bool {
        if addr < 0x10000 || out.is_empty() {
            return false;
        }
        unsafe { (self.read_fn)(addr, out.as_mut_ptr(), out.len()) }
    }

    fn write(&self, addr: usize, data: &[u8]) -> bool {
        if addr < 0x10000 || data.is_empty() {
            return false;
        }
        unsafe { (self.write_fn)(addr, data.as_ptr(), data.len()) }
    }

    fn read_fast(&self, addr: usize, out: &mut [u8]) -> bool {
        if addr < 0x10000 || out.is_empty() {
            return false;
        }
        if let Some(run_guarded) = self.run_guarded_fn {
            let args = GuardReadArgs {
                src: addr,
                dst: out.as_mut_ptr(),
                len: out.len(),
            };
            let mut sig = 0u32;
            let mut fault_addr = 0usize;
            return unsafe {
                run_guarded(
                    self.guard_ctx,
                    guard_read_cb,
                    &args as *const GuardReadArgs as usize,
                    &mut sig,
                    &mut fault_addr,
                )
            };
        }
        self.read(addr, out)
    }

    // Keep in-place writes routed through `host->memory.write` so PengVIn's VRAM/coherence
    // write notifier always sees string updates cleanly.
}

static CTEXT_TABLE: AtomicPtr<TranslationTable> = AtomicPtr::new(std::ptr::null_mut());
static CTEXT_ENABLED: AtomicBool = AtomicBool::new(true);
static CTEXT_ORIG: AtomicUsize = AtomicUsize::new(0);
static CTEXT_HITS: AtomicU64 = AtomicU64::new(0);

unsafe extern "C" fn ctext_after_cb(_user: usize, regs: *mut PengvinRegs) {
    if regs.is_null() || !CTEXT_ENABLED.load(Ordering::Relaxed) {
        return;
    }
    let table_ptr = CTEXT_TABLE.load(Ordering::Acquire);
    if table_ptr.is_null() {
        return;
    }
    let ptr = (*regs).rax as *const u8;
    if !ptr.is_null() {
        if let Some(tr_ptr) = (*table_ptr).translate_cstr_ptr(ptr) {
            (*regs).rax = tr_ptr as u64;
            CTEXT_HITS.fetch_add(1, Ordering::Relaxed);
        }
    }
}

unsafe extern "win64" fn ctext_win64_detour(rcx: usize, rdx: usize, r8: usize) -> *const u8 {
    let orig_addr = CTEXT_ORIG.load(Ordering::Acquire);
    if orig_addr == 0 {
        return std::ptr::null();
    }
    let orig: unsafe extern "win64" fn(usize, usize, usize) -> *const u8 =
        std::mem::transmute(orig_addr);
    let ptr = orig(rcx, rdx, r8);
    if !CTEXT_ENABLED.load(Ordering::Relaxed) || ptr.is_null() {
        return ptr;
    }
    let table_ptr = CTEXT_TABLE.load(Ordering::Acquire);
    if !table_ptr.is_null() {
        if let Some(tr_ptr) = (*table_ptr).translate_cstr_ptr(ptr) {
            CTEXT_HITS.fetch_add(1, Ordering::Relaxed);
            return tr_ptr;
        }
    }
    ptr
}

struct SharedState {
    stop: AtomicBool,
    enabled: AtomicBool,
    detour_ctx: usize,
    detour_target: usize,
    remove_detour: Option<unsafe extern "C" fn(usize, usize) -> bool>,
    worker: Mutex<Option<JoinHandle<()>>>,
}

unsafe extern "C" fn on_enabled_change(user: usize, _id: u32, value: bool) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        CTEXT_ENABLED.store(value, Ordering::Relaxed);
        if user != 0 {
            let state = &*(user as *const SharedState);
            state.enabled.store(value, Ordering::Relaxed);
        }
    }));
}

unsafe extern "C" fn on_shutdown(user: usize) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        CTEXT_ENABLED.store(false, Ordering::SeqCst);
        if user == 0 {
            return;
        }
        let state = Arc::from_raw(user as *const SharedState);
        if state.detour_target != 0 {
            if let Some(rm) = state.remove_detour {
                let _ = rm(state.detour_ctx, state.detour_target);
            }
        }
        state.stop.store(true, Ordering::SeqCst);
        let handle = state.worker.lock().ok().and_then(|mut g| g.take());
        if let Some(h) = handle {
            let _ = h.join();
        }
    }));
}

/// Enumerate readable title/XMem regions from `/proc/self/maps`.
///
/// PengVIn maps Xbox unified title memory inside `SPACE` (`[4 MiB, 128 GiB)`) via:
/// - Vulkan unified-memory GEM mappings (`/dev/dri/renderD*` on RADV/ANV, `/dev/nvidia*` on NVIDIA),
/// - `memfd("title memory")` + `MAP_SHARED` (`rw-s`, path `/memfd:title memory (deleted)`),
/// - `udmabuf` (`anon_inode:dmabuf` / `/dmabuf:`), and anonymous CPU-only XMem chunks,
/// - plus dirty write-watched pages temporarily flipped to `PROT_READ` (`r--s` / `r--p`).
///
/// `host->memory.write` transparently handles write-watched pages via PengVIn's `Order::Dirty`
/// fault handler and notifies VRAM coherence. Adjacent VMAs of the same tier are coalesced so
/// tens of thousands of `/dev/dri/renderD128` stream-pager VMAs collapse into contiguous slabs.
fn collect_linux_rw_regions() -> Vec<RwRegion> {
    const TITLE_VA_START: usize = 0x0040_0000; // 4 MiB
    const TITLE_VA_END: usize = 0x20_0000_0000; // 128 GiB (PengVIn unified memory SPACE)
    const TITLE_VA_EXT_END: usize = 0x4000_0000_0000; // 46-bit SMEM shadow ceiling

    let mut regions = Vec::with_capacity(512);
    let Ok(f) = File::open("/proc/self/maps") else {
        return regions;
    };
    let reader = BufReader::new(f);
    for line in reader.lines().flatten() {
        let mut cols = line.split_whitespace();
        let Some(range) = cols.next() else { continue };
        let Some(perms) = cols.next() else { continue };
        let pb = perms.as_bytes();
        if pb.len() < 4 || pb[0] != b'r' {
            continue;
        }
        let is_write = pb[1] == b'w';
        let is_exec = pb[2] == b'x';

        let Some((s_hex, e_hex)) = range.split_once('-') else {
            continue;
        };
        let (Ok(start), Ok(end)) = (
            usize::from_str_radix(s_hex, 16),
            usize::from_str_radix(e_hex, 16),
        ) else {
            continue;
        };
        if end <= start || start < 0x10000 {
            continue;
        }
        let size = end - start;
        if size < 0x1000 {
            continue;
        }
        // Columns: range perms offset dev inode [pathname...]
        let _offset = cols.next();
        let _dev = cols.next();
        let _inode = cols.next();
        let path_first = cols.next().unwrap_or("");

        let in_title_va_space = (TITLE_VA_START..TITLE_VA_END).contains(&start);
        let in_ext_title_space = (TITLE_VA_START..TITLE_VA_EXT_END).contains(&start);

        // GPU/DRM unified-memory mappings are ONLY scanned strictly inside PengVIn's title VA
        // window `[4 MiB, 128 GiB)` — never driver command rings or MMIO mapped in high 0x7f... VA.
        let is_gpu_title_mem = in_title_va_space
            && (path_first.starts_with("/dev/dri/renderD")
                || path_first.starts_with("/dev/dri/card")
                || path_first.starts_with("/dev/nvidia")
                || path_first == "/dev/kfd");

        if path_first == "[stack]"
            || path_first == "[vvar]"
            || path_first == "[vdso]"
            || path_first == "[vsyscall]"
            || (path_first.starts_with("/dev/")
                && !path_first.starts_with("/dev/shm/")
                && path_first != "/dev/zero"
                && !is_gpu_title_mem)
        {
            continue;
        }

        let is_memfd = path_first.starts_with("/memfd:");
        let is_dmabuf = path_first.starts_with("/dmabuf")
            || path_first.starts_with("anon_inode:dmabuf")
            || path_first.contains("udmabuf");
        let is_shm = path_first.starts_with("/dev/shm/") || path_first == "/dev/zero";
        let is_anon = path_first.is_empty() || path_first.starts_with("[anon");
        let is_heap = path_first == "[heap]";
        let is_title_backing = is_memfd || is_dmabuf || is_shm || is_anon || is_heap;

        if is_gpu_title_mem {
            if is_exec && !is_write {
                continue;
            }
        } else if is_title_backing {
            // Skip pure executable code mappings (`r-xp` / `r-xs`).
            if is_exec && !is_write {
                continue;
            }
            // Read-only (`r--s` / `r--p`) is only scanned for PengVIn memfd/dmabuf or
            // anonymous regions inside PengVIn's title address window (dirty write-watch).
            if !is_write && !is_memfd && !is_dmabuf && !in_ext_title_space {
                continue;
            }
        } else {
            // Regular file-backed mapping: only consider small writable non-exec data segments,
            // skipping system libraries, fonts, caches, and our own .trbin.
            if !is_write || is_exec || size > MAX_MAPPED_SCAN_SIZE {
                continue;
            }
            if path_first.starts_with("/usr/")
                || path_first.starts_with("/lib")
                || path_first.starts_with("/etc/")
                || path_first.contains(".so")
                || path_first.ends_with(".trbin")
                || path_first.contains("/.cache/")
            {
                continue;
            }
        }

        // Priority tiers:
        //   0 = PengVIn memfd/dmabuf/anon title stores inside title VA space (fast CPU RAM)
        //   1 = PengVIn unified memory DRM/GPU title mappings inside [4 MiB, 128 GiB)
        //   2 = other anonymous/heap/shm RW regions
        //   3 = small writable file-backed data segments
        let tier = if is_gpu_title_mem {
            1
        } else if !is_title_backing {
            3
        } else if is_memfd || is_dmabuf || in_ext_title_space {
            0
        } else {
            2
        };
        regions.push(RwRegion {
            base: start,
            size,
            tier,
        });
    }
    regions.sort_unstable_by_key(|r| (r.tier, r.base));

    let mut coalesced: Vec<RwRegion> = Vec::with_capacity(regions.len().min(512));
    for r in regions {
        if let Some(last) = coalesced.last_mut() {
            if last.tier == r.tier && last.base.saturating_add(last.size) == r.base {
                last.size = last.size.saturating_add(r.size);
                continue;
            }
        }
        coalesced.push(r);
    }
    coalesced
}

fn scan_range(
    mem: &PengvinMem,
    region: &RwRegion,
    start: usize,
    len: usize,
    stride_qwords: usize,
    gentle_yield: bool,
    stop: &AtomicBool,
    table: &TranslationTable,
    tracked: &mut HashMap<usize, Prd0Sig>,
    hot: &mut HotZones,
    buf: &mut [u64],
    log: &dyn LogSink,
) -> (usize, usize) {
    let mut new_prd0 = 0usize;
    let mut total_patched = 0usize;
    let stride_bytes = stride_qwords * 8;
    let align_mask = stride_bytes - 1;

    if let Some(run_guarded) = mem.run_guarded_fn {
        let mut matches = [0usize; 256];
        let mut cur = start;
        let end = start.saturating_add(len);
        let mut since_yield = 0usize;

        while cur + 8 <= end && !stop.load(Ordering::Relaxed) {
            let slice_end = cur.saturating_add(4 * 1024 * 1024).min(end);
            let slice_raw_len = slice_end - cur;
            let first_off = if stride_qwords == 1 {
                0
            } else {
                (0x10usize.wrapping_sub(cur & align_mask)) & align_mask
            };
            if first_off + 8 <= slice_raw_len {
                let probe_start = cur + first_off;
                let probe_len = slice_raw_len - first_off;
                let mut args = GuardScanArgs {
                    base: probe_start,
                    len: probe_len,
                    stride: stride_bytes,
                    out: matches.as_mut_ptr(),
                    max_out: matches.len(),
                    found: 0,
                    last_off: 0,
                };
                let mut sig = 0u32;
                let mut fault_rip = 0usize;
                let ok = unsafe {
                    run_guarded(
                        mem.guard_ctx,
                        guard_scan_cb,
                        &mut args as *mut GuardScanArgs as usize,
                        &mut sig,
                        &mut fault_rip,
                    )
                };
                for &match_addr in &matches[..args.found] {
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
                if !ok {
                    // Concurrent unmap/mprotect mid-slice: `args.last_off` records the exact
                    // faulting read offset (PengVIn's `out_addr` is RIP, not si_addr).
                    let fault_va = probe_start.saturating_add(args.last_off);
                    let next_page = (fault_va.saturating_add(0x1000)) & !0xFFF;
                    cur = if next_page > cur && next_page <= slice_end {
                        next_page
                    } else {
                        slice_end
                    };
                    continue;
                }
            }
            cur = slice_end;
            if gentle_yield {
                since_yield += slice_raw_len;
                if since_yield >= 128 * 1024 * 1024 {
                    since_yield = 0;
                    thread::sleep(Duration::from_millis(1));
                }
            }
        }
        return (new_prd0, total_patched);
    }

    // ABI v1.0 fallback: chunked reads via `host->memory.read`
    let buf_bytes_len = buf.len() * 8;
    let buf_start = buf.as_ptr() as usize;
    let buf_end = buf_start + buf_bytes_len;
    let mut offset = 0usize;
    let mut since_yield = 0usize;

    while offset < len && !stop.load(Ordering::Relaxed) {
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
                let mut qi = ((0x10usize.wrapping_sub(cur_addr & align_mask)) & align_mask) / 8;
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
                thread::sleep(Duration::from_millis(1));
            }
        }
    }
    (new_prd0, total_patched)
}

fn scan_hot_full(
    mem: &PengvinMem,
    regions: &[RwRegion],
    stop: &AtomicBool,
    table: &TranslationTable,
    tracked: &mut HashMap<usize, Prd0Sig>,
    hot: &mut HotZones,
    buf: &mut [u64],
    log: &dyn LogSink,
) -> (usize, usize) {
    let mut new_prd0 = 0usize;
    let mut total_patched = 0usize;
    for r in regions {
        if stop.load(Ordering::Relaxed) {
            break;
        }
        if !hot.is_hot_region(r) {
            continue;
        }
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
                let (f, p) = scan_range(
                    mem, r, s, e - s, 256, false, stop, table, tracked, hot, buf, log,
                );
                new_prd0 += f;
                total_patched += p;
            }
        }
    }
    (new_prd0, total_patched)
}

fn scan_new_and_cold(
    mem: &PengvinMem,
    regions: &[RwRegion],
    seen_regions: &mut HashMap<usize, usize>,
    stop: &AtomicBool,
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
        if stop.load(Ordering::Relaxed) {
            break;
        }
        let prev_size = seen_regions.get(&r.base).copied().unwrap_or(0);
        if r.size > prev_size && new_budget > 0 {
            let s = r.base.saturating_add(prev_size);
            let avail = r.size - prev_size;
            let take = avail.min(new_budget);
            let (f, p) =
                scan_range(mem, r, s, take, 256, false, stop, table, tracked, hot, buf, log);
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

    if do_cold && !stop.load(Ordering::Relaxed) {
        let mut c_budget = COLD_BUDGET;
        let mut c_cur = *cold_cursor;
        for r in regions {
            if stop.load(Ordering::Relaxed) {
                break;
            }
            let r_end = r.base.saturating_add(r.size);
            if r_end <= c_cur {
                continue;
            }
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
                    let (f, p) = scan_range(
                        mem, r, s, take, 256, true, stop, table, tracked, hot, buf, log,
                    );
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

fn worker_loop(
    state: Arc<SharedState>,
    log: PengvinLog,
    mem: PengvinMem,
    dirs: Vec<PathBuf>,
    hook_desc: Option<String>,
) {
    let hook_active = hook_desc.is_some();
    log.log(&format!(
        "gta6_tr v{} loaded for PengVIn (Linux native, guarded={}, hook={})",
        LOADER_VERSION,
        mem.run_guarded_fn.is_some(),
        hook_desc.as_deref().unwrap_or("prd0-fallback")
    ));

    let table: &'static TranslationTable = Box::leak(Box::new(TranslationTable::load(&dirs, &log)));
    if table.map.is_empty() {
        log.log("[STOP] No translations found (.trbin / *_tr.tsv / *_tr.json). Exiting.");
        return;
    }

    // Publish table to the 0ms CText::Get hook immediately!
    CTEXT_TABLE.store(
        table as *const TranslationTable as *mut TranslationTable,
        Ordering::Release,
    );

    log.toast(
        &format!(
            "GTA VI Türkçe Yama v{} aktif ({} satır{})",
            LOADER_VERSION,
            table.map.len(),
            if hook_active { ", 0ms hook" } else { "" }
        ),
        4000,
    );

    let mut tracked: HashMap<usize, Prd0Sig> = HashMap::new();
    let mut hot = HotZones::new();
    let mut seen_regions: HashMap<usize, usize> = HashMap::new();
    let mut scan_buf = if mem.run_guarded_fn.is_some() {
        Vec::new()
    } else {
        vec![0u64; 512 * 1024]
    };
    let mut cached_regions: Vec<RwRegion> = Vec::new();
    let mut cold_cursor: usize = 0x10000;
    let mut hook_logged_hits = 0u64;

    let fast_test = std::env::var("GTA6_TR_FAST_SCAN").is_ok();
    if !fast_test {
        for _ in 0..10 {
            if state.stop.load(Ordering::Relaxed) {
                return;
            }
            thread::sleep(Duration::from_millis(50));
        }
    }

    let mut pass = 0u32;
    let mut tick = 0u32;
    while !state.stop.load(Ordering::Relaxed) {
        if !state.enabled.load(Ordering::Relaxed) {
            thread::sleep(Duration::from_millis(100));
            continue;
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

        // `/proc/self/maps` on PengVIn can exceed 50k lines; once hot gigs are locked in,
        // refresh the full VMA list every ~2 s (`tick % 80`) while hot gigs rescan every tick.
        let refresh_regions =
            fast_test || hot.is_empty() || cached_regions.is_empty() || tick % 80 == 0;
        if refresh_regions {
            cached_regions = collect_linux_rw_regions();
        }

        pass += 1;
        let scan_t0 = Instant::now();
        let (found, patched) = if fast_test {
            let mut f = 0;
            let mut p = 0;
            for r in &cached_regions {
                let (rf, rp) = scan_range(
                    &mem,
                    r,
                    r.base,
                    r.size,
                    1,
                    false,
                    &state.stop,
                    table,
                    &mut tracked,
                    &mut hot,
                    &mut scan_buf,
                    &log,
                );
                f += rf;
                p += rp;
            }
            (f, p)
        } else if hot.is_empty() {
            let stride_q = if pass % 6 == 0 { 32 } else { 256 };
            let mut f = 0;
            let mut p = 0;
            for r in &cached_regions {
                if state.stop.load(Ordering::Relaxed) {
                    break;
                }
                let (rf, rp) = scan_range(
                    &mem,
                    r,
                    r.base,
                    r.size,
                    stride_q,
                    r.tier == 1,
                    &state.stop,
                    table,
                    &mut tracked,
                    &mut hot,
                    &mut scan_buf,
                    &log,
                );
                f += rf;
                p += rp;
            }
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
                &state.stop,
                table,
                &mut tracked,
                &mut hot,
                &mut scan_buf,
                &log,
            );
            if refresh_regions {
                let do_cold = tick % 160 == 0;
                let (nf, np) = scan_new_and_cold(
                    &mem,
                    &cached_regions,
                    &mut seen_regions,
                    &state.stop,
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

        let elapsed_ms = scan_t0.elapsed().as_millis() as u64;
        if found > 0 || pass == 1 || (pass == 5 && tracked.is_empty()) {
            let mut t0_cnt = 0usize;
            let mut t0_bytes = 0usize;
            let mut t1_cnt = 0usize;
            let mut t1_bytes = 0usize;
            let mut total_bytes = 0usize;
            for r in &cached_regions {
                total_bytes += r.size;
                if r.tier == 0 {
                    t0_cnt += 1;
                    t0_bytes += r.size;
                } else if r.tier == 1 {
                    t1_cnt += 1;
                    t1_bytes += r.size;
                }
            }
            log.log(&format!(
                "[SCAN #{}] new/updated PRD0s={}, patched={}, tracked={}, hot_gigs={}, regions={} (t0={}/{}MB, drm={}/{}MB, total={}MB), hook={}, ms={}",
                pass,
                found,
                patched,
                tracked.len(),
                hot.gigs.len(),
                cached_regions.len(),
                t0_cnt,
                t0_bytes >> 20,
                t1_cnt,
                t1_bytes >> 20,
                total_bytes >> 20,
                hook_active,
                elapsed_ms
            ));
        }

        if fast_test {
            if pass >= 2 {
                break;
            }
            thread::sleep(Duration::from_millis(50));
            continue;
        }

        tick = tick.wrapping_add(1);
        let sleep_ms = if hot.is_empty() {
            if hook_active { 500 } else { 200 }
        } else if hook_active {
            250
        } else if elapsed_ms >= 40 {
            (elapsed_ms * 2).min(250)
        } else {
            25
        };
        thread::sleep(Duration::from_millis(sleep_ms));
    }

    log.log("gta6_tr PengVIn worker stopped cleanly.");
}

#[no_mangle]
pub unsafe extern "C" fn pengvin_mod_entry(
    host: *const PengvinHostApi,
    callbacks: *mut PengvinModCallbacks,
) -> bool {
    catch_unwind(AssertUnwindSafe(|| {
        if host.is_null() || callbacks.is_null() {
            return false;
        }
        let h = &*host;
        let host_size = h.size as usize;
        if h.abi_version != PENGVIN_MOD_ABI_VERSION || host_size < ABI_V1_0_MIN_SIZE {
            return false;
        }
        if ((*callbacks).size as usize) < size_of::<PengvinModCallbacks>() {
            return false;
        }
        let (Some(read_fn), Some(write_fn)) = (h.memory.read, h.memory.write) else {
            return false;
        };

        let log = PengvinLog {
            ctx: h.ctx,
            log_fn: h.log,
            toast_fn: h.toast,
        };

        let (guard_ctx, run_guarded_fn) = if host_size >= ABI_V1_1_MEM_EXT_END {
            (h.memory_ext.ctx, h.memory_ext.run_guarded)
        } else {
            (0, None)
        };

        let mem = PengvinMem {
            read_fn,
            write_fn,
            guard_ctx,
            run_guarded_fn,
        };

        let mut dirs: Vec<PathBuf> = Vec::new();
        if host_size >= ABI_V1_1_MOD_DIR_END {
            let mod_dir = h.mod_dir.to_string_lossy();
            if !mod_dir.is_empty() {
                dirs.push(PathBuf::from(mod_dir));
            }
        }
        if let Some(so_dir) = get_so_dir() {
            if !dirs.contains(&so_dir) {
                dirs.push(so_dir);
            }
        }
        let data_dir = h.data_dir.to_string_lossy();
        if !data_dir.is_empty() {
            let dp = PathBuf::from(data_dir);
            if !dirs.contains(&dp) {
                dirs.push(dp);
            }
        }

        // Locate & hook `CText::Get` during pre-boot init (`stage_entry` chains cleanly with
        // PengVIn's own hooks; falls back to `install_detour`, and ultimately to our PRD0 scanner).
        let mut hook_desc: Option<String> = None;
        let mut detour_target = 0usize;
        if std::env::var("GTA6_TR_NO_HOOK").is_err() && h.title_base >= 0x1_0000 {
            let mut ctext_addr = 0usize;
            let mut hdr = [0u8; 40];
            let fast_cand = h.title_base.saturating_add(CTEXT_GET_DEFAULT_RVA);
            if read_fn(fast_cand, hdr.as_mut_ptr(), hdr.len()) && matches_ctext_get_body(&hdr) {
                ctext_addr = fast_cand;
            } else if let Some(find_pat) = h.memory.find_pattern {
                if h.title_image_size > 0x1000 {
                    let hit = find_pat(
                        h.title_base,
                        h.title_image_size as usize,
                        PengvinUtf8::from_str(CTEXT_GET_BODY_PATTERN),
                    );
                    if hit >= h.title_base + 7 {
                        let cand = hit - 7;
                        if read_fn(cand, hdr.as_mut_ptr(), hdr.len()) && matches_ctext_get_body(&hdr)
                        {
                            ctext_addr = cand;
                        }
                    }
                }
            }

            if ctext_addr != 0 {
                let mut hooked = false;
                if let Some(stage_entry) = h.hooks.stage_entry {
                    if stage_entry(
                        h.hooks.ctx,
                        ctext_addr,
                        std::ptr::null(),
                        0,
                        None,
                        Some(ctext_after_cb),
                        0,
                        std::ptr::null(),
                    ) || stage_entry(
                        h.hooks.ctx,
                        ctext_addr,
                        hdr.as_ptr(),
                        7,
                        None,
                        Some(ctext_after_cb),
                        0,
                        std::ptr::null(),
                    ) {
                        hooked = true;
                        hook_desc = Some(format!("stage_entry@0x{:x}", ctext_addr));
                    }
                }
                if !hooked {
                    if let Some(install_detour) = h.hooks.install_detour {
                        let mut out_tramp = 0usize;
                        if install_detour(
                            h.hooks.ctx,
                            ctext_addr,
                            std::ptr::null(),
                            0,
                            ctext_win64_detour as *const () as usize,
                            &mut out_tramp,
                        ) && out_tramp != 0
                        {
                            CTEXT_ORIG.store(out_tramp, Ordering::Release);
                            detour_target = ctext_addr;
                            hook_desc = Some(format!("detour@0x{:x}", ctext_addr));
                        }
                    }
                }
            }
        }

        let state = Arc::new(SharedState {
            stop: AtomicBool::new(false),
            enabled: AtomicBool::new(true),
            detour_ctx: h.hooks.ctx,
            detour_target,
            remove_detour: h.hooks.remove_detour,
            worker: Mutex::new(None),
        });

        // Register a live toggle inside Pause -> Settings -> PengVIn -> Mods
        if let Some(reg_bool) = h.config.register_bool {
            let state_ptr = Arc::as_ptr(&state) as usize;
            let cfg_id = reg_bool(
                h.config.ctx,
                PengvinUtf8::from_str("enabled"),
                PengvinUtf8::from_str("Türkçe Yama Aktif"),
                PengvinUtf8::from_str("Oyun içi metin ve altyazıları anlık olarak Türkçeleştirir."),
                true,
                Some(on_enabled_change),
                state_ptr,
            );
            if cfg_id != 0 {
                if let Some(get_bool) = h.config.get_bool {
                    let initial = get_bool(h.config.ctx, cfg_id);
                    state.enabled.store(initial, Ordering::Relaxed);
                    CTEXT_ENABLED.store(initial, Ordering::Relaxed);
                }
            }
        }

        let worker_state = Arc::clone(&state);
        if let Ok(handle) = thread::Builder::new()
            .name("gta6-tr-pengvin".to_string())
            .spawn(move || {
                let _ = catch_unwind(AssertUnwindSafe(|| {
                    worker_loop(worker_state, log, mem, dirs, hook_desc);
                }));
            })
        {
            if let Ok(mut guard) = state.worker.lock() {
                *guard = Some(handle);
            }
        }

        (*callbacks).user = Arc::into_raw(state) as usize;
        (*callbacks).tick = None;
        (*callbacks).overlay = None;
        (*callbacks).on_key = None;
        (*callbacks).on_mouse = None;
        (*callbacks).on_gamepad = None;
        (*callbacks).shutdown = Some(on_shutdown);
        true
    }))
    .unwrap_or(false)
}
