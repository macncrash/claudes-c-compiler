/* Regression test for:
 * 1. Union arm switching in designated initializers (both local and static,
 *    direct unions and anonymous unions): switching to another member must
 *    zero-initialize the union before applying the new member's designator.
 * 2. ExprId cache ABA collision when lowering cloned InitializerItems for
 *    anonymous struct/union designated initializers: a runtime double binop
 *    and a subsequent runtime int binop reused the same heap address and
 *    caused an integer to be cast from double.
 */
#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>

static volatile int VZ = 0;

struct AnonUnion {
    union {
        unsigned long long uq;
        struct { unsigned ulo; unsigned uhi; };
    };
};

struct NamedUnion {
    union {
        unsigned long long q;
        struct { unsigned lo; unsigned hi; } s;
    } u;
};

struct DeepAnon {
    union {
        unsigned long long uq5;
        double ud9;
    };
    struct {
        int a[2];
        union {
            unsigned long long uq16;
            double ud20;
        };
    };
};

struct FamAnon {
    int n;
    union {
        unsigned long long hdr_q;
        struct { unsigned hdr_lo; unsigned hdr_hi; };
    };
    int data[];
};

static struct AnonUnion G1 = { .uq = 0x1122334455667788ULL, .uhi = 138 };
static struct AnonUnion G2 = { .uq = 0x1122334455667788ULL, .uhi = 138, .ulo = 93 };
static struct AnonUnion G3 = { .ulo = 93, .uq = 0x1122334455667788ULL, .uhi = 138 };
static struct NamedUnion GN1 = { .u.q = 0x1122334455667788ULL, .u.s.hi = 42 };
static struct NamedUnion GN2 = { .u = { .q = 0x1122334455667788ULL }, .u.s.hi = 42 };

int main(void) {
    struct AnonUnion l1 = { .uq = 0x1122334455667788ULL, .uhi = 138 };
    struct AnonUnion l2 = { .uq = 0x1122334455667788ULL, .uhi = 138, .ulo = 93 };
    struct AnonUnion l3 = { .ulo = 93, .uq = 0x1122334455667788ULL, .uhi = 138 };
    struct AnonUnion l4 = { .uq = 0x1122334455667788ULL + (unsigned long long)VZ, .uhi = 138 + (unsigned)VZ };
    struct NamedUnion ln1 = { .u.q = 0x1122334455667788ULL, .u.s.hi = 42 };
    struct NamedUnion ln2 = { .u = { .q = 0x1122334455667788ULL }, .u.s.hi = 42 };

    struct DeepAnon d = (struct DeepAnon){
        .uq16 = 2598902246ULL,
        .ud9 = (double)(12.5 + VZ),
        .ud20 = -2.25,
        .a = { (int)(89 + VZ), (int)(-65 + VZ) }
    };

    printf("G1 %08x %08x\n", G1.ulo, G1.uhi);
    printf("G2 %08x %08x\n", G2.ulo, G2.uhi);
    printf("G3 %08x %08x\n", G3.ulo, G3.uhi);
    printf("GN %08x %08x %08x %08x\n", GN1.u.s.lo, GN1.u.s.hi, GN2.u.s.lo, GN2.u.s.hi);
    printf("L1 %08x %08x\n", l1.ulo, l1.uhi);
    printf("L2 %08x %08x\n", l2.ulo, l2.uhi);
    printf("L3 %08x %08x\n", l3.ulo, l3.uhi);
    printf("L4 %08x %08x\n", l4.ulo, l4.uhi);
    printf("LN %08x %08x %08x %08x\n", ln1.u.s.lo, ln1.u.s.hi, ln2.u.s.lo, ln2.u.s.hi);
    printf("D %d %d %.2f %.2f\n", d.a[0], d.a[1], d.ud9, d.ud20);

    struct FamAnon *f = calloc(1, sizeof(*f) + 4 * sizeof(int));
    f->n = 4;
    f->hdr_lo = 7;
    f->hdr_hi = 11;
    for (int i = 0; i < 4; i++) f->data[i] = i * 5 - 3 + VZ;
    printf("FAM %zu %zu %llu %d %d\n", sizeof(*f), offsetof(struct FamAnon, data), f->hdr_q, f->data[0], f->data[3]);
    free(f);
    return 0;
}
