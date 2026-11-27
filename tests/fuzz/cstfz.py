"""Constant-argument fuzzer: functions with branches, counted loops,
switches and early returns over idfz's idiom expressions, called with
constant arguments, so that inlining, interprocedural constant propagation
and the folding after them evaluate the whole call at compile time, and
called again with the same values read from volatile memory, so that it
runs. The two must agree with each other and with clang: each function
prints one line per argument set, holding the constant call's result and
the run-time call's result.

Arithmetic is done in unsigned types, shifts stay in range and nothing
divides by a variable, so nothing is undefined (CSTFZ_UBSAN=1 checks).
clang is the oracle; lines where gcc disagrees are dropped, but a line
whose two results differ in ccc is always reported.

usage: cstfz.py CCC CLANG WORK SEED COUNT   (env OPT, default -O2)
"""
import os, random, sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import idfz
from idfz import Gen, TYPES, WIDE, uconst, run

CCC, CLANG, WORK, SEED, COUNT = sys.argv[1], sys.argv[2], sys.argv[3], int(sys.argv[4]), int(sys.argv[5])
OPT = os.environ.get('OPT', '-O2')
GCC = os.environ.get('GCC', '/opt/homebrew/bin/gcc-15')
os.makedirs(WORK, exist_ok=True)

HDR = r'''#include <stdio.h>
static volatile unsigned long long VV[4];
#define RT(t, k, c) ((t)(VV[k] = (unsigned long long)(c), VV[k]))
static volatile unsigned long long EV[] = { 0, 1, 2, 7, 0x7f, 0x80, 0xff, 0x100, 0x7fff, 0x8000, 0xffff, 0x10000,
    0x7fffffff, 0x80000000, 0xffffffff, 0x8000000000000000ULL, 0xffffffffffffffffULL, 0xffffffffffff8000ULL };
#define NEV (int)(sizeof EV / sizeof EV[0])
'''


def body(g, depth=0):
    """Statements over r (the result) and x, y, z, n."""
    out = []
    for _ in range(random.randint(1, 4)):
        c = random.randrange(8)
        if c == 0:
            out.append('r = %s;' % g.e(1))
        elif c == 1:
            out.append('r = %s;' % g.T('%s %s %s' % (g.W('r'), random.choice(['+', '^', '-', '|']), g.W(g.e(1)))))
        elif c == 2 and depth < 2:
            out.append('if (%s) {' % g.cond(1))
            out += ['    ' + s for s in body(g, depth + 1)]
            if random.random() < 0.5:
                out.append('} else {')
                out += ['    ' + s for s in body(g, depth + 1)]
            out.append('}')
        elif c == 3 and depth < 2:
            k = random.randint(1, 9)
            out.append('for (int i = 0; i < %d; i++) {' % k)
            out.append('    r = %s;' % g.T('%s * 3u + %s' % (g.W('r'), g.W(g.e(2)))))
            if random.random() < 0.4:
                out.append('    if (%s) break;' % g.cond(2))
            if random.random() < 0.3:
                out.append('    x = %s;' % g.T(g.W('x') + ' + (%s)i' % g.wt))
            out.append('}')
        elif c == 4 and depth < 2:
            sel = g.W(random.choice(['x', 'y', 'z', 'r']))
            out.append('switch ((%s) & 7) {' % sel)
            for v in random.sample(range(8), random.randint(1, 5)):
                out.append('case %d:' % v)
                out += ['    ' + s for s in body(g, depth + 1)]
                if random.random() < 0.7:
                    out.append('    break;')
            out.append('default:')
            out.append('    r = %s;' % g.e(2))
            out.append('}')
        elif c == 5:
            out.append('if (%s) return %s;' % (g.cond(1), g.e(1)))
        elif c == 6:
            out.append('%s = %s;' % (random.choice(['x', 'y', 'z']), g.e(1)))
        else:
            out.append('n = (int)(%s);' % g.T(g.e(1)))
    return out


def function(t, name):
    g = Gen(t)
    inl = random.choice(['static', 'static', 'static inline', '__attribute__((noinline)) static'])
    lines = ['%s %s %s(%s x, %s y, %s z, int n) {' % (inl, t, name, t, t, t), '    %s r = %s;' % (t, g.leaf())]
    lines += ['    ' + s for s in body(g)]
    lines += ['    return r;', '}']
    return '\n'.join(lines)


EDGE = [0, 1, 2, 7, 0x7f, 0x80, 0xff, 0x100, 0x7fff, 0x8000, 0xffff, 0x10000, 0x7fffffff, 0x80000000,
        0xffffffff, 0x100000000, 0x7fffffffffffffff, 0x8000000000000000, 0xffffffffffffffff,
        0xfffffffffffffffe, 0xffffffffffffff80, 0xffffffffffff8000]


def program():
    fns, calls = [], []
    for f in range(random.randint(3, 6)):
        t = random.choice(list(TYPES) + WIDE)
        name = 'f%d' % f
        fns.append(function(t, name))
        # A run-time loop first: with it, a later constant call is inlined
        # but not folded before the CFG simplifier sees it (231433d7).
        if random.random() < 0.7:
            calls.append('    { unsigned long long h = 0; for (int i = 0; i < NEV; i++) h = h * 31 + (unsigned long long)%s((%s)EV[i], (%s)EV[(i * 5 + 1) %% NEV], (%s)EV[(i + 7) %% NEV], (int)EV[(i * 3) %% NEV]); printf("%s loop %%llu %%llu\\n", h, h); }' % (name, t, t, t, name))
        for _ in range(random.randint(2, 6)):
            a = [uconst(random.choice(EDGE + [random.getrandbits(64)]), 64) for _ in range(3)]
            n = random.choice([0, 1, 3, 7, 8, 31, 32, 63, -1, -8, 100])
            const = '%s((%s)%s, (%s)%s, (%s)%s, %d)' % (name, t, a[0], t, a[1], t, a[2], n)
            rt = '%s(RT(%s, 0, %s), RT(%s, 1, %s), RT(%s, 2, %s), RT(int, 3, %d))' % (name, t, a[0], t, a[1], t, a[2], n)
            calls.append('    printf("%s %%llu %%llu\\n", (unsigned long long)%s, (unsigned long long)%s);' % (name, const, rt))
    return HDR + '\n'.join(fns) + '\nint main(void) {\n' + '\n'.join(calls) + '\n    return 0;\n}\n'


def main():
    bad = skipped = 0
    for it in range(COUNT):
        random.seed(SEED * 100003 + it)
        src = os.path.join(WORK, 'k%d_%d.c' % (SEED, it))
        open(src, 'w').write(program())
        if os.environ.get('CSTFZ_UBSAN') == '1':
            rc, _, err = run([CLANG, '-O0', '-w', '-fsanitize=undefined', '-fno-sanitize-recover=all', src, '-o', src + '.ub'])
            rc2, _, err2 = run([src + '.ub'], timeout=20, cap=True) if rc == 0 else (rc, '', err)
            os.path.exists(src + '.ub') and os.remove(src + '.ub')
            if rc2 != 0:
                skipped += 1
                print('ub-skip', src, err2[:300])
                continue
        rc, _, err = run([CLANG, '-w', OPT, src, '-o', src + '.c.bin'])
        if rc != 0:
            skipped += 1
            print('clang-fail', src, err[:300])
            continue
        rcc, oc, _ = run([src + '.c.bin'], timeout=20, cap=True)
        if rcc != 0:
            skipped += 1
            print('clang-run-fail', src, rcc)
            continue
        rcg, _, _ = run([GCC, '-w', OPT, src, '-o', src + '.g.bin'])
        og = run([src + '.g.bin'], timeout=20, cap=True)[1] if rcg == 0 else None
        rcx, _, errx = run([CCC, '-w', OPT, src, '-o', src + '.x.bin'])
        if rcx != 0:
            bad += 1
            print('FAIL-BUILD', src, errx[:300])
            continue
        rx, ox, _ = run([src + '.x.bin'], timeout=20, cap=True)
        cl, xl = oc.splitlines(), ox.splitlines()
        gl = og.splitlines() if og is not None else None
        diffs = []
        for k, a in enumerate(cl):
            x = xl[k] if k < len(xl) else '<missing rc %d>' % rx
            parts = x.split()
            self_bad = len(parts) == 3 and parts[1] != parts[2]
            if self_bad or (x != a and (gl is None or (k < len(gl) and gl[k] == a))):
                diffs.append((a, x))
        if diffs:
            bad += 1
            with open(src + '.diff', 'w') as fh:
                for a, x in diffs:
                    fh.write('clang %s\nccc   %s\n' % (a, x))
            print('DIFF', src, len(diffs))
        for e in ('.c.bin', '.g.bin', '.x.bin'):
            try: os.remove(src + e)
            except OSError: pass
        if not diffs:
            os.remove(src)
    print('done %d bad %d skipped %d' % (COUNT, bad, skipped))


if __name__ == '__main__':
    main()
