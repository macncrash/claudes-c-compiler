/* A branch whose condition the CFG simplifier works out from constants
 * must apply the casts on the way: inlined with x = 0xffff, wrap16 computes
 * (unsigned short)(x + 1), which is 0, and compares it with 0x7f. The
 * simplifier looked through the cast to 0x10000, took the branch, and every
 * call with a constant argument returned 1 (even at -O0, where the inliner
 * still runs). The loop over runtime values keeps the functions inlinable
 * but not folded wholesale before the CFG pass sees them. */
#include <stdio.h>

static volatile unsigned long long V[] = { 0, 1, 0x7e, 0x7f, 0xff, 0x100, 0x7fff, 0xffff, 0x10000, 0xffffffff };
#define NV (int)(sizeof V / sizeof V[0])

static unsigned short wrap16(unsigned short x, unsigned short y, int n)
{
    unsigned short r = 0;
    if ((short)0x7f <= (short)(x ? (unsigned short)((unsigned)x + 1) : (unsigned short)((unsigned)x - 1)))
        r = 1;
    return (unsigned short)(r + (y & 0) + (n & 0));
}

static int wrap8(unsigned char x, int n)
{
    int r = 5;
    if ((signed char)(x ? (unsigned char)(x + 1) : (unsigned char)(x + 2)) < 0)
        r = 9;
    return r + (n & 0);
}

static long wrap32(unsigned x, int n)
{
    long r = 1;
    if ((int)(n ? x + 1u : x + 2u) > 100)
        r = -1;
    return r;
}

int main(void)
{
    unsigned long h = 0;
    for (int i = 0; i < NV; i++) {
        h = h * 31 + wrap16((unsigned short)V[i], (unsigned short)V[NV - 1 - i], i);
        h = h * 31 + (unsigned long)wrap8((unsigned char)V[i], i);
        h = h * 31 + (unsigned long)wrap32((unsigned)V[i], i & 1);
    }
    printf("loop %lu\n", h);
    printf("wrap16 %d %d %d\n", wrap16((unsigned short)0xffffffffUL, 0x80, -1), wrap16(0xffff, 0, 0), wrap16(0x7e, 1, 1));
    printf("wrap8 %d %d %d\n", wrap8(0xff, 0), wrap8(0x7f, 1), wrap8(0x7e, 2));
    printf("wrap32 %ld %ld %ld\n", wrap32(0xffffffffu, 1), wrap32(0x7fffffffu, 1), wrap32(0xfffffffeu, 0));
    return 0;
}
