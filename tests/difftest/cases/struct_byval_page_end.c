// Passing or returning a struct by value must read exactly the struct's
// bytes. Each object here is the last thing on a readable page and the next
// page is inaccessible, so a load rounded up to 8 or 16 bytes faults.
#include <stdio.h>
#include <string.h>
#include <sys/mman.h>
#include <unistd.h>

#define DEF(N) \
    struct S##N { unsigned char b[N]; }; \
    __attribute__((noinline)) unsigned sum##N(struct S##N s) { \
        unsigned t = 0; for (int i = 0; i < N; i++) t = t * 31 + s.b[i]; return t; } \
    __attribute__((noinline)) struct S##N ret##N(struct S##N *p) { return *p; } \
    __attribute__((noinline)) unsigned stk##N(long a, long b, long c, long d, long e, long f, \
                                               long g, long h, struct S##N s) { \
        unsigned t = (unsigned)(a + b + c + d + e + f + g + h); \
        for (int i = 0; i < N; i++) t = t * 33 + s.b[i]; return t; }

DEF(1) DEF(2) DEF(3) DEF(4) DEF(5) DEF(6) DEF(7) DEF(8)
DEF(9) DEF(10) DEF(11) DEF(12) DEF(13) DEF(14) DEF(15) DEF(16)
DEF(17) DEF(23) DEF(301)

struct I12 { int a, b, c; };
struct M5 { int a; char c; } __attribute__((packed));
__attribute__((noinline)) int sum_i12(struct I12 s) { return s.a + 3 * s.b + 7 * s.c; }
__attribute__((noinline)) struct I12 ret_i12(struct I12 *p) { return *p; }
__attribute__((noinline)) int sum_m5(struct M5 s) { return s.a * 5 + s.c; }
__attribute__((noinline)) struct M5 ret_m5(struct M5 *p) { return *p; }

static unsigned char *page_end;

// a pointer to `n` bytes that end exactly where the inaccessible page starts
static void *at_end(int n, int seed) {
    unsigned char *p = page_end - n;
    for (int i = 0; i < n; i++) p[i] = (unsigned char)(seed + i * 7 + 1);
    return p;
}

#define RUN(N) do { \
    struct S##N *p = at_end(N, N); \
    unsigned a = sum##N(*p); \
    struct S##N r = ret##N(p); \
    unsigned c = stk##N(1, 2, 3, 4, 5, 6, 7, 8, *p); \
    printf("%3d: %u %d %u\n", N, a, memcmp(&r, p, N), c); } while (0)

int main(void) {
    long pg = sysconf(_SC_PAGESIZE);
    unsigned char *m = mmap(0, 2 * pg, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANON, -1, 0);
    if (m == MAP_FAILED || mprotect(m + pg, pg, PROT_NONE) != 0) { puts("no guard page"); return 1; }
    page_end = m + pg;
    RUN(1); RUN(2); RUN(3); RUN(4); RUN(5); RUN(6); RUN(7); RUN(8);
    RUN(9); RUN(10); RUN(11); RUN(12); RUN(13); RUN(14); RUN(15); RUN(16);
    RUN(17); RUN(23); RUN(301);

    struct I12 *q = (struct I12 *)(page_end - sizeof(struct I12));
    q->a = 11; q->b = -22; q->c = 33;
    struct I12 qr = ret_i12(q);
    printf("i12: %d %d %d %d\n", sum_i12(*q), qr.a, qr.b, qr.c);

    struct M5 *w = (struct M5 *)(page_end - sizeof(struct M5));
    w->a = 123456; w->c = -7;
    struct M5 wr = ret_m5(w);
    printf("m5: %d %d %d\n", sum_m5(*w), wr.a, wr.c);
    return 0;
}
