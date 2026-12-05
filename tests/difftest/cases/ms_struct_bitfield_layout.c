/* Regression test for __attribute__((ms_struct)), __attribute__((gcc_struct)),
 * and #pragma ms_struct on/off/reset bitfield layout rules.
 */
#include <stddef.h>
#include <stdio.h>

#define MS __attribute__((__ms_struct__))

struct Ms1 {
    char a;
    short b : 13;
} MS;

struct Ms2 {
    unsigned short a : 3;
    unsigned short b : 9;
    unsigned int : 0;
    unsigned char c : 7;
} MS;

struct Ms3 {
    char a;
    int : 0;   /* ignored: prior field is not a bitfield */
    char b;
    char c;
} MS;

struct Ms4 {
    char a : 8;
    char : 0;
    int : 0;   /* ignored: prior field is a zero-width bitfield */
    char b;
    char c;
} MS;

#pragma ms_struct on
struct PragmaMs {
    char foo : 4;
    short : 0;
    char bar;
};
#pragma ms_struct off

struct AfterOff {
    unsigned short a : 12;
    int b : 1;
    unsigned short c : 6;
};

#pragma pack(8)
struct PackMs {
    short d;
    unsigned short a : 3;
    unsigned short b : 9;
    unsigned char c : 7;
} MS;
#pragma pack()

int main(void) {
    struct Ms1 s1 = { 12, -500 };
    struct Ms2 s2 = { 5, 300, 99 };
    struct Ms3 s3 = { 1, 2, 3 };
    struct Ms4 s4 = { 4, 5, 6 };
    struct PragmaMs pm = { 7, 19 };
    struct PackMs pk = { 10, 3, 200, 77 };

    printf("sizes %zu %zu %zu %zu %zu %zu %zu\n",
           sizeof(struct Ms1), sizeof(struct Ms2), sizeof(struct Ms3),
           sizeof(struct Ms4), sizeof(struct PragmaMs),
           sizeof(struct AfterOff), sizeof(struct PackMs));
    printf("offs %zu %zu %zu\n",
           offsetof(struct Ms3, c), offsetof(struct Ms4, c),
           offsetof(struct PragmaMs, bar));
    printf("vals %d %d %u %u %u %d %d %d %d %d %d %d %d %d %u %u %u\n",
           s1.a, s1.b, s2.a, s2.b, s2.c,
           s3.a, s3.b, s3.c, s4.a, s4.b, s4.c,
           pm.foo, pm.bar, pk.d, pk.a, pk.b, pk.c);
    return 0;
}
