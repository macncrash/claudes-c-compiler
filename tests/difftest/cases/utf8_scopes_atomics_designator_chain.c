#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stddef.h>
#include <stdint.h>

#ifdef __APPLE__
#define SYM_PREFIX "_"
#else
#define SYM_PREFIX ""
#endif

/* Backslash-newline continuation in a macro must not shift subsequent __LINE__. */
#define MULTILINE_ADD(a, b) \
    ((a) + (b))

static int line_after_splice(void) {
    int base = __LINE__;
    int v = MULTILINE_ADD(1, 2);
    int next = __LINE__;
    return (v == 3 && next - base == 2) ? 1 : 0;
}

/* 1. UTF-8 identifiers, UCN unification, UTF-8 macros, stringify, and static locals. */
#define макро 7
#define マクロ 11
#define STR1(x) #x
#define STR(x) STR1(x)
#define CAT1(a, b) a ## b
#define CAT(a, b) CAT1(a, b)

static int привет = 3;
static int Lefèvre = 10;

__attribute__((noinline))
static int сумма_utf8(int a, int b) {
    static int é = 5;
    int c = a + b;
    é += c;
    return é + привет;
}

static int test_utf8(void) {
    int ok = 1;
    ok &= (Lef\u00e8vre == 10);
    Lef\u00e8vre += 4;
    ok &= (Lefèvre == 14);
    ok &= (макро == 7);
#if マクロ == 11
    ok &= 1;
#else
    ok &= 0;
#endif
    ok &= (strcmp(STR(café), "café") == 0);
    {
        int CAT(Lef, èvre) = 25;
        ok &= (CAT(Lef, èvre) == 25);
    }
    ok &= (Lefèvre == 14);
    ok &= (сумма_utf8(2, 3) == 13);
    ok &= (сумма_utf8(1, 1) == 15);
    return ok;
}

/* 2. String/memory builtins and return types. */
static int test_builtins(void) {
    char buf[32];
    strcpy(buf, "hi");
    char *r1 = __builtin_strncat(buf, " world!", 6);
    char *d1 = __builtin_strdup("hello");
    char *d2 = __builtin_strndup("abcdef", 3);
    char dst[16];
    char *end = __builtin_stpcpy(dst, "xyz");
    void *m = __builtin_memchr("abcde", 'd', 5);
    size_t sp1 = __builtin_strcspn("hello123", "0123456789");
    size_t sp2 = __builtin_strspn("aaabbb", "a");

    int ok = 1;
    ok &= (r1 == buf && strcmp(buf, "hi world") == 0);
    ok &= (d1 != NULL && *d1 == 'h' && strcmp(d1, "hello") == 0);
    ok &= (d2 != NULL && strcmp(d2, "abc") == 0);
    ok &= (end == dst + 3 && strcmp(dst, "xyz") == 0);
    ok &= (m != NULL && *(const char *)m == 'd');
    ok &= (sp1 == 5 && sp2 == 3);
    ok &= (sizeof(__builtin_strdup("a")) == sizeof(char *));
    ok &= (sizeof(__builtin_memchr(buf, 'i', 2)) == sizeof(void *));
    ok &= (sizeof(__builtin_strcspn("a", "b")) == sizeof(size_t));
    ok &= (sizeof(__builtin_strspn("a", "b")) == sizeof(size_t));
    free(d1);
    free(d2);
    return ok;
}

/* 3. Block-scope and file-scope __asm__ variable aliases without double-rename or leak. */
struct Pair7 { int a, b; };
struct Pair7 real_z7 = { 101, 202 };
int alias_target = 30;
extern int alias_var __asm__(SYM_PREFIX "alias_target");
int outer_x = 10;

static int test_asm_aliases(void) {
    int ok = 1;
    ok &= (alias_var == 30);
    {
        struct Pair7Local { int a, b; };
        extern struct Pair7Local x __asm__(SYM_PREFIX "real_z7");
        extern struct Pair7Local x __asm__(SYM_PREFIX "real_z7"); /* redecl in same block */
        static struct Pair7Local *px = &x;
        ok &= (x.a == 101 && x.b == 202);
        ok &= (px->a == 101 && px->b == 202);
    }
    {
        int local_x = 10;
        {
            extern int local_x __asm__(SYM_PREFIX "alias_target");
            extern int local_x __asm__(SYM_PREFIX "alias_target");
            ok &= (local_x == 30);
        }
        ok &= (local_x == 10); /* must not leak out of block */
    }
    {
        /* Block-scope label referencing another symbol must not double-rename. */
        extern int local_ref __asm__(SYM_PREFIX "outer_x");
        ok &= (local_ref == 10);
    }
    return ok;
}

/* 4. C99 selection/iteration statement scopes and shadowed enum restore. */
enum { IN = 0, A_ENUM = 10 };
int GLOBAL_IN = 7;

static int test_scopes(int cond_one) {
    int ok = 1;
    int a = -1;

    if (sizeof(enum { IN = 1 }) && cond_one)
        a = IN;
    ok &= (a == 1 && IN == 0);

    a = -1;
    if (cond_one == 0)
        (void)sizeof(enum { IN = 9 });
    else
        a = IN;
    ok &= (a == 0 && IN == 0);

    a = -1;
    switch (cond_one + 0 * (int)sizeof(enum { IN = 2 })) {
    case 1:
        a = IN;
        break;
    }
    ok &= (a == 2 && IN == 0);

    a = -1;
    while (sizeof(enum { IN = 3 })) {
        a = IN;
        break;
    }
    ok &= (a == 3 && IN == 0);

    {
        int iters = 0;
        do {
            (void)sizeof(enum { IN = 4 });
            iters++;
        } while (IN == 4 && iters < 3);
        ok &= (iters == 1 && IN == 0);
    }

    {
        int sum = 0;
        for (int i = 0; i < (int)sizeof(enum { IN = 5 }) - 2; i++)
            sum += IN;
        ok &= (sum == 10 && IN == 0);
    }

    {
        int seen = 0;
        for (int i = 0; i < 1; i += (int)sizeof(enum { GLOBAL_IN = 42 }) > 0)
            seen = GLOBAL_IN;
        ok &= (seen == 42 && GLOBAL_IN == 7);
    }

    {
        int x = 0;
        for (int i = 0; i < 1; x = (int)sizeof(enum { A_ENUM = A_ENUM + 1 }) * 0 + A_ENUM, i++)
            ;
        ok &= (x == 11 && A_ENUM == 10);
    }

    {
        /* Declaration-free block must not leak inline enum definitions. */
        { (void)sizeof(enum { IN = 77 }); }
        ok &= (IN == 0);
    }
    return ok;
}

/* 5. Atomic memorder side effects and compare-exchange argument evaluation order. */
static int ord_calls = 0;
static int cas_exp = 0;
static int next_ord(void) {
    ord_calls++;
    return __ATOMIC_SEQ_CST;
}
static int prep_cas_ord(void) {
    ord_calls++;
    cas_exp = 1;
    return __ATOMIC_SEQ_CST;
}

static int test_atomics(void) {
    int x = 0;
    ord_calls = 0;
    __atomic_store_n(&x, 1, next_ord());
    int v1 = __atomic_load_n(&x, next_ord());
    int v2 = __atomic_fetch_add(&x, 4, next_ord());
    int v3 = __atomic_exchange_n(&x, 1, next_ord());
    cas_exp = 0;
    int cas_ok = __atomic_compare_exchange_n(&x, &cas_exp, 9, 0, prep_cas_ord(), next_ord());

    int ok = 1;
    ok &= (v1 == 1 && v2 == 1 && v3 == 5);
    ok &= (cas_ok == 1 && x == 9 && cas_exp == 1);
    ok &= (ord_calls == 6);
    return ok;
}

/* 6. ms_struct + packed / pragma pack size & alignment. */
struct __attribute__((ms_struct, packed)) MsPacked {
    int a;
    signed char b;
    int x : 12, y : 4, : 0, : 4, z : 3;
    char d;
};
struct __attribute__((ms_struct)) MsDisc {
    char a : 1;
    int b : 1;
};

static int test_ms_struct(void) {
    /* Only verify ms_struct rules when the compiler honors ms_struct on this target. */
    if (sizeof(struct MsDisc) != 8)
        return 1;
    return (sizeof(struct MsPacked) == 20 && _Alignof(struct MsPacked) == 4) ? 1 : 0;
}

/* 7. Nested designator continuation, unsized array length, braced scalars, and re-init reset. */
struct P { int a, b; };
struct S { struct P x[3]; };
union U { struct P p; long long raw; };
struct W { union U u; };

static struct S g_cont[] = { [1].x[0].b = 5, 6, 7 };
static struct S g_wrap[] = { [0].x[2].b = 10, 11 };
static struct S g_sub[] = { [1].x[1] = { 8, 9 }, [1].x[2].a = 10, [1].x[2].b = 11 };
static struct S g_bscalar[] = { [1].x[0].b = { 5 }, { 6 }, 7 };
static struct S g_reinit = { .x[0] = { 1, 2 }, .x[0] = { 3 } };
static struct S g_empty = { .x[0] = { 1, 2 }, .x[0] = {} };
static struct W g_union = { .u.raw = 0x1122334455667788LL, .u.p = { 1 } };

static int test_designators(void) {
    struct S l_cont[] = { [1].x[0].b = 5, 6, 7 };
    struct S l_wrap[] = { [0].x[2].b = 10, 11 };
    struct S l_reinit = { .x[0] = { 1, 2 }, .x[0] = { 3 } };
    struct S l_empty = { .x[0] = { 1, 2 }, .x[0] = {} };

    int ok = 1;
    ok &= (sizeof(g_cont) / sizeof(g_cont[0]) == 2);
    ok &= (g_cont[1].x[0].a == 0 && g_cont[1].x[0].b == 5);
    ok &= (g_cont[1].x[1].a == 6 && g_cont[1].x[1].b == 7);
    ok &= (sizeof(g_wrap) / sizeof(g_wrap[0]) == 2);
    ok &= (g_wrap[0].x[2].b == 10 && g_wrap[1].x[0].a == 11);
    ok &= (g_sub[1].x[0].a == 0 && g_sub[1].x[1].a == 8 && g_sub[1].x[1].b == 9 && g_sub[1].x[2].a == 10 && g_sub[1].x[2].b == 11);
    ok &= (g_bscalar[1].x[0].a == 0 && g_bscalar[1].x[0].b == 5 && g_bscalar[1].x[1].a == 6 && g_bscalar[1].x[1].b == 0 && g_bscalar[1].x[2].a == 7);
    ok &= (g_reinit.x[0].a == 3 && g_reinit.x[0].b == 0);
    ok &= (g_empty.x[0].a == 0 && g_empty.x[0].b == 0);
    ok &= (g_union.u.p.a == 1 && g_union.u.p.b == 0);

    ok &= (sizeof(l_cont) / sizeof(l_cont[0]) == 2);
    ok &= (l_cont[1].x[0].b == 5 && l_cont[1].x[1].a == 6 && l_cont[1].x[1].b == 7);
    ok &= (sizeof(l_wrap) / sizeof(l_wrap[0]) == 2);
    ok &= (l_wrap[0].x[2].b == 10 && l_wrap[1].x[0].a == 11);
    ok &= (l_reinit.x[0].a == 3 && l_reinit.x[0].b == 0);
    ok &= (l_empty.x[0].a == 0 && l_empty.x[0].b == 0);
    return ok;
}

int main(void) {
    int r1 = line_after_splice();
    int r2 = test_utf8();
    int r3 = test_builtins();
    int r4 = test_asm_aliases();
    int r5 = test_scopes(1);
    int r6 = test_atomics();
    int r7 = test_ms_struct();
    int r8 = test_designators();
    printf("%d %d %d %d %d %d %d %d\n", r1, r2, r3, r4, r5, r6, r7, r8);
    return (r1 && r2 && r3 && r4 && r5 && r6 && r7 && r8) ? 0 : 1;
}
