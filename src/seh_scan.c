#include <stddef.h>
#include <stdint.h>

/*
 * MSVC x64 Structured Exception Handling (SEH) aligned u64 scanner.
 *
 * Scans [base, base + len) stepping by `stride` bytes directly in-process
 * without copying gigabytes through ReadProcessMemory. Each 64 KiB slice is
 * wrapped in a zero-cost table-based __try/__except block that ONLY catches
 * EXCEPTION_ACCESS_VIOLATION (0xC0000005), so concurrently uncommitted or
 * guard pages never crash the host process and never interfere with VODKA/RAGE
 * exception handlers.
 */
unsigned long __cdecl _exception_code(void);

size_t gta6_tr_seh_scan_u64(
    const uint8_t *base,
    size_t len,
    size_t stride,
    uint64_t magic,
    uintptr_t *out_addrs,
    size_t max_out
) {
    if (!base || len < 8 || stride < 8 || !out_addrs || max_out == 0) {
        return 0;
    }
    size_t found = 0;
    const size_t chunk = 65536;
    for (size_t c = 0; c < len && found < max_out; c += chunk) {
        size_t c_end = c + chunk;
        if (c_end > len) {
            c_end = len;
        }
        __try {
            for (size_t off = c; off + 8 <= c_end; off += stride) {
                if (*(const volatile uint64_t *)(base + off) == magic) {
                    if (found < max_out) {
                        out_addrs[found++] = (uintptr_t)(base + off);
                    }
                }
            }
        } __except (_exception_code() == 0xC0000005UL ? 1 : 0) {
            /* Concurrently freed or guard page; safely advance to next 64 KiB slice. */
        }
    }
    return found;
}
