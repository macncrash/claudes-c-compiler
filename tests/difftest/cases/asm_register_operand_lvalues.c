/* Register operands of inline asm that are not plain locals: struct members,
 * array elements, dereferences and globals, as outputs, inputs, read-write
 * and tied operands. Outputs must reach the object (not the slot holding its
 * address), and a narrow scalar must not overwrite its neighbors. */
#include <stdio.h>
#include <string.h>

#ifdef __aarch64__
typedef unsigned char v8 __attribute__((__vector_size__(8)));
typedef unsigned char v16 __attribute__((__vector_size__(16)));
typedef float v4f __attribute__((__vector_size__(16)));
struct D { v8 val[2]; };
struct Q { int tag; v16 val[3]; v4f f; };
struct N { struct Q q[2]; };
struct W { v16 v; };
struct S { char c[12]; short h[6]; int i[4]; float f[4]; double d[3]; long l[3]; int *p[3]; _Bool b[8]; };

static struct Q g;
static v16 ga[3];
static int gi[3];
static int calls;

static void show(const char *n, const void *p, int k)
{
    const unsigned char *b = p;
    printf("%-10s", n);
    while (k--) printf("%02x", *b++);
    puts("");
}

__attribute__((noinline)) static struct D out_d(v8 a, v8 b)
{
    struct D r;
    __asm__("add %0.8b, %2.8b, %3.8b\n\tsub %1.8b, %2.8b, %3.8b"
            : "=&w"(r.val[0]), "=&w"(r.val[1]) : "w"(a), "w"(b));
    return r;
}

__attribute__((noinline)) static void out_ptr(struct Q *p, v16 a, int i)
{
    __asm__("mvn %0.16b, %1.16b" : "=w"(p->val[i]) : "w"(a));
}

__attribute__((noinline)) static v16 in_ptr(const struct Q *p, int i)
{
    v16 r;
    __asm__("eor %0.16b, %1.16b, %2.16b" : "=w"(r) : "w"(p->val[i]), "w"(p->val[2]));
    return r;
}

__attribute__((noinline)) static void inout(struct N *n, int i, int j, v16 a)
{
    __asm__("add %0.16b, %0.16b, %1.16b" : "+w"(n->q[i].val[j]) : "w"(a));
}

__attribute__((noinline)) static void deref(v16 *p, v16 a)
{
    __asm__("add %0.16b, %0.16b, %2.16b\n\tmov %1.16b, %0.16b" : "+w"(*p), "=&w"(p[1]) : "w"(a));
}

__attribute__((noinline)) static void globals(v16 a, int i)
{
    __asm__("mov %0.16b, %2.16b\n\tmvn %1.16b, %2.16b" : "=&w"(g.val[1]), "=&w"(ga[i]) : "w"(a));
    __asm__("add %w0, %w0, #5" : "+r"(gi[i]));
}

__attribute__((noinline)) static void tied(struct Q *p, v16 a)
{
    __asm__("add %0.16b, %0.16b, %2.16b" : "=w"(p->val[0]) : "0"(p->val[1]), "w"(a));
}

__attribute__((noinline)) static v16 local_array(v16 a, int i)
{
    v16 t[3];
    memset(t, 1, sizeof t);
    __asm__("add %0.16b, %1.16b, %1.16b" : "=w"(t[i]) : "w"(a));
    return t[0] + t[1] + t[2];
}

__attribute__((noinline)) static v8 small(v8 a) { return a + a; }

__attribute__((noinline)) static v8 in_values(v8 a, struct D *d)
{
    v8 r;
    __asm__("add %0.8b, %1.8b, %2.8b\n\tadd %0.8b, %0.8b, %3.8b"
            : "=&w"(r) : "w"(small(a)), "w"(a + d->val[1]), "w"(d->val[0]));
    return r;
}

/* every scalar width, with neighbors on both sides */
__attribute__((noinline)) static void scalars(struct S *s, int k, volatile int *v)
{
    __asm__("mov %w0, #65" : "=r"(s->c[k]));
    __asm__("mov %w0, #4660" : "=r"(s->h[k]));
    __asm__("add %w0, %w0, %w1" : "+r"(s->i[k]) : "r"(s->i[0]));
    __asm__("fadd %s0, %s1, %s2" : "=w"(s->f[k]) : "w"(s->f[0]), "w"(s->f[1]));
    __asm__("fadd %d0, %d0, %d1" : "+w"(s->d[1]) : "w"(s->d[0]));
    __asm__("add %0, %1, #7" : "=r"(s->l[1]) : "r"(s->l[0]));
    __asm__("add %0, %0, #4" : "+r"(s->p[k]));
    __asm__("mov %w0, #1" : "=r"(s->b[k]));
    __asm__("add %w0, %w0, #1" : "+r"(*v));
}

static int next(void) { return calls++; }

int main(void)
{
    static int target[4] = {10, 20, 30, 40};
    int i, vi[3] = {1, 2, 3};
    v8 a8, b8;
    v16 a, b, pair[2];
    struct Q q;
    struct N n;
    struct S s;
    struct W w;
    struct D d;
    for (i = 0; i < 8; i++) { a8[i] = i * 9; b8[i] = i + 1; }
    for (i = 0; i < 16; i++) { a[i] = i * 5 + 3; b[i] = 200 - i; }

    d = out_d(a8, b8); show("out_d", &d, sizeof d);
    a8 = in_values(a8, &d); show("in_values", &a8, 8);
    memset(&q, 0, sizeof q); q.tag = 7; q.val[2] = b;
    out_ptr(&q, a, 1); show("out_ptr", q.val, 48);
    b = in_ptr(&q, 1); show("in_ptr", &b, 16);
    memset(&n, 3, sizeof n); inout(&n, 1, 2, a); show("inout", &n, sizeof n);
    for (i = 0; i < 4; i++) q.f[i] = i + 0.5f;
    __asm__("fadd %0.4s, %0.4s, %0.4s" : "+w"(q.f));
    printf("%g %g %g %g\n", q.f[0], q.f[1], q.f[2], q.f[3]);
    pair[0] = a; pair[1] = b; deref(pair, b); show("deref", pair, 32);
    globals(a, 2); show("globals", g.val, 48); show("ga", ga, 48);
    tied(&q, a); show("tied", q.val, 48);
    b = local_array(a, 1); show("local", &b, 16);
    __asm__("mvn %0.16b, %1.16b" : "=w"(w.v) : "w"(q.val[1])); show("wrapped", &w, 16);

    memset(&s, 0x11, sizeof s); memset(s.b, 0, sizeof s.b);
    for (i = 0; i < 4; i++) { s.i[i] = i + 1; s.f[i] = i + 1.5f; }
    for (i = 0; i < 3; i++) { s.d[i] = i + 1; s.l[i] = i + 5; s.p[i] = target; }
    scalars(&s, 2, &vi[1]);
    show("c", s.c, sizeof s.c); show("h", s.h, sizeof s.h); show("b", s.b, sizeof s.b);
    printf("%d %d %d %d\n", s.i[0], s.i[1], s.i[2], s.i[3]);
    printf("%g %g %g %g\n", s.f[0], s.f[1], s.f[2], s.f[3]);
    printf("%g %g %g, %ld %ld %ld\n", s.d[0], s.d[1], s.d[2], s.l[0], s.l[1], s.l[2]);
    printf("%d %d, %d %d %d, %d %d %d\n", *s.p[1], *s.p[2], vi[0], vi[1], vi[2], gi[0], gi[1], gi[2]);

    /* the operand's address is computed once */
    __asm__("add %0.16b, %0.16b, %1.16b" : "+w"(q.val[next()]) : "w"(a));
    show("once", q.val, 48);
    printf("calls %d tag %d\n", calls, q.tag);
    return 0;
}
#else
int main(void) { return 0; }
#endif
