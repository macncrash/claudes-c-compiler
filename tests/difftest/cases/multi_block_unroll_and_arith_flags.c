#include <stdio.h>
#include <stdint.h>

/* Multi-function TU exercising module-wide block label allocation in
 * multi-block loop unrolling, plus AArch64 ands/adds/subs and csinv. */

__attribute__((noinline))
static uint64_t walk_pair_a(const int *arr, int n, int target) {
    uint64_t acc = 0;
    for (int k = 0; k < 2; k++) {
        int key = target + k;
        int i = 0;
        while (i < n && arr[i] != key) {
            i++;
        }
        if (i < n) {
            acc = acc * 31 + (uint64_t)(i + 1) + (uint64_t)k * 7;
        } else {
            acc += (uint64_t)(k == 1 ? 13 : 3);
        }
    }
    return acc;
}

__attribute__((noinline))
static uint64_t walk_pair_b(const int *arr, int n, int target) {
    uint64_t acc = 1;
    for (int k = 0; k < 3; k++) {
        int key = target - k;
        int lo = 0, hi = n;
        while (lo < hi) {
            int mid = lo + ((hi - lo) >> 1);
            if (arr[mid] < key) lo = mid + 1;
            else hi = mid;
        }
        acc = acc * 17 + (uint64_t)lo + (uint64_t)(lo < n && arr[lo] == key);
    }
    return acc;
}

__attribute__((noinline))
static uint64_t test_arith_flags_and_csinv(uint32_t ua, uint32_t ub, uint64_t xa, uint64_t xb, int cond) {
    /* Live result of and/add/sub tested against 0 -> ands/adds/subs + csel/cset */
    uint32_t m32 = ua & ub;
    int32_t s32 = (int32_t)(ua - ub);
    int32_t a32 = (int32_t)(ua + ub);
    uint64_t r = 0;
    r += (m32 != 0) ? (uint64_t)m32 : 99ull;
    r += (s32 < 0) ? (uint64_t)(uint32_t)s32 : 17ull;
    r += (s32 >= 0) ? 23ull : (uint64_t)(uint32_t)s32;
    /* gt/le after signed wraparound (e.g. 0x80000000 - 1 = 0x7fffffff > 0, V=1!)
     * MUST NOT be mis-folded to subs+b.gt! */
    r += (s32 > 0) ? 101ull : 202ull;
    r += (a32 <= 0) ? 303ull : 404ull;

    /* mvn + csel -> csinv (both operand orders, 32-bit and 64-bit) */
    uint32_t inv32a = cond ? ~ua : ub;
    uint32_t inv32b = cond ? ub : ~ua;
    uint64_t inv64a = (xa < xb) ? ~xa : xb;
    uint64_t inv64b = (xa < xb) ? xb : ~xa;
    return r * 13 + (uint64_t)inv32a * 3 + (uint64_t)inv32b * 5 + inv64a * 7 + inv64b * 11;
}

int main(void) {
    int arr[10] = { 2, 4, 6, 8, 10, 12, 14, 16, 18, 20 };
    uint64_t h = 1469598103934665603ULL;
    for (int t = 0; t <= 22; t++) {
        h = (h ^ walk_pair_a(arr, 10, t)) * 1099511628211ULL;
        h = (h ^ walk_pair_b(arr, 10, t)) * 1099511628211ULL;
    }
    uint32_t vals32[6] = { 0u, 1u, 0x7fffffffu, 0x80000000u, 0x80000001u, 0xffffffffu };
    uint64_t vals64[4] = { 0ull, 1ull, 0x7fffffffffffffffull, 0x8000000000000000ull };
    for (int i = 0; i < 6; i++) {
        for (int j = 0; j < 6; j++) {
            uint64_t v = test_arith_flags_and_csinv(vals32[i], vals32[j], vals64[i & 3], vals64[j & 3], (i + j) & 1);
            h = (h ^ v) * 1099511628211ULL;
        }
    }
    printf("%llu\n", (unsigned long long)h);
    return 0;
}
