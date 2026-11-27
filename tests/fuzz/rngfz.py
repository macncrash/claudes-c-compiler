"""Value range fuzzer: integer values whose range the optimizer can work
out (masks, unsigned shifts, remainders, comparisons and !, ternaries of
constants, min/max, small-type casts, bitfield loads), pushed through
chains of arithmetic and casts between every integer type of up to 64
bits, then switched on, compared with constants, kept in a small-type
variable and tested, and used as an array index. A pass that reads a
cast of a value in a known range as a copy, or a branch on it as a test
of the comparison that produced it, must keep every truncation,
sign change and sign extension that the range does not make redundant.

Inputs come from a volatile table holding each type's limits and random
values, so nothing is constant at compile time. The generator tracks how
large each intermediate value can get and only multiplies or adds where
signed arithmetic cannot overflow; left shifts are done on unsigned
types only. clang is the oracle; lines where gcc disagrees are dropped.

usage: rngfz.py CCC CLANG WORK SEED COUNT   (env OPT, default -O2)
"""
import os, random, resource, subprocess, sys, tempfile

CCC, CLANG, WORK, SEED, COUNT = sys.argv[1], sys.argv[2], sys.argv[3], int(sys.argv[4]), int(sys.argv[5])
OPT = os.environ.get('OPT', '-O2')
GCC = os.environ.get('GCC', '/opt/homebrew/bin/gcc-15')
os.makedirs(WORK, exist_ok=True)

# (C type, bits, signed)
TYPES = [('_Bool', 1, False), ('signed char', 8, True), ('unsigned char', 8, False), ('char', 8, True),
         ('short', 16, True), ('unsigned short', 16, False), ('int', 32, True), ('unsigned', 32, False),
         ('long', 64, True), ('unsigned long', 64, False), ('long long', 64, True),
         ('unsigned long long', 64, False)]
SMALL = [t for t in TYPES if t[1] <= 16]

HDR = r'''#include <stdio.h>
#include <limits.h>
static volatile long long IN[] = { 0, 1, -1, 2, 7, 127, 128, 129, 255, 256, -127, -128, -129, -255, -256,
    32767, 32768, 65535, 65536, -32768, -32769, -65535, INT_MAX, INT_MIN, (long long)UINT_MAX, 4294967296LL,
    LLONG_MAX, LLONG_MIN, 0x7f7f, 0x8080, 0xff00ff, -0x7f7f, 1000003, -1000003, %s };
#define NIN ((int)(sizeof IN / sizeof IN[0]))
static unsigned long long H;
static void mix(long long v) { H = (H ^ (unsigned long long)v) * 1099511628211ULL; }
struct BF { unsigned a : 3; signed b : 5; unsigned c : 9; signed d : 12; unsigned long long e : 33; } bf;
static int A[512];
'''


def tname(t):
    return t[0]


def tmax(t):
    """The largest absolute value a value of type t can have."""
    bits, signed = t[1], t[2]
    if bits == 1:
        return 1
    return (1 << (bits - 1)) if signed else (1 << bits) - 1


class Gen:
    def __init__(self, nparams):
        self.np = nparams

    def param(self):
        return 'p%d' % random.randrange(self.np)

    def leaf(self):
        """(expr, bound, unsigned_wide): a value with a small known range,
        its largest absolute value, and whether its type is an unsigned
        type of at least int's width (arithmetic on it wraps)."""
        p = self.param()
        c = random.randrange(16)
        if c == 0:
            m = random.choice([1, 3, 7, 0xf, 0x7f, 0x80, 0xff, 0x1ff, 0x7fff, 0xffff, 0xfe, 0x3c])
            return '(%s & %d)' % (p, m), m, False
        if c == 1:
            k = random.choice([2, 3, 7, 10, 100, 128, 256, 1000])
            return '(%s %% %d)' % (p, k), k - 1, False  # may be negative
        if c == 2:
            k = random.choice([2, 3, 10, 128, 256])
            return '((unsigned long long)%s %% %du)' % (p, k), k - 1, True
        if c == 3:
            s = random.choice([24, 25, 28, 31])
            return '((unsigned)%s >> %d)' % (p, s), (1 << (32 - s)) - 1, False
        if c == 4:
            s = random.choice([48, 56, 60, 63])
            return '((unsigned long long)%s >> %d)' % (p, s), (1 << (64 - s)) - 1, False
        if c == 5:
            op = random.choice(['<', '<=', '>', '>=', '==', '!='])
            return '(%s %s %s)' % (p, op, random.choice([self.param(), str(random.choice([0, 1, -1, 127, 255, 256]))])), 1, False
        if c == 6:
            return '(!%s)' % p, 1, False
        if c == 7:
            return '(-(%s < %s))' % (p, self.param()), 1, False
        if c == 8:
            return '((%s > 0) - (%s < 0))' % (p, p), 1, False
        if c == 9:
            a, b = random.randint(-300, 300), random.randint(-300, 300)
            return '(%s ? %d : %d)' % (random.choice([p, '(%s & 4)' % p, '(%s < 9)' % p]), a, b), max(abs(a), abs(b)), False
        if c == 10:
            t = random.choice(SMALL)
            return '((%s)%s)' % (tname(t), p), tmax(t), False
        if c == 11:
            f, b = random.choice([('a', 7), ('b', 16), ('c', 511), ('d', 2048)])
            return 'bf.%s' % f, b, False
        if c == 12:
            k = random.choice([0, 10, 100, 255])
            return '(%s < %d ? %s & 0xff : %d)' % (p, k, p, k), 255, False
        if c == 13:
            k = random.choice([0, 1, 50])
            v = '(%s & 0x1ff)' % p
            return '(%s > %d ? %s : %d)' % (v, k, v, k), 511, False
        if c == 14:
            return '((%s & 1) + (%s & 2) + ((%s >> 2) & 1))' % (p, p, p), 4, False
        return '((%s == %s) | (%s & 1))' % (p, self.param(), p), 1, False

    def chain(self):
        """An expression built from a leaf by casts and arithmetic, with a
        bound on its absolute value (None when it is unsigned and wraps)."""
        e, b, uw = self.leaf()
        for _ in range(random.randint(1, 5)):
            c = random.randrange(8)
            if c < 3:
                t = random.choice(TYPES)
                e = '((%s)%s)' % (tname(t), e)
                if t[1] >= 32 and not t[2]:
                    uw, b = True, None
                elif not t[2]:
                    # (unsigned char)-1 is 255: any value may land anywhere.
                    uw, b = False, tmax(t)
                else:
                    uw, b = False, tmax(t) if b is None else min(b, tmax(t))
            elif c == 3:
                k = random.choice([1, 2, 3, 100, 127, 128, 255, 256, -1, -128])
                if uw or (b is not None and b + abs(k) < (1 << 30)):
                    e = '(%s + %d)' % (e, k)
                    b = None if uw else b + abs(k)
            elif c == 4:
                k = random.choice([2, 3, 16, 255, -1, -2])
                if uw or (b is not None and b * abs(k) < (1 << 30)):
                    e = '(%s * %d)' % (e, k)
                    b = None if uw else b * abs(k)
            elif c == 5:
                k = random.choice([1, 0x7f, 0x80, 0xff, 0x100, 0x8000])
                if uw or (b is not None and b < (1 << 30)):
                    e = '(%s ^ %d)' % (e, k)
                    b = None if uw else max(b, 0xffff) * 2
            elif c == 6:
                s = random.choice([1, 4, 7, 8, 15])
                e = '(%s >> %d)' % (e, s)
            else:
                if uw:
                    s = random.choice([1, 7, 8, 24, 31])
                    e = '(%s << %d)' % (e, s)
                else:
                    e = '(%s & %d)' % (e, random.choice([0xff, 0x7f, 1, 0xffff]))
                    b = min(b, 0xffff) if b is not None else 0xffff
        return e

    def use(self, ind):
        e = self.chain()
        c = random.randrange(6)
        if c == 0:
            return ['%smix((long long)(%s));' % (ind, e)]
        if c == 1:
            cases = sorted(set(random.sample([-1, 0, 1, 2, 3, 127, 128, 255, 256, -128, -129, 65535, 65536, -256, 4, 7], random.randint(2, 6))))
            out = ['%sswitch (%s) {' % (ind, e)]
            for k in cases:
                out.append('%scase %d: mix(%d);%s' % (ind, k, k * 7 + 1, random.choice([' break;', ''])))
            out.append('%sdefault: mix(-5); break;' % ind)
            out.append('%s}' % ind)
            return out
        if c == 2:
            k = random.choice([-1, 0, 1, 2, 127, 128, 255, 256, -128])
            op = random.choice(['==', '!=', '<', '>', '<=', '>='])
            return ['%sif ((%s) %s %d) mix(%d); else mix(%d);' % (ind, e, op, k, random.randint(0, 99), random.randint(100, 199))]
        if c == 3:
            t = random.choice(TYPES)
            v = 'v%d' % random.randrange(1 << 30)
            return ['%s{ %s %s = %s;' % (ind, tname(t), v, e),
                    '%s  if (%s) mix(1); else mix(2);' % (ind, v),
                    '%s  if (%s == 1) mix(3);' % (ind, v),
                    '%s  mix((long long)%s); }' % (ind, v)]
        if c == 4:
            return ['%smix(A[(unsigned)(%s) & 511]);' % (ind, e)]
        t = random.choice(SMALL)
        return ['%s{ %s r = %s; mix(r); mix((long long)(unsigned char)r); mix(r < 0); }' % (ind, tname(t), e)]


def program():
    fns = []
    nf = random.randint(2, 4)
    for f in range(nf):
        np = random.randint(1, 3)
        g = Gen(np)
        ptypes = [random.choice(TYPES[1:]) for _ in range(np)]
        sig = ', '.join('%s p%d' % (tname(t), i) for i, t in enumerate(ptypes))
        body = ['__attribute__((noinline)) static void f%d(%s) {' % (f, sig)]
        for _ in range(random.randint(4, 10)):
            body += g.use('    ')
        body.append('}')
        args = ', '.join('(%s)IN[(i + %d) %% NIN]' % (tname(t), 3 * k) for k, t in enumerate(ptypes))
        fns.append(('\n'.join(body), 'f%d(%s);' % (f, args)))
    extra = ', '.join(str(random.randint(-(1 << 40), 1 << 40)) for _ in range(6))
    main = ['int main(void) {',
            '    for (int k = 0; k < 512; k++) A[k] = k * 2654435761u;',
            '    for (int i = 0; i < NIN; i++) {',
            '        bf.a = IN[i]; bf.b = IN[i] >> 3; bf.c = IN[i] >> 5; bf.d = IN[i] >> 7; bf.e = IN[i] >> 9;',
            '        H = 0;']
    for k, (_, call) in enumerate(fns):
        main.append('        %s' % call)
        main.append('        printf("%%d f%d %%llu\\n", i, H);' % k)
    main += ['    }', '    return 0;', '}']
    return HDR % extra + '\n'.join(b for b, _ in fns) + '\n' + '\n'.join(main) + '\n'


CAP = 1 << 20


def _limit():
    resource.setrlimit(resource.RLIMIT_FSIZE, (CAP, CAP))


def run(cmd, timeout=60, cap=False):
    with tempfile.TemporaryFile() as out, tempfile.TemporaryFile() as err:
        try:
            rc = subprocess.run(cmd, stdout=out, stderr=err, timeout=timeout, preexec_fn=_limit if cap else None).returncode
        except subprocess.TimeoutExpired:
            return -1, '', 'timeout'
        out.seek(0)
        err.seek(0)
        return rc, out.read().decode('utf-8', 'replace'), err.read().decode('utf-8', 'replace')


def main():
    bad = skipped = 0
    for it in range(COUNT):
        random.seed(SEED * 100003 + it)
        src = os.path.join(WORK, 'r%d_%d.c' % (SEED, it))
        open(src, 'w').write(program())
        if os.environ.get('RNGFZ_UBSAN') == '1':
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
        diffs = [(a, xl[k] if k < len(xl) else '<missing rc %d>' % rx) for k, a in enumerate(cl)
                 if (xl[k] if k < len(xl) else None) != a and (gl is None or (k < len(gl) and gl[k] == a))]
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


main()
