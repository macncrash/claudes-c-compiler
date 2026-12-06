#include <stdio.h>
#include <stdint.h>
#include <math.h>

const double g_dnan = 0.0 / 0.0;
const float g_fnan = 0.0f / 0.0f;
const double g_dneg0 = -0.0;
const int g_k = 42;
const volatile int g_vol = 7;

double g_x = 1.0;
float g_fx = -2.5f;

#ifdef __OPTIMIZE__
extern void must_be_eliminated_ieee(void);
#else
static void must_be_eliminated_ieee(void) { puts("ERR"); }
#endif

static void check_float_tautologies(float x, float y) {
    if ((x == y) && (x != y)) must_be_eliminated_ieee();
    if ((x < y) && (x > y)) must_be_eliminated_ieee();
    if ((x < y) && (y < x)) must_be_eliminated_ieee();
    if ((x == y) || (x != y)) {} else must_be_eliminated_ieee();
    if (__builtin_isunordered(x, y) || (x >= y) || (x < y)) {} else must_be_eliminated_ieee();
    if (__builtin_isunordered(y, x) || (x <= y) || (y < x)) {} else must_be_eliminated_ieee();
    if (__builtin_isunordered(x, y) || !__builtin_isunordered(x, y)) {} else must_be_eliminated_ieee();
}

static void check_double_tautologies(double x, double y) {
    if ((x == y) && (x != y)) must_be_eliminated_ieee();
    if ((x < y) && (x > y)) must_be_eliminated_ieee();
    if ((x < y) && (y < x)) must_be_eliminated_ieee();
    if ((x == y) || (x != y)) {} else must_be_eliminated_ieee();
    if (__builtin_isunordered(x, y) || (x >= y) || (x < y)) {} else must_be_eliminated_ieee();
    if (__builtin_isunordered(y, x) || (x <= y) || (y < x)) {} else must_be_eliminated_ieee();
    if (__builtin_isunordered(x, y) || !__builtin_isunordered(x, y)) {} else must_be_eliminated_ieee();
}

__attribute__((noinline))
static uint64_t test_cinc_csinc_subs(uint32_t a, uint32_t b, uint64_t x, uint64_t y, int c) {
    uint64_t acc = 0;
    /* Pattern B: cset + add -> cinc */
    acc += (a < b);
    acc += (a == b);
    acc += (x > y);
    /* Pattern A: add #1 + csel -> csinc / cinc */
    uint64_t p1 = c ? (y + 1) : x;
    uint64_t p2 = c ? x : (y + 1);
    uint64_t p3 = (a != b) ? (x + 1) : x;
    /* 32-bit wraparound at 0xffffffff */
    uint32_t w1 = c ? (a + 1u) : b;
    uint32_t w2 = (a >= b) ? (a - b) : 0u;
    uint64_t d1 = (x >= y) ? (x - y) : 0ull;
    uint64_t d2 = (x >= 17ull) ? (x - 17ull) : 0ull;
    return acc * 31 + p1 * 17 + p2 * 13 + p3 * 7 + (uint64_t)w1 * 5 + (uint64_t)w2 * 3 + d1 + d2;
}

int main(void) {
    /* Constant NaN comparisons (must fold out must_be_eliminated_ieee under -O2) */
    if (g_dnan == g_dnan) must_be_eliminated_ieee();
    if (g_dnan == g_x) must_be_eliminated_ieee();
    if (g_x == g_dnan) must_be_eliminated_ieee();
    if (!(g_dnan != g_x)) must_be_eliminated_ieee();
    if (!(g_x != g_dnan)) must_be_eliminated_ieee();
    if (g_dnan < g_x || g_dnan <= g_x || g_dnan > g_x || g_dnan >= g_x) must_be_eliminated_ieee();
    if (g_x < g_dnan || g_x <= g_dnan || g_x > g_dnan || g_x >= g_dnan) must_be_eliminated_ieee();

    if (g_fnan == g_fnan) must_be_eliminated_ieee();
    if (g_fnan == g_fx || g_fnan < g_fx || g_fnan > g_fx) must_be_eliminated_ieee();
    if (!(g_fnan != g_fx)) must_be_eliminated_ieee();

    /* Preserve -0.0 sign bit when folding const double */
    double z = g_dneg0;
    int neg0_sign = signbit(z) != 0;
    int eq_pos0 = (z == 0.0);

    /* Non-tautology NaN cases must NOT fold falsely */
    float fvals[6] = { -1.0f, -0.0f, 0.0f, 1.0f, 1.0f / 0.0f, 0.0f / 0.0f };
    double dvals[6] = { -1.0, -0.0, 0.0, 1.0, 1.0 / 0.0, 0.0 / 0.0 };
    uint64_t fhash = 0;
    for (int i = 0; i < 6; i++) {
        for (int j = 0; j < 6; j++) {
            float fx = fvals[i], fy = fvals[j];
            check_float_tautologies(fx, fy);
            /* Deliberately NOT a tautology when NaN: !(fx < fy) && !(fx >= fy) is TRUE for NaN! */
            int u = !(fx < fy) && !(fx >= fy);
            int u2 = (fx != fy) && !(fx < fy) && !(fx > fy);
            fhash = fhash * 131 + (uint64_t)(u * 3 + u2 * 5 + (fx == fy));

            double dx = dvals[i], dy = dvals[j];
            check_double_tautologies(dx, dy);
            int du = !(dx < dy) && !(dx >= dy);
            int du2 = (dx != dy) && !(dx < dy) && !(dx > dy);
            fhash = fhash * 131 + (uint64_t)(du * 7 + du2 * 11 + (dx <= dy));
        }
    }

    uint64_t r = 0;
    uint32_t as[4] = { 0u, 1u, 0xffffffffu, 0x80000000u };
    uint64_t xs[4] = { 0ull, 16ull, 17ull, 0xffffffffffffffffull };
    for (int i = 0; i < 4; i++) {
        for (int j = 0; j < 4; j++) {
            r ^= test_cinc_csinc_subs(as[i], as[j], xs[i], xs[j], (i + j) & 1) + (uint64_t)(i * 17 + j);
            r = (r << 7) | (r >> 57);
        }
    }

    printf("%d %d %d %d %llu %llu\n", neg0_sign, eq_pos0, g_k, g_vol,
           (unsigned long long)fhash, (unsigned long long)r);
    return 0;
}
