#include <stddef.h>
#include <stdint.h>
#include <string.h>

/*
 * MSVC x64 Structured Exception Handling (SEH) aligned u64 scanner & copy (v3.7.0).
 *
 * Scans [base, base + len) stepping by `stride` bytes directly in-process.
 * Caller pre-validates committed PAGE_READWRITE pages via VirtualQuery right
 * before each slice; if the title concurrently decommits a page in the rare
 * microsecond window mid-slice, __except catches EXCEPTION_ACCESS_VIOLATION
 * and immediately aborts the slice (setting *fault_off) so we never march
 * across reserved holes or spam host first-chance exception loggers.
 */
unsigned long __cdecl _exception_code(void);

size_t gta6_tr_seh_scan_u64(
    const uint8_t *base,
    size_t len,
    size_t stride,
    uint64_t magic,
    uintptr_t *out_addrs,
    size_t max_out,
    size_t *fault_off
) {
    if (fault_off) {
        *fault_off = (size_t)-1;
    }
    if (!base || len < 8 || stride < 8 || !out_addrs || max_out == 0) {
        return 0;
    }
    size_t found = 0;
    size_t off = 0;
    __try {
        for (; off + 8 <= len; off += stride) {
            if (*(const volatile uint64_t *)(base + off) == magic) {
                if (found < max_out) {
                    out_addrs[found++] = (uintptr_t)(base + off);
                }
            }
        }
    } __except (_exception_code() == 0xC0000005UL ? 1 : 0) {
        if (fault_off) {
            *fault_off = off;
        }
    }
    return found;
}

int gta6_tr_seh_copy(uint8_t *dst, const uint8_t *src, size_t len) {
    if (!dst || !src || len == 0) {
        return 0;
    }
    __try {
        memcpy(dst, src, len);
        return 1;
    } __except (_exception_code() == 0xC0000005UL ? 1 : 0) {
        return 0;
    }
}

int gta6_tr_seh_read(const uint8_t *src, uint8_t *dst, size_t len) {
    if (!src || !dst || len == 0) {
        return 0;
    }
    __try {
        memcpy(dst, src, len);
        return 1;
    } __except (_exception_code() == 0xC0000005UL ? 1 : 0) {
        return 0;
    }
}
