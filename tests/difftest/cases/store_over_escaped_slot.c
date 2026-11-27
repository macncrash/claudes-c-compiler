/* A local whose address a callee kept is stored to twice with a load
 * through that address between: the load reads the first store, so it
 * must stay. The AArch64 peephole dropped a store that a later store to the
 * same stack slot overwrote when nothing between named sp, so a fully
 * unrolled `L.n++` loop that reads `esc->n` saw L.n's value from before the
 * loop. Escapes through a global, an out-parameter and a struct member, at
 * 32 and 64 bits, with loads of the same and of a narrower width. */
#include <stdio.h>

struct S { unsigned n; short buf[16]; };
static struct S *esc;
__attribute__((noinline)) static void keep(struct S *z) { esc = z; }

__attribute__((noinline)) unsigned long unrolled(void)
{
    struct S L = { 0 };
    keep(&L);
    for (unsigned i = 3; i < 12; i++) {
        L.buf[L.n & 15] = (short)(L.buf[L.n & 15] + (short)esc->n);
        L.n++;
    }
    unsigned long s = L.n;
    for (int k = 0; k < 16; k++)
        s = s * 5 + (unsigned long)L.buf[k];
    return s;
}

static long *lp;
__attribute__((noinline)) static void keep_long(long *p) { lp = p; }

__attribute__((noinline)) long twice64(long a)
{
    long x = a;
    keep_long(&x);
    x = a + 1;
    long seen = *lp;
    x = a + 2;
    return seen * 1000 + x + *lp;
}

__attribute__((noinline)) static void out_param(int **slot, int *p) { *slot = p; }

__attribute__((noinline)) int twice32_out(int a)
{
    int v = 0, *alias;
    out_param(&alias, &v);
    v = a;
    int first = *alias;
    v = a * 3;
    unsigned char low = *(unsigned char *)alias;
    v = a * 5;
    return first * 100 + low * 10 + v + *alias;
}

struct Holder { unsigned *p; };
__attribute__((noinline)) static void hold(struct Holder *h, unsigned *p) { h->p = p; }

__attribute__((noinline)) unsigned sum_seen(unsigned n)
{
    struct Holder h;
    unsigned cnt = 0, total = 0;
    hold(&h, &cnt);
    for (unsigned i = 0; i < 6; i++) {
        cnt = cnt + n;
        total += *h.p;
    }
    return total * 7 + cnt;
}

int main(void)
{
    printf("unrolled %lu\n", unrolled());
    printf("twice64 %ld %ld\n", twice64(10), twice64(-3));
    printf("twice32 %d %d\n", twice32_out(4), twice32_out(-7));
    printf("sum_seen %u %u\n", sum_seen(3), sum_seen(100));
    return 0;
}
