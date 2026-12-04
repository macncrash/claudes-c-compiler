#!/usr/bin/env python3
"""High-register-pressure mixed-state fuzzer (mini-Csmith): multi-function
programs with 10-argument noinline calls (int/long/float/double/pointer,
forcing stack args and caller-save spills), 12-16 live locals spanning nested
loops, if/else diamonds, switches, array/struct mutations, and mixed integer
and floating-point expressions. Stresses regalloc spilling, LICM, GVN, DSE,
inlining boundaries, and peephole interactions together. UBSan+ASan vetted.

usage: mixfz.py CCC CLANG WORK SEED COUNT   (env OPT, default -O2)
"""
import os
import random
import resource
import subprocess
import sys
import tempfile

CCC, CLANG, WORK, SEED, COUNT = sys.argv[1], sys.argv[2], sys.argv[3], int(sys.argv[4]), int(sys.argv[5])
OPT = os.environ.get('OPT', '-O2')
GCC = os.environ.get('GCC', '/opt/homebrew/bin/gcc-15')
os.makedirs(WORK, exist_ok=True)
FLAGS = ['-ffp-contract=off']

HDR = r'''#include <stdint.h>
#include <stdio.h>
#include <string.h>
typedef uint64_t U64;
typedef uint32_t U32;
struct St { int32_t a; uint64_t b; double d; float f; int16_t c[4]; };
static U64 H = 1469598103934665603ULL;
static volatile int VZ = 0;
static U32 GA[16];
static double GD[8];
static struct St GS[4];
static void hu(U64 v) { H = (H ^ v) * 1099511628211ULL; }
static void hd(double v) {
    if (v != v) { hu(0x7ff8000000000000ULL); return; }
    if (v == 0.0) v = 0.0;
    U64 bits;
    memcpy(&bits, &v, 8);
    hu(bits);
}
static void hf(float v) {
    if (v != v) { hu(0x7fc00000ULL); return; }
    if (v == 0.0f) v = 0.0f;
    U32 bits;
    memcpy(&bits, &v, 4);
    hu(bits);
}
static inline U32 sdiv32(U32 a, U32 b) { return a / ((b & 63U) + 1U); }
static inline U32 srem32(U32 a, U32 b) { return a % ((b & 63U) + 1U); }
static inline int32_t clamp_i32(U64 x) { return (int32_t)((x & 0xffffU) - 0x8000U); }
static inline double clamp_d(double x) {
    if (x > 1e6 || x < -1e6 || x != x) return 1.25;
    return x;
}
static inline float clamp_f(float x) {
    if (x > 1e4f || x < -1e4f || x != x) return -0.5f;
    return x;
}
'''

U_VARS = ['u0', 'u1', 'u2', 'u3', 'u4', 'u5', 'u6', 'u7']
I_VARS = ['s0', 's1', 's2', 's3']
D_VARS = ['d0', 'd1', 'd2', 'd3']
F_VARS = ['f0', 'f1']


def u_expr(r, depth=0):
    if depth >= 2 or (depth > 0 and r.random() < 0.45):
        return r.choice(U_VARS + ['(U64)(U32)%s' % r.choice(I_VARS),
                                  '(U64)GA[%d]' % r.randrange(16),
                                  '(U64)loc[%d]' % r.randrange(8),
                                  'st->b', '%dULL' % r.randint(1, 99999)])
    c = r.randrange(9)
    a, b = u_expr(r, depth + 1), u_expr(r, depth + 1)
    if c == 0: return '(%s + %s)' % (a, b)
    if c == 1: return '(%s - %s)' % (a, b)
    if c == 2: return '(%s * (%s | 1ULL))' % (a, b)
    if c == 3: return '(%s ^ %s)' % (a, b)
    if c == 4: return '(%s & %s)' % (a, b)
    if c == 5: return '(%s | %s)' % (a, b)
    if c == 6: return '(%s >> (%s & 31U))' % (a, b)
    if c == 7: return '(%s << (%s & 15U))' % (a, b)
    return '(U64)sdiv32((U32)%s, (U32)%s)' % (a, b)


def d_expr(r):
    a, b, c = r.choice(D_VARS), r.choice(D_VARS + ['st->d', 'GD[%d]' % r.randrange(8)]), r.choice(D_VARS)
    k = r.randrange(5)
    if k == 0: return 'clamp_d(%s + %s * 0.25)' % (a, b)
    if k == 1: return 'clamp_d(%s - %s * 0.5)' % (a, b)
    if k == 2: return 'clamp_d((%s * 0.5) + (%s * 0.125) - %s * 0.0625)' % (a, b, c)
    if k == 3: return 'clamp_d((%s & 1U) ? (%s + 1.5) : (%s - 0.75))' % (r.choice(U_VARS), a, b)
    return 'clamp_d(%s + (double)%s * 0.015625)' % (a, r.choice(I_VARS))


def f_expr(r):
    a, b = r.choice(F_VARS), r.choice(F_VARS + ['st->f'])
    k = r.randrange(4)
    if k == 0: return 'clamp_f(%s + %s * 0.5f)' % (a, b)
    if k == 1: return 'clamp_f(%s - %s * 0.25f + 0.125f)' % (a, b)
    if k == 2: return 'clamp_f((%s & 2U) ? -%s : (%s + 0.5f))' % (r.choice(U_VARS), a, b)
    return 'clamp_f(%s * 0.75f + (float)%s * 0.0625f)' % (a, r.choice(I_VARS))


def emit_stmt(r, ind, can_call):
    c = r.randrange(12)
    if c < 4:
        v = r.choice(U_VARS)
        op = r.choice(['=', '+=', '-=', '^='])
        return '%s%s %s %s;' % (ind, v, op, u_expr(r))
    if c < 6:
        v = r.choice(I_VARS)
        return '%s%s = clamp_i32(%s);' % (ind, v, u_expr(r, 1))
    if c < 8:
        v = r.choice(D_VARS)
        return '%s%s = %s;' % (ind, v, d_expr(r))
    if c == 8:
        v = r.choice(F_VARS)
        return '%s%s = %s;' % (ind, v, f_expr(r))
    if c == 9:
        idx = '(%s & 7U)' % r.choice(U_VARS)
        return '%sloc[%s] ^= (U32)%s; GA[(%s & 15U)] += loc[%s];' % (ind, idx, u_expr(r, 1), r.choice(U_VARS), idx)
    if c == 10:
        return ('%sst->a = clamp_i32(st->b ^ %s); st->b += %s; st->d = %s; st->f = %s; st->c[%s & 3U] = (int16_t)%s;'
                % (ind, r.choice(U_VARS), r.choice(U_VARS), d_expr(r), f_expr(r), r.choice(U_VARS), r.choice(I_VARS)))
    if can_call:
        callee = r.choice(can_call)
        dst = r.choice(U_VARS)
        return ('%s%s ^= %s(%s, %s, %s, %s, %s, %s, %s, %s, loc, st);'
                % (ind, dst, callee,
                   r.choice(U_VARS), r.choice(I_VARS), r.choice(U_VARS), r.choice(I_VARS),
                   r.choice(D_VARS), r.choice(F_VARS), r.choice(D_VARS), r.choice(F_VARS)))
    return '%s%s ^= (U64)srem32((U32)%s, (U32)%s);' % (ind, r.choice(U_VARS), r.choice(U_VARS), r.choice(U_VARS))


def gen_fn(r, idx, can_call):
    lines = []
    lines.append('__attribute__((noinline)) static U64 fn%d(U64 p0, int32_t p1, U64 p2, int32_t p3, double p4, float p5, double p6, float p7, U32 *pa, struct St *st) {' % idx)
    # 14 live scalar locals + local array + local struct copy
    lines.append('    U64 u0 = p0 ^ 0x9e3779b97f4a7c15ULL, u1 = p2 + (U64)(U32)p1, u2 = (p0 >> 3) ^ (U64)(U32)p3, u3 = p2 * 3ULL + 7ULL;')
    lines.append('    U64 u4 = (U64)pa[0] + p0, u5 = (U64)pa[3] ^ p2, u6 = st->b + 11ULL, u7 = (U64)(U32)(p1 - p3) ^ st->b;')
    lines.append('    int32_t s0 = clamp_i32(p0), s1 = clamp_i32(p2), s2 = clamp_i32(st->b), s3 = (p1 & 255) - (p3 & 255);')
    lines.append('    double d0 = clamp_d(p4), d1 = clamp_d(p6), d2 = clamp_d(st->d + 0.5), d3 = clamp_d(GD[%d] - p4 * 0.25);' % r.randrange(8))
    lines.append('    float f0 = clamp_f(p5), f1 = clamp_f(p7 + st->f * 0.25f);')
    lines.append('    U32 loc[8]; for (int k = 0; k < 8; k++) loc[k] = pa[k] ^ (U32)(u0 + (U64)k * 13ULL);')
    # Straight-line setup
    for _ in range(r.randint(3, 6)):
        lines.append(emit_stmt(r, '    ', can_call))
    # Bounded outer loop with nested branch/switch/inner loop/call
    trip = r.randint(3, 6)
    lines.append('    int n = %d + (VZ & 1);' % trip)
    lines.append('    for (int i = 0; i < n; i++) {')
    lines.append('        u0 += (U64)i * 17ULL;')
    for _ in range(r.randint(2, 4)):
        lines.append(emit_stmt(r, '        ', can_call))
    # If/else diamond touching different live variables
    lines.append('        if ((%s + (U64)i) & 1ULL) {' % r.choice(U_VARS))
    for _ in range(r.randint(2, 4)):
        lines.append(emit_stmt(r, '            ', can_call))
    lines.append('        } else {')
    for _ in range(r.randint(2, 4)):
        lines.append(emit_stmt(r, '            ', can_call))
    lines.append('        }')
    # Switch with fallthrough and multiple cases
    lines.append('        switch ((int)((%s + (U64)i) & 7ULL)) {' % r.choice(U_VARS))
    for c in range(4):
        lines.append('        case %d:' % c)
        lines.append(emit_stmt(r, '            ', can_call))
        if c != 1:
            lines.append('            break;')
    lines.append('        default:')
    lines.append(emit_stmt(r, '            ', can_call))
    lines.append('            break;')
    lines.append('        }')
    # Short inner loop stressing LICM + regalloc
    lines.append('        for (int j = 0; j < 3; j++) {')
    lines.append('            loc[(i + j) & 7] += (U32)(%s ^ (U64)j);' % r.choice(U_VARS))
    lines.append('            %s = %s;' % (r.choice(D_VARS), d_expr(r)))
    lines.append('            %s ^= %s;' % (r.choice(U_VARS), u_expr(r, 1)))
    lines.append('        }')
    lines.append('    }')
    # Fold EVERY live local into hash & return value so none can die early
    lines.append('    for (int k = 0; k < 8; k++) pa[k] ^= loc[k];')
    lines.append('    hu(u0); hu(u1); hu(u2); hu(u3); hu(u4); hu(u5); hu(u6); hu(u7);')
    lines.append('    hu((U64)(U32)s0); hu((U64)(U32)s1); hu((U64)(U32)s2); hu((U64)(U32)s3);')
    lines.append('    hd(d0); hd(d1); hd(d2); hd(d3); hf(f0); hf(f1);')
    lines.append('    return (u0 ^ u1) + (u2 ^ u3) + (u4 ^ u5) + (u6 ^ u7) + (U64)(U32)(s0 + s1 + s2 + s3) + (U64)loc[n & 7];')
    lines.append('}')
    return '\n'.join(lines)


def program():
    r = random
    out = [HDR]
    out.append(gen_fn(r, 0, []))
    out.append(gen_fn(r, 1, ['fn0']))
    out.append(gen_fn(r, 2, ['fn0', 'fn1']))
    out.append(r'''int main(void) {
    for (int i = 0; i < 16; i++) GA[i] = (U32)(i * 2654435761U + 17U + (U32)VZ);
    for (int i = 0; i < 8; i++) GD[i] = (double)(i - 3) * 0.75 + 0.125;
    for (int i = 0; i < 4; i++) {
        GS[i].a = i * 19 - 7;
        GS[i].b = (U64)(i + 1) * 0x123456789ULL;
        GS[i].d = (double)i * 1.25 - 2.0;
        GS[i].f = (float)i * 0.5f - 1.0f;
        for (int j = 0; j < 4; j++) GS[i].c[j] = (int16_t)(i * 10 + j - 15);
    }
    U32 buf[8] = { 11, 22, 33, 44, 55, 66, 77, 88 };
    for (int round = 0; round < 4; round++) {
        U64 r0 = fn2(GA[round] + 1ULL, GS[round].a, GS[round].b, round * 7 - 5,
                     GD[round], GS[round].f, GD[round + 4], GS[round].f + 0.25f,
                     buf, &GS[round]);
        hu(r0);
        hu((U64)(U32)GS[round].a);
        hu(GS[round].b);
        hd(GS[round].d);
        hf(GS[round].f);
        for (int j = 0; j < 4; j++) hu((U64)(uint16_t)GS[round].c[j]);
        for (int j = 0; j < 8; j++) hu(buf[j]);
        printf("r%d %llu\n", round, (unsigned long long)H);
    }
    for (int i = 0; i < 16; i++) hu(GA[i]);
    printf("end %llu\n", (unsigned long long)H);
    return 0;
}
''')
    return '\n'.join(out) + '\n'


CAP = 1 << 20


def _limit():
    resource.setrlimit(resource.RLIMIT_FSIZE, (CAP, CAP))


def run(cmd, timeout=60, cap=False):
    with tempfile.TemporaryFile() as out, tempfile.TemporaryFile() as err:
        try:
            rc = subprocess.run(cmd, stdout=out, stderr=err, timeout=timeout,
                                preexec_fn=_limit if cap else None).returncode
        except subprocess.TimeoutExpired:
            return -1, '', 'timeout'
        out.seek(0)
        err.seek(0)
        return rc, out.read().decode('utf-8', 'replace'), err.read().decode('utf-8', 'replace')


def main():
    bad = skipped = 0
    for it in range(COUNT):
        random.seed(SEED * 100003 + it)
        src = os.path.join(WORK, 'm%d_%d.c' % (SEED, it))
        open(src, 'w').write(program())
        rc, _, err = run([CLANG, '-O0', '-w', '-fsanitize=undefined,address', '-fno-sanitize-recover=all', src, '-o', src + '.ub'] + FLAGS)
        if rc != 0:
            skipped += 1
            print('clang-fail', src, err[:300])
            continue
        rc, _, err = run([src + '.ub'], cap=True)
        os.remove(src + '.ub')
        if rc != 0:
            skipped += 1
            print('ub-skip', src, err[:200])
            continue
        run([CLANG, '-w', OPT, src, '-o', src + '.c.bin'] + FLAGS)
        _, oc, _ = run([src + '.c.bin'], cap=True)
        rcg, _, _ = run([GCC, '-w', OPT, src, '-o', src + '.g.bin'] + FLAGS)
        og = run([src + '.g.bin'], cap=True)[1] if rcg == 0 else None
        rcx, _, errx = run([CCC, '-w', OPT, src, '-o', src + '.x.bin'] + FLAGS)
        if rcx != 0:
            bad += 1
            print('FAIL-BUILD', src, errx[:300])
            continue
        rx, ox, _ = run([src + '.x.bin'], cap=True)
        cl, xl = oc.splitlines(), ox.splitlines()
        gl = og.splitlines() if og is not None else None
        diffs = [(a, xl[k] if k < len(xl) else '<missing rc %d>' % rx) for k, a in enumerate(cl)
                 if (xl[k] if k < len(xl) else None) != a and (gl is None or (k < len(gl) and gl[k] == a))]
        if diffs:
            bad += 1
            with open(src + '.diff', 'w') as fh:
                for a, x in diffs:
                    fh.write('clang %s\nccc   %s\n' % (a, x))
            print('DIFF', src, len(diffs))
        for e in ('.c.bin', '.g.bin', '.x.bin'):
            try:
                os.remove(src + e)
            except OSError:
                pass
        if not diffs:
            os.remove(src)
    print('done %d bad %d skipped %d' % (COUNT, bad, skipped))


if __name__ == '__main__':
    main()
