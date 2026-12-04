/* Regression test for:
 * 1. IEEE-754 single-rounded u64/i64 -> f32 constant folding (no f64
 *    intermediate double rounding, as in gcc-torture/ieee/rbug.c).
 * 2. Subscripting and operating directly on <= 8-byte vector values returned
 *    from functions (must spill packed register return to an alloca before
 *    indexing or vector arithmetic, as in gcc-torture/ieee/fp-cmp-cond-1.c).
 */
#include <stdio.h>

typedef int v1i __attribute__((vector_size(4)));
typedef float v1f __attribute__((vector_size(4)));
typedef int v2i __attribute__((vector_size(8)));

static float to_f32_u(unsigned long long k) { return (float)k; }
static float to_f32_s(long long k) { return (float)k; }

__attribute__((noinline))
static v1i sel_v1(v1i a, v1i b, v1f fa, v1f fb) {
    v1i c = fa < fb;
    v1i c1 = fa >= fb;
    return (c & a) | (c1 & b);
}

__attribute__((noinline))
static v2i add_v2(v2i a, v2i b) {
    return a + b;
}

int main(void) {
    /* Constant-folded u64 -> f32 that double-rounds if converted via f64 */
    unsigned long long ku = 0x8234508000000001ULL;
    float fu = to_f32_u(ku);
    unsigned long long back_u = (unsigned long long)fu;
    printf("u %llx\n", back_u);

    /* Signed i64 -> f32 tie-breaking check */
    long long ks = 0x411a284000000001LL;
    float fs = to_f32_s(ks);
    long long back_s = (long long)fs;
    printf("s %llx\n", back_s);

    /* 4-byte vector returned from function, subscripted and operated on */
    v1i m = { -1 };
    v1f nanv = { __builtin_nanf("") };
    v1f zero = { 0.0f };
    printf("v1 %d %d %d\n",
           sel_v1(m, m, nanv, zero)[0],
           sel_v1(m, m, zero, zero)[0],
           (-sel_v1(m, m, zero, zero))[0]);

    /* 8-byte vector returned from function, subscripted and added */
    v2i p = { 10, 20 }, q = { 3, -5 };
    printf("v2 %d %d %d\n",
           add_v2(p, q)[0],
           add_v2(p, q)[1],
           (add_v2(p, q) + p)[1]);
    return 0;
}
