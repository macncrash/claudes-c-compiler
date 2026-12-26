/* Regression test covering:
 * 1. AArch64 outer_vectorize generalization: stepped-pointer outer header PHIs
 *    (bias[i]), Add I64 pointer arithmetic (mat + i * 13), and power-of-two
 *    inner counter steps (single-element ld1.s gather + fsqrt.4s / fdiv.4s).
 * 2. Parse-time _Static_assert(_Alignof(struct ...)) under #pragma pack(1)
 *    (deferred to sema rather than miscomputed by parser).
 * 3. Full-precision 113-bit __int128 <-> long double round-trip when
 *    long double is binary128 (Linux AArch64 / etc.).
 */
#include <float.h>
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#pragma pack(push, 1)
struct pack1_plain {
    char c;
    int x;
    short s;
    long long q;
};
struct pack1_bf {
    unsigned x : 5;
    unsigned y : 5;
    unsigned z : 5;
};
#pragma pack(pop)

_Static_assert(sizeof(struct pack1_plain) == 15, "pack1_plain size");
_Static_assert(_Alignof(struct pack1_plain) == 1, "pack1_plain align");
_Static_assert(_Alignof(struct pack1_bf) == 1, "pack1_bf align");

__attribute__((noinline))
void matvec_norm_stepped(const float *mat, const float *vec, const float *bias,
                         float *out, int i0) {
    for (int i = i0; i < 19; i++) {
        const float *row = mat + i * 13;
        float dot = bias[i];
        float nrm = 1.0f;
        for (int w = 0; w < 13; w++) {
            float a = row[w];
            dot += a * vec[w];
            nrm += a * a;
        }
        out[i] = dot / sqrtf(nrm);
    }
}

static uint32_t fbits(float x) {
    uint32_t u;
    memcpy(&u, &x, 4);
    return u;
}

static uint64_t hash_f32(const float *p, int n) {
    uint64_t h = 1469598103934665603ULL;
    for (int i = 0; i < n; i++) {
        h ^= (uint64_t)fbits(p[i]);
        h *= 1099511628211ULL;
    }
    return h;
}

int main(void) {
    /* 1. Outer-loop stepped-pointer + Add I64 matvec_norm (exact dyadic inputs). */
    float mat[19 * 13], vec[13], bias[19], out[19];
    for (int i = 0; i < 19 * 13; i++) mat[i] = (float)((i % 7) - 3) * 0.25f;
    for (int w = 0; w < 13; w++) vec[w] = (float)((w % 5) - 2) * 0.5f;
    for (int i = 0; i < 19; i++) bias[i] = (float)(i - 9) * 0.125f;

    uint64_t h = 0;
    const int i0s[] = { 0, 1, 3, 15, 19 };
    for (int k = 0; k < 5; k++) {
        memset(out, 0, sizeof(out));
        matvec_norm_stepped(mat, vec, bias, out, i0s[k]);
        h ^= hash_f32(out, 19);
        h = (h << 7) | (h >> 57);
    }

    /* Aliasing trap: out overlaps mat (must fall back to scalar). */
    float arena[512];
    for (int i = 0; i < 512; i++) arena[i] = (float)((i % 9) - 4) * 0.25f;
    matvec_norm_stepped(arena + 64, vec, bias, arena + 70, 0);
    uint64_t ha = hash_f32(arena, 256);

    /* 2. Full-precision __int128 <-> long double round-trip on binary128 targets. */
    int f128_ok = 1;
#if LDBL_MANT_DIG >= 113
    volatile __int128 s_in = (((__int128)1) << 100) + 1;
    volatile long double s_ld = (long double)s_in;
    __int128 s_out = (__int128)s_ld;
    volatile unsigned __int128 u_in = (((unsigned __int128)1) << 100) + 3;
    volatile long double u_ld = (long double)u_in;
    unsigned __int128 u_out = (unsigned __int128)u_ld;
    f128_ok = (s_out == s_in && u_out == u_in) ? 1 : 0;
#endif

    printf("%016llx %016llx %zu %zu %zu %d\n",
           (unsigned long long)h,
           (unsigned long long)ha,
           sizeof(struct pack1_plain), _Alignof(struct pack1_plain),
           _Alignof(struct pack1_bf),
           f128_ok);
    return f128_ok ? 0 : 1;
}
