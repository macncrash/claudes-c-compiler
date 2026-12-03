/* Three AArch64 peephole soundness cases that previously emitted invalid
 * assembly:
 * 1. fold_zero_extension_into_user turned `mov wA, wB; lsr xC, xA, #32`
 *    (reached when load_phi exposes a constant shift >= 32 after range_fold)
 *    into `lsr wC, wB, #32` (immediate out of range [0, 31]).
 * 2. fold_step_into_access folded `str x0, [x0]; add x0, x0, #8` into
 *    `str x0, [x0], #8` (unpredictable writeback with source == base).
 * 3. fold_extend_into_narrow_store folded `and x9, x0, #0xff; strb w9, [x0], #1`
 *    into `strb w0, [x0], #1` (unpredictable writeback with source == base). */
#include <stdint.h>
#include <stdio.h>

static volatile int sink;

__attribute__((noinline)) static void ping(void)
{
    sink++;
}

__attribute__((noinline)) uint64_t zero_ext_shift32(uint64_t x, int c, uint64_t *p)
{
    if (c) {
        *p = 32;
    } else {
        ping();
        *p = 32;
    }
    uint64_t r = ((uint64_t)(uint32_t)x) >> *p;
    *p = x;
    return r;
}

__attribute__((noinline)) uint64_t zero_ext_shift35(uint64_t x, int c, uint64_t *p)
{
    if (c) {
        *p = 35;
    } else {
        ping();
        *p = 35;
    }
    uint64_t r = ((uint64_t)(uint32_t)x) >> *p;
    *p = x;
    return r;
}

__attribute__((noinline)) void *store_self_step(void **p)
{
    *p = (void *)p;
    return p + 1;
}

__attribute__((noinline)) void store_low_byte_loop(char *p, int n)
{
    for (int i = 0; i < n; i++) {
        unsigned char b = (unsigned char)((uintptr_t)p & 0xffu);
        *p = (char)b;
        p++;
    }
}

__attribute__((noinline)) void store_low_half_loop(uint16_t *p, int n)
{
    for (int i = 0; i < n; i++) {
        uint16_t h = (uint16_t)((uintptr_t)p & 0xffffu);
        *p = h;
        p++;
    }
}

int main(void)
{
    uint64_t k = 0;
    uint64_t r1 = zero_ext_shift32(0x123456789abcdef0ULL, 1, &k);
    uint64_t r2 = zero_ext_shift32(0x123456789abcdef0ULL, 0, &k);
    uint64_t r3 = zero_ext_shift35(0xffffffffffffffffULL, 1, &k);
    uint64_t r4 = zero_ext_shift35(0xffffffffffffffffULL, 0, &k);
    printf("shift %llu %llu %llu %llu %llx\n",
           (unsigned long long)r1, (unsigned long long)r2,
           (unsigned long long)r3, (unsigned long long)r4,
           (unsigned long long)k);

    void *arr[2] = { 0, 0 };
    void *next = store_self_step(arr);
    printf("self %d %d\n", arr[0] == (void *)arr, next == (void *)(arr + 1));

    char buf[4] = { 0 };
    store_low_byte_loop(buf, 4);
    int ok_b = 1;
    for (int i = 0; i < 4; i++) {
        if ((unsigned char)buf[i] != (unsigned char)((uintptr_t)(buf + i) & 0xffu))
            ok_b = 0;
    }

    uint16_t hbuf[4] = { 0 };
    store_low_half_loop(hbuf, 4);
    int ok_h = 1;
    for (int i = 0; i < 4; i++) {
        if (hbuf[i] != (uint16_t)((uintptr_t)(hbuf + i) & 0xffffu))
            ok_h = 0;
    }
    printf("narrow %d %d\n", ok_b, ok_h);
    return 0;
}
