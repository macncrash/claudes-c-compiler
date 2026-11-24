// Structs of 9 to 16 bytes returned by small functions that get inlined:
// the result travels as two words, is stored to a temporary created at the
// call (outside the entry block once an earlier call is inlined), copied
// whole into the variable and read back as a pointer and an integer.
// Scalar replacement splits those locals over several rounds.
#include <stdio.h>
#include <string.h>

typedef unsigned long usize;
typedef struct { const unsigned char *ptr; usize len; } Slice;
typedef struct { usize tag; usize val; } Opt;
typedef struct { int a; short b; char c; double d; } Mixed;   // 16 bytes with padding
typedef struct { unsigned lo; unsigned hi; unsigned char tail[5]; } Odd; // 13 bytes used

static inline Slice as_bytes(Slice s) { Slice r; r = s; return r; }
static inline usize len_of(Slice s) { return s.len; }
static inline Slice tail_of(Slice s, usize n) { Slice r; r.ptr = s.ptr + n; r.len = s.len - n; return r; }
static inline Opt some(usize v) { Opt o; o.tag = 1; o.val = v; return o; }
static inline Opt none(void) { Opt o; o.tag = 0; o.val = 0; return o; }
static inline Opt find(Slice s, unsigned char c) {
    for (usize i = 0; i < s.len; i++)
        if (s.ptr[i] == c) return some(i);
    return none();
}
static inline Mixed mixed(int a, double d) { Mixed m; m.a = a; m.b = (short)(a * 3); m.c = (char)(a + 1); m.d = d; return m; }
static inline Mixed bump(Mixed m) { Mixed r = m; r.a += 1; r.d *= 2.0; return r; }
static inline Odd odd(unsigned x) { Odd o; o.lo = x; o.hi = ~x; memset(o.tail, (int)(x & 0x7f), 5); return o; }

__attribute__((noinline)) int eq(Slice a, Slice b) {
    Slice x = as_bytes(a), y = as_bytes(b);
    if (len_of(x) != len_of(y)) return 0;
    for (usize i = 0; i < x.len; i++)
        if (x.ptr[i] != y.ptr[i]) return 0;
    return 1;
}

// results created inside a loop, kept across iterations and across a call
__attribute__((noinline)) usize count_fields(Slice s, unsigned char sep, usize *longest) {
    usize n = 0, best = 0;
    Slice rest = as_bytes(s);
    for (;;) {
        Opt at = find(rest, sep);
        usize here = at.tag ? at.val : rest.len;
        if (here > best) best = here;
        n++;
        if (!at.tag) break;
        rest = tail_of(rest, at.val + 1);
    }
    *longest = best;
    return n;
}

__attribute__((noinline)) double mix(int n) {
    Mixed m = mixed(n, 0.5);
    Mixed keep = m;
    for (int i = 0; i < n; i++) {
        Mixed t = bump(m);
        if (i & 1) keep = t;
        m = t;
    }
    return m.d + keep.d + m.a + keep.a + m.b + keep.c;
}

__attribute__((noinline)) unsigned odd_sum(unsigned x) {
    Odd o = odd(x);
    Odd p = o;
    unsigned t = p.lo + p.hi;
    for (int i = 0; i < 5; i++) t = t * 31 + p.tail[i];
    return t;
}

// the pointer half used as an integer and the integer half as a pointer
__attribute__((noinline)) usize bits(Slice s) {
    Slice t = tail_of(as_bytes(s), 2);
    usize as_int;
    memcpy(&as_int, &t.ptr, sizeof as_int);
    return (as_int - (usize)s.ptr) * 1000 + t.len;
}

int main(void) {
    static const unsigned char text[] = "alpha,be,gamma delta,,e";
    Slice s = { text, sizeof text - 1 };
    Slice u = { text + 6, 2 };
    Slice v = { (const unsigned char *)"be", 2 };
    usize longest = 0;
    printf("eq %d %d %d\n", eq(s, s), eq(u, v), eq(s, v));
    printf("fields %lu longest %lu\n", count_fields(s, ',', &longest), longest);
    Opt f = find(s, ' ');
    Opt g = find(s, '!');
    printf("find %lu %lu %lu %lu\n", f.tag, f.val, g.tag, g.val);
    for (int n = 0; n < 6; n++) printf("mix %d %.3f\n", n, mix(n));
    printf("odd %u %u\n", odd_sum(0x1234567u), odd_sum(0xfffffff1u));
    printf("bits %lu\n", bits(s));
    return 0;
}
