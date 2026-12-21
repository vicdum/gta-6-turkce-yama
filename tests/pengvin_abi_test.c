#define _GNU_SOURCE
#include <assert.h>
#include <dlfcn.h>
#include <setjmp.h>
#include <signal.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/mman.h>
#include <unistd.h>

/* Minimal self-contained PengVIn ABI v1.1 host harness matching crates/pengvin-mod/include/pengvin_mod.h */
#define PENGVIN_MOD_ABI_VERSION 1u
#define PENGVIN_MOD_ENTRY_SYMBOL "pengvin_mod_entry"

typedef struct { const uint8_t *data; size_t len; } pengvin_utf8_t;
#define UTF8_LIT(s) ((pengvin_utf8_t){ (const uint8_t *)(s), sizeof(s) - 1u })

typedef uint32_t pengvin_config_id_t;
typedef void (*pengvin_config_bool_fn)(uintptr_t user, pengvin_config_id_t id, bool value);
typedef void (*pengvin_guarded_fn)(uintptr_t arg);

typedef struct {
    uintptr_t ctx;
    pengvin_config_id_t (*register_bool)(
        uintptr_t, pengvin_utf8_t, pengvin_utf8_t, pengvin_utf8_t,
        bool, pengvin_config_bool_fn, uintptr_t);
    uintptr_t _reg_other[4];
    bool (*get_bool)(uintptr_t ctx, pengvin_config_id_t id);
    uintptr_t _rest[7];
} pengvin_config_api_t;

typedef struct {
    bool (*read)(uintptr_t addr, uint8_t *out, size_t len);
    bool (*write)(uintptr_t addr, const uint8_t *data, size_t len);
    bool (*is_readable)(uintptr_t addr, size_t len);
    uintptr_t (*find_pattern)(uintptr_t start, size_t len, pengvin_utf8_t pattern);
    uintptr_t call_win64;
    uintptr_t title_tls_block;
    uintptr_t win32_tid;
} pengvin_memory_api_t;

typedef struct {
    uintptr_t ctx;
    bool (*run_guarded)(uintptr_t ctx, pengvin_guarded_fn fn, uintptr_t arg, uint32_t *out_sig, uintptr_t *out_addr);
    uintptr_t _rest[5];
} pengvin_memory_ext_api_t;

typedef struct {
    uint32_t abi_version;
    uint32_t size;
    uintptr_t title_base;
    uint32_t title_image_size;
    uint32_t title_timestamp;
    pengvin_utf8_t mod_id;
    pengvin_utf8_t data_dir;
    uintptr_t ctx;
    void (*log)(uintptr_t ctx, uint8_t level, pengvin_utf8_t msg);
    void (*toast)(uintptr_t ctx, pengvin_utf8_t msg, uint32_t duration_ms);
    uintptr_t actions[2];
    pengvin_config_api_t config;
    uintptr_t natives[5];
    pengvin_memory_api_t memory;
    uintptr_t hooks[8];
    uintptr_t input[9];
    uintptr_t audio[22];
    uintptr_t events[4];
    uintptr_t world[7];
    pengvin_utf8_t mod_dir;
    uintptr_t actions_ext[4];
    pengvin_memory_ext_api_t memory_ext;
} pengvin_host_api_t;

typedef struct {
    uint32_t size;
    uintptr_t user;
    void (*tick)(uintptr_t, uint32_t, double, bool);
    void (*overlay)(uintptr_t, const void *);
    bool (*on_key)(uintptr_t, uint8_t, bool, uint16_t, uint8_t);
    bool (*on_mouse)(uintptr_t, uint8_t, int32_t, int32_t, int32_t);
    uint32_t (*on_gamepad)(uintptr_t, uint32_t, bool, void *);
    void (*shutdown)(uintptr_t);
} pengvin_mod_callbacks_t;

typedef bool (*pengvin_mod_entry_fn)(const pengvin_host_api_t *, pengvin_mod_callbacks_t *);

_Static_assert(offsetof(pengvin_config_api_t, get_bool) == 48, "config.get_bool offset != 48");
_Static_assert(offsetof(pengvin_host_api_t, mod_dir) == 704, "mod_dir offset != 704");
_Static_assert(offsetof(pengvin_host_api_t, memory_ext) == 752, "memory_ext offset != 752");
_Static_assert(sizeof(pengvin_host_api_t) == 808, "host prefix size != 808");
_Static_assert(sizeof(pengvin_mod_callbacks_t) == 64, "callbacks size != 64");

static __thread sigjmp_buf g_jmp;
static __thread volatile sig_atomic_t g_in_guard = 0;
static __thread volatile uintptr_t g_fault_addr = 0;
static __thread volatile uint32_t g_fault_sig = 0;

static void sig_handler(int sig, siginfo_t *info, void *uctx) {
    (void)uctx;
    if (g_in_guard) {
        g_fault_sig = (uint32_t)sig;
        g_fault_addr = (uintptr_t)info->si_addr;
        siglongjmp(g_jmp, 1);
    }
    _exit(128 + sig);
}

static int g_logs = 0, g_toasts = 0, g_cfgs = 0;

static void host_log(uintptr_t ctx, uint8_t lvl, pengvin_utf8_t msg) {
    (void)ctx;
    g_logs++;
    printf("[LOG %u] %.*s\n", (unsigned)lvl, (int)msg.len, (const char *)msg.data);
}

static void host_toast(uintptr_t ctx, pengvin_utf8_t msg, uint32_t ms) {
    (void)ctx;
    g_toasts++;
    printf("[TOAST %ums] %.*s\n", ms, (int)msg.len, (const char *)msg.data);
}

static pengvin_config_id_t host_reg_bool(
    uintptr_t ctx, pengvin_utf8_t key, pengvin_utf8_t label, pengvin_utf8_t desc,
    bool def, pengvin_config_bool_fn cb, uintptr_t user
) {
    (void)ctx; (void)desc; (void)cb; (void)user;
    g_cfgs++;
    printf("[CFG] %.*s = %d (%.*s)\n",
           (int)key.len, (const char *)key.data, (int)def,
           (int)label.len, (const char *)label.data);
    return 1;
}

static bool host_get_bool(uintptr_t ctx, pengvin_config_id_t id) {
    (void)ctx;
    return id == 1;
}

static uintptr_t g_ro_memfd_base = 0;
static size_t g_ro_memfd_len = 0;

static bool host_read(uintptr_t addr, uint8_t *out, size_t len) {
    if (sigsetjmp(g_jmp, 1) == 0) {
        g_in_guard = 1;
        memcpy(out, (const void *)addr, len);
        g_in_guard = 0;
        return true;
    }
    g_in_guard = 0;
    return false;
}

static bool host_write(uintptr_t addr, const uint8_t *data, size_t len) {
    /* Simulate PengVIn Order::Dirty transparently unlocking a write-watched r--s page */
    if (g_ro_memfd_base != 0 && addr >= g_ro_memfd_base && addr + len <= g_ro_memfd_base + g_ro_memfd_len) {
        uintptr_t pg = addr & ~(uintptr_t)0xFFF;
        size_t span = ((addr + len - pg) + 0xFFF) & ~(size_t)0xFFF;
        mprotect((void *)pg, span, PROT_READ | PROT_WRITE);
    }
    if (sigsetjmp(g_jmp, 1) == 0) {
        g_in_guard = 1;
        memcpy((void *)addr, data, len);
        g_in_guard = 0;
        return true;
    }
    g_in_guard = 0;
    return false;
}

static void build_prd0(uint8_t *arena, const char *origs[4], uintptr_t *out_ent_base, uintptr_t out_str_ptrs[4]) {
    uintptr_t base = (uintptr_t)arena;
    uintptr_t sec_base = base + 0x0100;
    uintptr_t ent_base = base + 0x0200;
    uintptr_t str_base = base + 0x0400;
    size_t str_off = 0;
    for (int i = 0; i < 4; i++) {
        size_t l = strlen(origs[i]) + 1;
        out_str_ptrs[i] = str_base + str_off;
        memcpy((void *)out_str_ptrs[i], origs[i], l);
        str_off += l;
    }
    for (int i = 0; i < 4; i++) {
        uint64_t id = 0x1000 + (uint64_t)i;
        uint64_t p = (uint64_t)out_str_ptrs[i];
        memcpy((void *)(ent_base + i * 16), &id, 8);
        memcpy((void *)(ent_base + i * 16 + 8), &p, 8);
    }
    struct { uint32_t sid; uint32_t sz; uint64_t ptr; } secs[4] = {
        { 0xA8478889u, 4 * 16, ent_base },
        { 0x99331089u, 16, base + 0x0800 },
        { 0x00000101u, 64, base + 0x0900 },
        { 0x00000010u, (uint32_t)str_off, str_base },
    };
    memcpy((void *)sec_base, secs, sizeof(secs));
    uint64_t magic = 0x0000007A50524430ULL;
    uint32_t sec_cnt = 4;
    memcpy((void *)(base + 0x10), &magic, 8);
    memcpy((void *)(base + 0x38), &sec_base, 8);
    memcpy((void *)(base + 0x48), &sec_cnt, 4);
    memcpy((void *)(base + 0x4C), &sec_cnt, 4);
    *out_ent_base = ent_base;
}

static bool host_run_guarded(
    uintptr_t ctx, pengvin_guarded_fn fn, uintptr_t arg, uint32_t *sig, uintptr_t *addr
) {
    (void)ctx;
    if (sigsetjmp(g_jmp, 1) == 0) {
        g_in_guard = 1;
        fn(arg);
        g_in_guard = 0;
        return true;
    }
    g_in_guard = 0;
    if (sig) *sig = g_fault_sig;
    if (addr) *addr = g_fault_addr;
    return false;
}

int main(int argc, char **argv) {
    if (argc < 2) {
        fprintf(stderr, "Usage: %s /path/to/libgta6_tr.so\n", argv[0]);
        return 2;
    }
    setenv("GTA6_TR_FAST_SCAN", "1", 1);

    /* Create a temporary test dictionary (custom_tr.json) in /tmp/gta6_tr_ci_test */
    assert(system("mkdir -p /tmp/gta6_tr_ci_test") == 0);
    FILE *f = fopen("/tmp/gta6_tr_ci_test/custom_tr.json", "wb");
    assert(f != NULL);
    fputs("{\"Settings\":\"Ayarlar\",\"Flourish\":\"\xC5\x9Eov Yap\",\"Study\":\"\xC4\xB0ncele\",\"Checking Account\":\"Vadesiz Hesap\"}\n", f);
    fclose(f);

    struct sigaction sa;
    memset(&sa, 0, sizeof(sa));
    sa.sa_sigaction = sig_handler;
    sa.sa_flags = SA_SIGINFO;
    sigaction(SIGSEGV, &sa, NULL);
    sigaction(SIGBUS, &sa, NULL);

    /* 1. PengVIn-accurate MAP_SHARED memfd ("title memory") -> shows as rw-s /memfd:title memory */
    int fd1 = memfd_create("title memory", MFD_CLOEXEC);
    assert(fd1 >= 0);
    assert(ftruncate(fd1, 0x20000) == 0);
    uint8_t *arena_rw = mmap(NULL, 0x20000, PROT_READ | PROT_WRITE, MAP_SHARED, fd1, 0);
    assert(arena_rw != MAP_FAILED);
    assert(mprotect(arena_rw + 0x10000, 0x10000, PROT_NONE) == 0);

    /* 2. PengVIn-accurate write-watched memfd -> shows as r--s /memfd:title memory */
    int fd2 = memfd_create("title memory", MFD_CLOEXEC);
    assert(fd2 >= 0);
    assert(ftruncate(fd2, 0x10000) == 0);
    uint8_t *arena_ro = mmap(NULL, 0x10000, PROT_READ | PROT_WRITE, MAP_SHARED, fd2, 0);
    assert(arena_ro != MAP_FAILED);

    /* 3. Adjacent coalesced MAP_SHARED VMAs (simulating contiguous stream_pager DRM slabs) */
    int fd3a = memfd_create("title memory", MFD_CLOEXEC);
    int fd3b = memfd_create("title memory", MFD_CLOEXEC);
    assert(fd3a >= 0 && fd3b >= 0);
    assert(ftruncate(fd3a, 0x10000) == 0 && ftruncate(fd3b, 0x10000) == 0);
    uint8_t *coalesce_res = mmap(NULL, 0x20000, PROT_NONE, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0);
    assert(coalesce_res != MAP_FAILED);
    assert(mmap(coalesce_res, 0x10000, PROT_READ | PROT_WRITE, MAP_SHARED | MAP_FIXED, fd3a, 0) == coalesce_res);
    assert(mmap(coalesce_res + 0x10000, 0x10000, PROT_READ | PROT_WRITE, MAP_SHARED | MAP_FIXED, fd3b, 0) == coalesce_res + 0x10000);
    uint8_t *arena_coal = coalesce_res + 0x10100; /* 256B-aligned inside 2nd coalesced VMA */

    const char *origs[4] = { "Settings", "Flourish", "Study", "Checking Account" };
    const char *expect[4] = { "Ayarlar", "\xC5\x9Eov Yap", "\xC4\xB0ncele", "Vadesiz Hesap" };

    uintptr_t ent_base_rw = 0, str_ptrs_rw[4];
    uintptr_t ent_base_ro = 0, str_ptrs_ro[4];
    uintptr_t ent_base_coal = 0, str_ptrs_coal[4];
    build_prd0(arena_rw, origs, &ent_base_rw, str_ptrs_rw);
    build_prd0(arena_ro, origs, &ent_base_ro, str_ptrs_ro);
    build_prd0(arena_coal, origs, &ent_base_coal, str_ptrs_coal);

    /* Flip arena_ro to PROT_READ (r--s) to simulate PengVIn mem::dirty write-watch */
    assert(mprotect(arena_ro, 0x10000, PROT_READ) == 0);
    g_ro_memfd_base = (uintptr_t)arena_ro;
    g_ro_memfd_len = 0x10000;

    void *so = dlopen(argv[1], RTLD_NOW | RTLD_LOCAL);
    if (!so) {
        fprintf(stderr, "dlopen failed: %s\n", dlerror());
        return 1;
    }
    pengvin_mod_entry_fn entry = (pengvin_mod_entry_fn)dlsym(so, PENGVIN_MOD_ENTRY_SYMBOL);
    assert(entry != NULL);

    pengvin_host_api_t host;
    memset(&host, 0, sizeof(host));
    host.abi_version = PENGVIN_MOD_ABI_VERSION;
    host.size = (uint32_t)sizeof(pengvin_host_api_t);
    host.mod_id = UTF8_LIT("gta6-turkce-yama");
    host.data_dir = UTF8_LIT("/tmp/gta6_tr_ci_test");
    host.mod_dir = UTF8_LIT("/tmp/gta6_tr_ci_test");
    host.log = host_log;
    host.toast = host_toast;
    host.config.register_bool = host_reg_bool;
    host.config.get_bool = host_get_bool;
    host.memory.read = host_read;
    host.memory.write = host_write;
    host.memory_ext.run_guarded = host_run_guarded;

    pengvin_mod_callbacks_t cbs;
    memset(&cbs, 0, sizeof(cbs));
    cbs.size = (uint32_t)sizeof(cbs);

    assert(entry(&host, &cbs));
    assert(cbs.shutdown != NULL);

    for (int t = 0; t < 60; t++) {
        uint64_t p0 = 0, p1 = 0, p2 = 0;
        memcpy(&p0, (void *)(ent_base_rw + 8), 8);
        memcpy(&p1, (void *)(ent_base_ro + 8), 8);
        memcpy(&p2, (void *)(ent_base_coal + 8), 8);
        if (strcmp((const char *)(uintptr_t)p0, "Settings") != 0 &&
            strcmp((const char *)(uintptr_t)p1, "Settings") != 0 &&
            strcmp((const char *)(uintptr_t)p2, "Settings") != 0) break;
        usleep(50000);
    }

    printf("Checking MAP_SHARED rw-s memfd PRD0:\n");
    for (int i = 0; i < 4; i++) {
        uint64_t p = 0;
        memcpy(&p, (void *)(ent_base_rw + i * 16 + 8), 8);
        const char *got = (const char *)(uintptr_t)p;
        printf("  [rw-s] '%s' -> '%s' (in_place=%d)\n", origs[i], got, (uintptr_t)p == str_ptrs_rw[i]);
        assert(strcmp(got, expect[i]) == 0);
    }
    printf("Checking MAP_SHARED r--s (dirty write-watched) memfd PRD0:\n");
    for (int i = 0; i < 4; i++) {
        uint64_t p = 0;
        memcpy(&p, (void *)(ent_base_ro + i * 16 + 8), 8);
        const char *got = (const char *)(uintptr_t)p;
        printf("  [r--s] '%s' -> '%s' (in_place=%d)\n", origs[i], got, (uintptr_t)p == str_ptrs_ro[i]);
        assert(strcmp(got, expect[i]) == 0);
    }
    printf("Checking coalesced adjacent VMAs (256B-aligned) PRD0:\n");
    for (int i = 0; i < 4; i++) {
        uint64_t p = 0;
        memcpy(&p, (void *)(ent_base_coal + i * 16 + 8), 8);
        const char *got = (const char *)(uintptr_t)p;
        printf("  [coal] '%s' -> '%s' (in_place=%d)\n", origs[i], got, (uintptr_t)p == str_ptrs_coal[i]);
        assert(strcmp(got, expect[i]) == 0);
    }

    cbs.shutdown(cbs.user);
    assert(g_logs >= 3 && g_toasts == 1 && g_cfgs == 1);
    printf("PENGVIN ABI v1 TEST PASSED!\n");
    return 0;
}
