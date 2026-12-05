/* Regression test for:
 * 1. File-scope tentative definitions of incomplete struct/union types that
 *    are completed later in the translation unit (C11 6.9.2p3).
 * 2. Natural alignment of #pragma pack(4) / __attribute__((packed)) globals
 *    holding pointers so they are not over-aligned to 8 bytes (Mach-O ld64).
 */
#include <stddef.h>
#include <stdio.h>

struct ForwardS A;
static union ForwardU B;

struct ForwardS {
    int x;
    double d;
};

union ForwardU {
    long long q;
    int i;
};

#pragma pack(4)
struct Pack4Ptr {
    short tag;
    int *ptr;
};
#pragma pack()

int target_val = 42;
struct Pack4Ptr p4 = { .tag = 7, .ptr = &target_val };

int main(void) {
    A.x = -13;
    A.d = 3.5;
    B.q = 0x123456789ULL;
    printf("A %d %.1f %zu\n", A.x, A.d, sizeof(A));
    printf("B %llx %zu\n", B.q, sizeof(B));
    printf("P4 %d %d %zu %zu\n", p4.tag, *p4.ptr, sizeof(p4), offsetof(struct Pack4Ptr, ptr));
    return 0;
}
