// Small helpers written the way generated C is: one label and one goto per
// step, results through a temporary, conditions through _Bool variables.
// Their jump-only blocks are merged before the inliner measures them, so
// they are inlined into callers that loop over them.
#include <stdio.h>

typedef unsigned long usize;
typedef unsigned char u8;
typedef struct { usize tag; usize val; } Opt;
typedef struct { usize start, end; } Range;

static inline _Bool is_space(u8 _1) {
    _Bool _0; _Bool _2; _Bool _3; u8 _4;
bb0:;
    _2 = (_1 == (u8)32);
    _3 = _2;
    if (_3) goto bb2;
    goto bb1;
bb2:;
    _0 = 1;
    goto bb3;
bb1:;
    _4 = (u8)(_1 - (u8)9);
    _0 = (_4 <= (u8)4);
    goto bb3;
bb3:;
    return _0;
}

static inline Opt range_next(Range *_1) {
    Opt _0; _Bool _2; usize _3; usize _4;
bb0:;
    _2 = (_1->start < _1->end);
    if (_2) goto bb1;
    goto bb2;
bb1:;
    _3 = _1->start;
    _4 = _3 + 1;
    goto bb4;
bb4:;
    _1->start = _4;
    _0.tag = 1;
    _0.val = _3;
    goto bb3;
bb2:;
    _0.tag = 0;
    _0.val = 0;
    goto bb3;
bb3:;
    return _0;
}

static inline usize clamp(usize _1, usize _2, usize _3) {
    usize _0;
bb0:;
    if (_1 < _2) goto bb1;
    goto bb2;
bb1:;
    _0 = _2;
    goto bb5;
bb2:;
    if (_1 > _3) goto bb3;
    goto bb4;
bb3:;
    _0 = _3;
    goto bb5;
bb4:;
    _0 = _1;
    goto bb5;
bb5:;
    return _0;
}

// a helper with a loop and a computed exit, called from a loop
static inline usize skip_spaces(const u8 *p, usize n, usize at) {
    usize _0;
bb0:;
    goto bb1;
bb1:;
    if (at < n) goto bb2;
    goto bb4;
bb2:;
    if (is_space(p[at])) goto bb3;
    goto bb4;
bb3:;
    at = at + 1;
    goto bb1;
bb4:;
    _0 = at;
    return _0;
}

__attribute__((noinline)) usize words(const u8 *p, usize n, usize *longest) {
    usize count = 0, best = 0, at = 0;
    for (;;) {
        at = skip_spaces(p, n, at);
        if (at >= n) break;
        usize start = at;
        while (at < n && !is_space(p[at])) at++;
        count++;
        if (at - start > best) best = at - start;
    }
    *longest = best;
    return count;
}

__attribute__((noinline)) usize sum_clamped(usize lo, usize hi, usize a, usize b) {
    Range r = { lo, hi };
    usize s = 0;
    for (;;) {
        Opt o = range_next(&r);
        if (!o.tag) break;
        s += clamp(o.val * 3, a, b);
    }
    return s + r.start * 1000;
}

int main(void) {
    static const u8 text[] = "  alpha\tbeta \n gamma   delta\v\fepsilon\r z ";
    usize longest = 0;
    usize n = words(text, sizeof text - 1, &longest);
    printf("words %lu longest %lu\n", n, longest);
    printf("empty %lu\n", words(text, 0, &longest));
    for (int c = 0; c < 40; c++) if (is_space((u8)c)) printf("space %d\n", c);
    printf("clamp %lu %lu %lu\n", clamp(1, 5, 9), clamp(7, 5, 9), clamp(20, 5, 9));
    printf("sum %lu %lu %lu\n", sum_clamped(0, 10, 4, 20), sum_clamped(5, 5, 0, 1), sum_clamped(3, 4, 100, 200));
    return 0;
}
