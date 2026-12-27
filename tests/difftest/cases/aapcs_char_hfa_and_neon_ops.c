/* Regression test covering:
 *  - Plain char signedness (unsigned on Linux AArch64, signed on Darwin/x86)
 *    including _Static_assert, char constants, enum values, bitfields, and casts
 *  - wchar_t signedness (unsigned int on Linux AArch64, int elsewhere)
 *  - AAPCS64 over-aligned 16B struct (natural_align vs aligned(16)) + HFA + va_arg
 *  - AArch64 NEON intrinsics exercising the 22 newly added assembler mnemonics
 *    plus addv (all verified bit-exact against clang and gcc)
 */
#include <limits.h>
#include <stdarg.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#ifdef __aarch64__
#include <arm_neon.h>
#endif

#ifdef __CHAR_UNSIGNED__
_Static_assert(CHAR_MIN == 0 && CHAR_MAX == 255, "unsigned char limits");
_Static_assert((char)-1 == 255, "cast to unsigned plain char");
_Static_assert((char)1 > -1, "plain char promotes to int");
_Static_assert('\xff' == 255, "char constant follows plain char");
_Static_assert((char)200.0 == 200, "float cast to unsigned plain char");
#else
_Static_assert(CHAR_MIN == -128 && CHAR_MAX == 127, "signed char limits");
_Static_assert((char)-1 == -1, "cast to signed plain char");
_Static_assert('\xff' == -1, "char constant follows plain char");
#endif
_Static_assert((unsigned char)200.0 == 200, "float cast to unsigned char");

#if defined(__aarch64__) && defined(__linux__)
_Static_assert((wchar_t)-1 > 0, "Linux AArch64 wchar_t is unsigned int");
_Static_assert(_Generic(L'a', unsigned int: 1, default: 0) == 1, "L'a' is unsigned int");
#endif

struct OverAligned16 {
    float a, b, c;
} __attribute__((packed, aligned(16)));

struct Hfa2f {
    float a, b;
};

struct Align16Pair {
    __int128 v;
};

struct Ld2 {
    long double a, b;
};

__attribute__((noinline))
static double take_overaligned(long double p0, struct OverAligned16 p1, long p2, struct Align16Pair p3) {
    return (double)p0 + (double)p1.a + (double)p1.b + (double)p1.c + (double)p2
        + (double)(long long)(p3.v & 0xffff) + (double)(long long)(p3.v >> 64);
}

__attribute__((noinline))
static double va_hfa_and_complex(int tag, double d0, double d1, double d2, double d3,
                                 double d4, double d5, double d6, ...) {
    va_list ap;
    va_start(ap, d6);
    _Complex float cf = va_arg(ap, _Complex float);
    struct Hfa2f hf = va_arg(ap, struct Hfa2f);
    double tail = va_arg(ap, double);
    struct Align16Pair pair = va_arg(ap, struct Align16Pair);
    long double ld = va_arg(ap, long double);
    va_end(ap);
    return tag + d0 + d1 + d2 + d3 + d4 + d5 + d6
        + (double)__real__(cf) + (double)__imag__(cf)
        + (double)hf.a + (double)hf.b + tail
        + (double)(long long)(pair.v & 0xffff) + (double)(long long)(pair.v >> 64)
        + (double)ld;
}

__attribute__((noinline))
static struct Ld2 add_ld2(struct Ld2 x, struct Ld2 y) {
    struct Ld2 r = { x.a + y.a, x.b + y.b };
    return r;
}

static uint32_t f32_bits(float f) {
    uint32_t u;
    memcpy(&u, &f, 4);
    return u;
}

int main(void) {
    volatile char vc = (char)0xEF;
    volatile int vi = (int)vc;
    struct { char bf : 4; } bfs = { (char)0xF };
    printf("char %d %d\n", vi, (int)bfs.bf);

    struct OverAligned16 oa = { 1.25f, 2.5f, 3.75f };
    struct Align16Pair p16 = { ((__int128)7 << 64) | 19 };
    printf("oa %.2f\n", take_overaligned(10.0L, oa, 100L, p16));

    _Complex float cf = 1.5f + 2.25if;
    struct Hfa2f hf = { 4.5f, 8.75f };
    printf("va %.2f\n", va_hfa_and_complex(1, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0,
                                           cf, hf, 9.5, p16, 11.25L));

    struct Ld2 lsum = add_ld2((struct Ld2){ 1.5L, 2.25L }, (struct Ld2){ 3.25L, 4.5L });
    printf("ld2 %.2f %.2f\n", (double)lsum.a, (double)lsum.b);

#ifdef __aarch64__
    float32x4_t a = { 1.0f, -2.0f, 5.0f, -3.0f };
    float32x4_t b = { 0.0f, 5.0f, -1.0f, 4.0f };
    float32x4_t abd = vabdq_f32(a, b);
    float32x4_t pmax = vpmaxq_f32(a, b);
    float32x4_t pmin = vpminq_f32(a, b);
    float32x4_t pmaxnm = vpmaxnmq_f32(a, b);
    float32x4_t pminnm = vpminnmq_f32(a, b);
    float vmax = vmaxvq_f32(a);
    float vmin = vminvq_f32(a);
    float vmaxnm = vmaxnmvq_f32(a);
    float vminnm = vminnmvq_f32(a);
    float32x4_t mx = vmulxq_f32(a, b);
    float32x4_t re = vrecpeq_f32((float32x4_t){ 2.0f, 4.0f, 8.0f, 16.0f });
    float32x4_t rs = vrsqrteq_f32((float32x4_t){ 4.0f, 16.0f, 1.0f, 9.0f });
    uint32x4_t ure = vrecpeq_u32((uint32x4_t){ 0x80000000u, 0x40000000u, 0x7fffffffu, 0x00ffffffu });
    uint32x4_t urs = vrsqrteq_u32((uint32x4_t){ 0x80000000u, 0x40000000u, 0x7fffffffu, 0x00ffffffu });
    float32x2_t cvx = vcvtx_f32_f64((float64x2_t){ 1.0 + 0x1p-40, 1.5 });
    float32x4_t cvx2 = vcvtx_high_f32_f64(cvx, (float64x2_t){ 4.0, -8.0 });
    uint8x8_t v_u8 = { 1, 2, 3, 4, 5, 6, 7, 255 };
    uint16x8_t v_u16 = { 0, 0, 0, 0, 1, 2, 3, 4 };
    int16x8_t v_s16 = { 100, -1, 0x7fff, 1, -2, 0, 50, -50 };
    int8x16_t v_s8q = { 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, -128 };
    uint16x8_t sh8 = vshll_n_u8(v_u8, 8);
    uint32x4_t sh16 = vshll_high_n_u16(v_u16, 16);
    uint16x8_t qsh = vqshluq_n_s16(v_s16, 1);
    int8x8_t suq = vuqadd_s8((int8x8_t){ 1, -2, 127, -128, 3, 4, 5, 6 },
                             (uint8x8_t){ 100, 1, 200, 0, 10, 255, 5, 20 });
    uint8x8_t usq = vsqadd_u8((uint8x8_t){ 100, 1, 200, 0, 10, 255, 5, 20 },
                              (int8x8_t){ 1, -2, 127, -128, 3, 4, 5, 6 });
    int8_t sm = vdupb_laneq_s8(v_s8q, 15);
    uint8_t sum8 = vaddv_u8((uint8x8_t){ 1, 2, 3, 4, 5, 6, 7, 8 });
    printf("neon %x %x %x %x %x %x %x %x %x %x %x %x %x %x %x %x %u %u %u %d %u %d %u\n",
           f32_bits(vgetq_lane_f32(abd, 1)), f32_bits(vgetq_lane_f32(pmax, 0)),
           f32_bits(vgetq_lane_f32(pmin, 1)), f32_bits(vgetq_lane_f32(pmaxnm, 2)),
           f32_bits(vgetq_lane_f32(pminnm, 3)), f32_bits(vmax), f32_bits(vmin),
           f32_bits(vmaxnm), f32_bits(vminnm), f32_bits(vgetq_lane_f32(mx, 2)),
           f32_bits(vgetq_lane_f32(re, 0)), f32_bits(vgetq_lane_f32(rs, 0)),
           vgetq_lane_u32(ure, 0), vgetq_lane_u32(urs, 0),
           f32_bits(vgetq_lane_f32(cvx2, 0)), f32_bits(vgetq_lane_f32(cvx2, 3)),
           (unsigned)vgetq_lane_u16(sh8, 7), (unsigned)vgetq_lane_u32(sh16, 3),
           (unsigned)vgetq_lane_u16(qsh, 2), (int)vget_lane_s8(suq, 5),
           (unsigned)vget_lane_u8(usq, 1), (int)sm, (unsigned)sum8);
#endif
    return 0;
}
