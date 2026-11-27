"""Idiom fuzzer: the source shapes instruction selection and peepholes turn
into single instructions, nested in each other and run over edge values of
every integer width. Rotates by constants and by masked variable amounts,
bit-field extracts and inserts written as masks and shifts (ubfx, sbfx,
ubfiz, bfi, extr), conditional selects of a value, its increment, its
complement and its negation (csel, csinc, csinv, csneg, cset, csetm),
compare chains with && and || (ccmp, ccmn, against negative constants),
min, max, abs, three-way compares, multiply-add and -subtract, widening
and high-half multiplies, and-not, or-not and xor-not, shifted and
extended operands, tests of a mask, division and remainder by constants,
and multiplies by constants.

Arithmetic is done in unsigned types and converted back, shift amounts
stay in range and no division can trap, so nothing is undefined
(IDFZ_UBSAN=1 checks). Each function runs over a table of edge values read
at run time, and some are also called with constant arguments so that
inlining folds them. clang is the oracle; lines where gcc disagrees are
dropped.

usage: idfz.py CCC CLANG WORK SEED COUNT   (env OPT, default -O2)
"""
import os, random, resource, subprocess, sys, tempfile

CCC, CLANG, WORK, SEED, COUNT = sys.argv[1], sys.argv[2], sys.argv[3], int(sys.argv[4]), int(sys.argv[5])
OPT = os.environ.get('OPT', '-O2')
GCC = os.environ.get('GCC', '/opt/homebrew/bin/gcc-15')
os.makedirs(WORK, exist_ok=True)

# name: (width, signed, unsigned name, signed name)
TYPES = {
    'signed char': (8, True, 'unsigned char', 'signed char'),
    'unsigned char': (8, False, 'unsigned char', 'signed char'),
    'short': (16, True, 'unsigned short', 'short'),
    'unsigned short': (16, False, 'unsigned short', 'short'),
    'int': (32, True, 'unsigned', 'int'),
    'unsigned': (32, False, 'unsigned', 'int'),
    'long': (64, True, 'unsigned long', 'long'),
    'unsigned long': (64, False, 'unsigned long', 'long'),
}
WIDE = ['int', 'unsigned', 'long', 'unsigned long']

HDR = r'''#include <stdio.h>
static unsigned long long H;
static void mix(unsigned long long v) { H = (H ^ v) * 1099511628211ULL; }
static volatile unsigned long long EV[] = {
    0, 1, 2, 3, 7, 0x7f, 0x80, 0xff, 0x100, 0x7fff, 0x8000, 0xffff, 0x12345678,
    0x7fffffff, 0x80000000, 0xffffffff, 0x100000000ULL, 0x7fffffffffffffffULL,
    0x8000000000000000ULL, 0xffffffffffffffffULL, 0xfffffffffffffffeULL,
    0xffffffff80000000ULL, 0xffffffffffff8000ULL, 0xffffffffffffff80ULL,
    0x5555555555555555ULL, 0xaaaaaaaaaaaaaaaaULL, 0x0123456789abcdefULL,
    0xfedcba9876543210ULL, 0x00000000deadbeefULL, 0xffffffffffffff9cULL, 100, 63, 64, 31, 32 };
#define NEV (int)(sizeof EV / sizeof EV[0])
static volatile int EN[] = { 0, 1, 5, 7, 8, 15, 16, 31, 32, 33, 63, 64, -1, -8, -31, -2147483647 - 1, 2147483647 };
#define NEN (int)(sizeof EN / sizeof EN[0])
'''


def uconst(v, w):
    v &= (1 << w) - 1
    return '0x%xUL' % v if w == 64 else '0x%xu' % v


class Gen:
    def __init__(self, t):
        self.t = t
        self.w, self.signed, self.u, self.s = TYPES[t]
        # bit operations of narrow types happen in unsigned int, so no
        # promoted int shift can overflow
        self.wt = self.u if self.w >= 32 else 'unsigned'

    def leaf(self):
        r = random.random()
        if r < 0.75:
            return random.choice(['x', 'y', 'z'])
        if r < 0.85:
            return '(%s)n' % self.t
        return '(%s)%s' % (self.t, uconst(random.choice([0, 1, 2, 0x7f, 0x80, 0xff, 0x8000, 1 << (self.w - 1),
                                                          (1 << self.w) - 1, random.getrandbits(self.w)]), 64))

    def W(self, e):
        """e at the unsigned work type."""
        return '(%s)(%s)' % (self.wt, e)

    def S(self, e):
        return '(%s)(%s)' % (self.s, e)

    def T(self, e):
        return '(%s)(%s)' % (self.t, e)

    def mask(self, bits):
        return uconst((1 << bits) - 1, max(self.w, 32))

    def cond(self, d):
        a, b = self.e(d + 1), self.e(d + 1)
        c = random.randrange(9)
        if c == 0:
            r = '%s %s %s' % (self.S(a), random.choice(['<', '<=', '>', '>=']), self.S(b))
        elif c == 1:
            r = '%s %s %s' % (self.W(a), random.choice(['<', '<=', '>', '>=']), self.W(b))
        elif c == 2:
            r = '%s %s %s' % (a, random.choice(['==', '!=']), b)
        elif c == 3:
            # a negative constant: cmn
            r = '%s %s %d' % (self.S(a), random.choice(['==', '!=', '<', '>']), -random.choice([1, 2, 7, 100, 4095, 4096]))
        elif c == 4:
            r = '(%s & %s) %s 0' % (self.W(a), self.mask(random.randint(1, self.w)) if random.random() < 0.5
                                     else uconst(1 << random.randrange(self.w), max(self.w, 32)),
                                     random.choice(['==', '!=']))
        elif c == 5:
            r = '%s %s %d' % (self.S(a), random.choice(['<', '>=']), 0)
        elif c == 6:
            k = random.randint(0, 40)
            r = '%s %s %s' % (a, random.choice(['==', '!=', '<', '>']), self.T(k))
        elif c == 7:
            # compare chains become ccmp/ccmn
            vals = random.sample(range(-3, 20), random.randint(2, 4))
            r = '(' + ' || '.join('%s == %s' % (a, self.T(v)) for v in vals) + ')'
        else:
            r = '%s' % a
        if d < 2 and random.random() < 0.35:
            r = '(%s) %s (%s)' % (r, random.choice(['&&', '||']), self.cond(d + 1))
        return r

    def arm(self, a, b):
        c = random.randrange(8)
        return [a, b, self.T(self.W(a) + ' + 1'), self.T('~' + self.W(a)), self.T('0 - ' + self.W(a)),
                self.T(self.W(b) + ' - 1'), self.T(0), self.leaf()][c]

    def e(self, d=0):
        if d >= 3 or random.random() < 0.2 * d:
            return self.leaf()
        w, W, S, T = self.w, self.W, self.S, self.T
        a, b = self.e(d + 1), self.e(d + 1)
        c = random.randrange(24)
        if c == 0 and w >= 32:
            k = random.randint(1, w - 1)
            return T('(%s << %d) | (%s >> %d)' % (W(a), k, W(a), w - k))
        if c == 1 and w >= 32:
            return T('(%s << (n & %d)) | (%s >> ((0u - (unsigned)n) & %d))' % (W(a), w - 1, W(a), w - 1))
        if c == 2:
            s = random.randrange(w)
            bits = random.randint(1, w - s)
            return T('(%s >> %d) & %s' % (W(a), s, self.mask(bits)))
        if c == 3 and w >= 32:
            s = random.randrange(w)
            bits = random.randint(1, w - s)
            return T('(%s)(%s << %d) >> %d' % (self.s, W(a), w - s - bits, w - bits))
        if c == 4:
            s = random.randrange(w)
            bits = random.randint(1, w - s)
            return T('(%s & %s) << %d' % (W(a), self.mask(bits), s))
        if c == 5:
            s = random.randrange(w)
            bits = random.randint(1, w - s)
            m = self.mask(bits)
            return T('(%s & ~((%s)%s << %d)) | ((%s & %s) << %d)' % (W(b), self.wt, m, s, W(a), m, s))
        if c == 6 and w >= 32:
            k = random.randint(1, w - 1)
            return T('(%s >> %d) | (%s << %d)' % (W(a), k, W(b), w - k))
        if c in (7, 8, 9):
            return '(%s ? %s : %s)' % (self.cond(d), self.arm(a, b), self.arm(b, a))
        if c == 10:
            k = random.randrange(5)
            cd = self.cond(d)
            return [T('(%s) + (%s)' % (cd, self.cond(d))), T('0 - (%s)(%s)' % (self.wt, cd)),
                    T('(%s > %s) - (%s < %s)' % (S(a), S(b), S(a), S(b))),
                    T('%s + (%s)' % (W(a), cd)), T('%s - (%s)' % (W(a), cd))][k]
        if c == 11:
            op = random.choice(['<', '>', '<=', '>='])
            if random.random() < 0.5:
                return '(%s %s %s ? %s : %s)' % (S(a), op, S(b), a, b)
            return '(%s %s %s ? %s : %s)' % (W(a), op, W(b), a, b)
        if c == 12:
            return '(%s < 0 ? %s : %s)' % (S(a), T('0 - ' + W(a)), a)
        if c == 13:
            cc = self.e(d + 1)
            return [T('%s * %s + %s' % (W(a), W(b), W(cc))), T('%s - %s * %s' % (W(cc), W(a), W(b))),
                    T('0 - %s * %s' % (W(a), W(b)))][random.randrange(3)]
        if c == 14 and w == 64:
            cc = self.e(d + 1)
            if random.random() < 0.5:
                return T('(unsigned long)((long)(int)(%s) * (int)(%s)) + (unsigned long)(%s)' % (a, b, cc))
            return T('(unsigned long)(unsigned)(%s) * (unsigned)(%s) + (unsigned long)(%s)' % (a, b, cc))
        if c == 15 and w == 64:
            if random.random() < 0.5:
                return T('((__int128)(long)(%s) * (long)(%s)) >> 64' % (a, b))
            return T('((unsigned __int128)(unsigned long)(%s) * (unsigned long)(%s)) >> 64' % (a, b))
        if c == 16:
            return T('%s %s ~%s' % (W(a), random.choice(['&', '|', '^']), W(b)))
        if c == 17:
            k = random.randrange(w)
            k32 = random.randrange(max(w, 32))
            return [T('%s + (%s << %d)' % (W(a), W(b), k32)), T('%s - (%s >> %d)' % (W(a), W(b), k)),
                    T('%s ^ (%s)(%s >> %d)' % (W(a), self.wt, S(b), k)),
                    T('%s & (%s >> %d)' % (W(a), W(b), k))][random.randrange(4)]
        if c == 18 and w == 64:
            k = random.randrange(5)
            src = random.choice(['int', 'unsigned', 'short', 'unsigned short', 'signed char', 'unsigned char'])
            return T('%s %s ((%s)(%s)(%s) << %d)' % (W(a), random.choice(['+', '-']), self.wt, src, b, k))
        if c in (19, 20):
            div = random.choice([1, 2, 3, 5, 7, 10, 16, 25, 100, 127, 255, 256, 1000, 65535, 65536,
                                 0x7fffffff, 1 << 31, (1 << 32) - 1, 0x100000001, 1 << 62])
            op = random.choice(['/', '%'])
            if div >= (1 << (w - (1 if self.signed else 0))):
                div = random.choice([3, 7, 10])
            if self.signed:
                if w < 32 and random.random() < 0.3:
                    div = -div
                return T('%s %s (%s)%d' % (S(a), op, self.s, div))
            return T('%s %s (%s)%s' % (W(a), op, self.wt, uconst(div, max(w, 32))))
        if c == 21:
            m = random.choice([3, 5, 7, 9, 15, 17, 31, 33, 255, 257, 1023, -3, -7, -9, 0x10001, 0x100000001])
            return T('%s * (%s)%s' % (W(a), self.wt, uconst(m, max(w, 32))))
        if c == 22:
            k = random.randrange(w)
            return T('%s >> %d' % (S(a), k))
        return T('%s %s %s' % (W(a), random.choice(['+', '-', '&', '|', '^']), W(b)))

    def function(self, name):
        inl = random.choice(['__attribute__((noinline)) static', 'static inline', 'static'])
        body = ['%s %s %s(%s x, %s y, %s z, int n) {' % (inl, self.t, name, self.t, self.t, self.t)]
        if random.random() < 0.5:
            body.append('    return %s;' % self.e())
        else:
            body.append('    %s r = %s;' % (self.t, self.e()))
            body.append('    if (%s) r = %s;' % (self.cond(1), self.e(1)))
            if random.random() < 0.5:
                body.append('    else r = %s;' % self.e(1))
            body.append('    return r;')
        body.append('}')
        return '\n'.join(body)


def program():
    fns, calls = [], []
    for f in range(random.randint(3, 7)):
        t = random.choice(list(TYPES) + WIDE)
        g = Gen(t)
        name = 'f%d' % f
        fns.append(g.function(name))
        calls.append('    H = 0;')
        calls.append('    for (int i = 0; i < NEV; i++)')
        calls.append('        for (int j = 0; j < NEV; j += 3)')
        calls.append('            mix((unsigned long long)%s((%s)EV[i], (%s)EV[j], (%s)EV[(i + j) %% NEV], EN[(i * 3 + j) %% NEN]));'
                     % (name, t, t, t))
        for _ in range(random.randint(0, 3)):
            vals = [uconst(random.choice([0, 1, 0x80, 0xffffffff, 0xffffffffffffffff, random.getrandbits(64)]), 64)
                    for _ in range(3)]
            calls.append('    mix((unsigned long long)%s((%s)%s, (%s)%s, (%s)%s, %d));'
                         % (name, t, vals[0], t, vals[1], t, vals[2], random.choice([0, 3, 31, -1, 63])))
        calls.append('    printf("%s %%llu\\n", H);' % name)
    return HDR + '\n'.join(fns) + '\nint main(void) {\n' + '\n'.join(calls) + '\n    return 0;\n}\n'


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
        src = os.path.join(WORK, 'd%d_%d.c' % (SEED, it))
        open(src, 'w').write(program())
        if os.environ.get('IDFZ_UBSAN') == '1':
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


if __name__ == "__main__":
    main()
