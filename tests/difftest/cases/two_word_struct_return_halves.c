// A struct of 9 to 16 bytes is returned in two registers. The value is
// assembled from a low and a high half that may each be a constant, an
// argument, a loaded value or a computed one; the AArch64 backend moves the
// halves straight into the result registers.
#include <stdio.h>
#include <string.h>

typedef unsigned long u64;
typedef struct { const char *p; u64 n; } Str;
typedef struct { u64 lo; u64 hi; } Pair;
typedef struct { int tag; double v; } Tagged;
typedef struct { u64 a; unsigned b; } Twelve;      // 12 bytes of data, 16 with padding
typedef struct { unsigned char b[9]; } Nine;

#define NI __attribute__((noinline))

NI Str name(int r) {
    switch (r) {
    case 1: return (Str){"s1", 2};
    case 2: return (Str){"s22", 3};
    case 3: return (Str){"", 0};
    default: return (Str){"other", 5};
    }
}
NI Str mk(const char *p, u64 n) { Str s; s.p = p; s.n = n; return s; }
NI Str swap_in(u64 n, const char *p) { Str s; s.n = n; s.p = p; return s; }
NI Pair consts(void) { return (Pair){0x1122334455667788ul, 0x99aabbccddeeff00ul}; }
NI Pair lo_only(u64 x) { return (Pair){x, 0}; }
NI Pair hi_only(u64 x) { return (Pair){0, x}; }
NI Pair same(u64 x) { return (Pair){x, x}; }
NI Pair crossed(u64 a, u64 b) { return (Pair){b, a}; }
NI Pair computed(u64 a, u64 b) { return (Pair){a * 3 + b, (a ^ b) >> 5}; }
NI Pair loaded(const u64 *p) { return (Pair){p[1], p[0]}; }
NI Pair minus_one(u64 x) { return (Pair){~0ul, x}; }
NI Tagged tagged(int t, double v) { Tagged r; r.tag = t; r.v = v * 2; return r; }
NI Twelve twelve(u64 a, unsigned b) { Twelve t; t.a = a + 1; t.b = b ^ 0xff; return t; }
NI Nine nine(int seed) { Nine n; for (int i = 0; i < 9; i++) n.b[i] = (unsigned char)(seed * 7 + i); return n; }
// the high half read after a call that overwrites the argument registers
NI u64 clobber(u64 x) { return x * 0x9e3779b97f4a7c15ul; }
NI Pair after_call(u64 a, u64 b) { u64 c = clobber(a); return (Pair){c + b, a}; }
// many live values, so some halves come from the stack
NI Pair crowded(u64 a, u64 b, u64 c, u64 d, u64 e, u64 f, u64 g, u64 h) {
    u64 s = clobber(a) + clobber(b) + clobber(c) + clobber(d);
    u64 t = clobber(e) ^ clobber(f) ^ clobber(g) ^ clobber(h);
    return (Pair){s + a + c + e + g, t + b + d + f + h};
}

int main(void) {
    for (int r = 0; r < 5; r++) { Str s = name(r); printf("name %d [%s] %lu\n", r, s.p, s.n); }
    Str a = mk("abc", 3), b = swap_in(4, "wxyz");
    printf("mk [%s] %lu [%s] %lu\n", a.p, a.n, b.p, b.n);
    Pair p[] = { consts(), lo_only(7), hi_only(8), same(9), crossed(10, 11), computed(123456789, 987654321),
                 minus_one(5), after_call(3, 4), crowded(1, 2, 3, 4, 5, 6, 7, 8) };
    for (unsigned i = 0; i < sizeof p / sizeof p[0]; i++) printf("pair %u %lx %lx\n", i, p[i].lo, p[i].hi);
    u64 mem[2] = { 0xdead, 0xbeef };
    Pair l = loaded(mem);
    printf("loaded %lx %lx\n", l.lo, l.hi);
    Tagged t = tagged(-3, 1.25);
    Twelve w = twelve(41, 0x0f);
    Nine n = nine(5);
    printf("tagged %d %.2f twelve %lu %u nine", t.tag, t.v, w.a, w.b);
    for (int i = 0; i < 9; i++) printf(" %d", n.b[i]);
    printf("\n");
    return 0;
}
