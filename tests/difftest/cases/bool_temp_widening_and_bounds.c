// Comparison results kept in _Bool (and other narrow) temporaries and
// tested or widened later. The widening of a value known to be 0 or 1 is
// dropped; widenings of narrow values that may be negative or use the
// whole byte must stay. Checks guarded by an earlier test through such a
// temporary may be removed, others may not.
#include <stdio.h>

typedef unsigned long usize;
typedef struct { const unsigned char *ptr; usize len; } Slice;

#define NI __attribute__((noinline))

static int panics;
NI void bounds(usize i, usize n) { panics++; printf("bounds %lu %lu\n", i, n); }

NI usize sum(Slice a) {
    usize s = 0, i = 0;
    for (;;) {
        _Bool c = (i < a.len);
        _Bool d = c;
        if (!d) break;
        usize k = i, m = a.len;
        if (k >= m) { bounds(k, m); break; }
        s += a.ptr[k];
        i = i + 1;
    }
    return s;
}

// the guard is one too generous: the check is needed on the last round
NI usize sum_off_by_one(Slice a) {
    usize s = 0, i = 0;
    for (;;) {
        _Bool c = (i <= a.len);
        if (!c) break;
        if (i >= a.len) { bounds(i, a.len); break; }
        s += a.ptr[i];
        i++;
    }
    return s;
}

NI long widen_bool(long a, long b) {
    _Bool lt = a < b, eq = a == b;
    long x = lt;            // 0 or 1
    long y = (long)eq << 4;
    unsigned long z = (unsigned long)(_Bool)(a != b) * 100;
    return x + y + (long)z + (lt & eq) + (lt | eq) * 1000;
}

// narrow values that are not booleans keep their sign or zero extension
NI long widen_schar(signed char c) { long x = c; return x * 3; }
NI unsigned long widen_uchar(unsigned char c) { unsigned long x = c; return x * 3; }
NI long widen_short(short s, unsigned short u) { long a = s; long b = u; return a * 7 + b; }
NI long narrow_arith(int a, int b) {
    signed char d = (signed char)(a - b);       // may be negative
    unsigned char e = (unsigned char)(a + b);   // may exceed 127
    short f = (short)(a * b);
    long x = d, y = e, z = f;
    return x * 1000000 + y * 1000 + z;
}
NI long bool_from_memory(const unsigned char *p) {
    // a byte that is not known to be 0 or 1
    unsigned char raw = *p;
    long w = raw;
    _Bool b = raw;          // normalized by the conversion
    return w * 10 + b;
}
NI int chain(int a, int b, int c) {
    _Bool p = a < b;
    _Bool q = b < c;
    _Bool r = p && q;
    _Bool s = p ^ q;
    int t = r ? 10 : 20;
    if (s) t += 5;
    if (p == q) t += 100;
    return t + (int)r * 3 + (int)s * 7;
}

int main(void) {
    static const unsigned char data[] = { 1, 2, 3, 250, 200, 7 };
    Slice a = { data, sizeof data }, e = { data, 0 };
    printf("sum %lu %lu\n", sum(a), sum(e));
    printf("off %lu %lu panics %d\n", sum_off_by_one(a), sum_off_by_one(e), panics);
    printf("widen %ld %ld %ld\n", widen_bool(1, 2), widen_bool(2, 2), widen_bool(3, 2));
    printf("schar %ld %ld uchar %lu %lu\n", widen_schar(-5), widen_schar(127), widen_uchar(200), widen_uchar(7));
    printf("short %ld %ld\n", widen_short(-2, 65535), widen_short(32767, 1));
    printf("narrow %ld %ld %ld\n", narrow_arith(3, 100), narrow_arith(200, 100), narrow_arith(-300, 301));
    unsigned char m[] = { 0, 1, 2, 255 };
    for (int i = 0; i < 4; i++) printf("mem %ld\n", bool_from_memory(m + i));
    for (int i = 0; i < 4; i++) printf("chain %d %d\n", chain(i, 2, 3 - i), chain(3 - i, i, 2));
    return 0;
}
