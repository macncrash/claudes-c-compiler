#!/usr/bin/env python3
"""Float-compare / const-volatile / unsigned-wrap fuzzer (C11, macOS arm64 LP64).

IEEE-754 float and double compares, short-circuit chains, dominated branches
and repeated compares; file-scope const vs const volatile scalars; unsigned
add/sub/and/~/(+1) feeding compares and selects around 0, INT_MIN, INT_MAX
and UINT_MAX. No signed overflow. One FNV-1a line.

usage: fpcmpfz.py CCC CC WORK SEED COUNT   (env OPT, default -O2)
"""
import os
import random
import resource
import subprocess
import sys
import tempfile

CCC, CC, WORK, SEED, COUNT = sys.argv[1], sys.argv[2], sys.argv[3], int(sys.argv[4]), int(sys.argv[5])
OPT = os.environ.get('OPT', '-O2')
GCC = os.environ.get('GCC', '/opt/homebrew/bin/gcc-15')
os.makedirs(WORK, exist_ok=True)

HDR = r'''#include <stdio.h>
#include <string.h>
#include <limits.h>
typedef unsigned long long UL;
static UL H = 1469598103934665603ULL;
static void hv(UL v) { H = (H ^ v) * 1099511628211ULL; }
static void hf(float f) {
    unsigned u; memcpy(&u, &f, sizeof u);
    if ((u & 0x7fffffffu) > 0x7f800000u) u = 0x7fc00000u;
    hv(u);
}
static void hd(double d) {
    UL u; memcpy(&u, &d, sizeof u);
    if ((u & 0x7fffffffffffffffULL) > 0x7ff0000000000000ULL) u = 0x7ff8000000000000ULL;
    hv(u);
}
static volatile float VF[12];
static volatile double VD[12];
static volatile unsigned VU[8];
static const float CF0 = 0.0f, CFN = -0.0f, CFNAN = __builtin_nanf("");
static const float CFINF = __builtin_inff(), CFSUB = 0x1p-149f, CFNM = 0x1p-126f;
static const volatile float CVF0 = 0.0f, CVFN = -0.0f, CVFNAN = __builtin_nanf("");
static const volatile float CVFINF = __builtin_inff(), CVFSUB = 0x1p-140f;
static const double CD0 = 0.0, CDN = -0.0, CDNAN = __builtin_nan("");
static const double CDINF = __builtin_inf(), CDSUB = 0x1p-1074;
static const volatile double CVD0 = 0.0, CVDN = -0.0, CVDNAN = __builtin_nan("");
static const volatile double CVDINF = -__builtin_inf(), CVDSUB = 0x1p-1050;
static const int CI0 = 0, CIMIN = INT_MIN, CIMAX = INT_MAX;
static const volatile int CVI0 = 0, CVIMIN = INT_MIN, CVIMAX = INT_MAX;
static const unsigned CU0 = 0u, CUMAX = UINT_MAX, CUMIN = 2147483648u;
static const volatile unsigned CVU0 = 0u, CVUMAX = UINT_MAX, CVUMIN = 2147483648u;
static void init(void) {
    float fv[] = {0.0f, -0.0f, 1.0f, -1.0f, 0x1p-149f, -0x1p-140f, 0x1p-126f,
        0x1.fffffep+127f, __builtin_inff(), -__builtin_inff(), __builtin_nanf(""), -3.5f};
    double dv[] = {0.0, -0.0, 1.0, -1.0, 0x1p-1074, -0x1p-1050, 0x1p-1022,
        0x1.fffffffffffffp+1023, __builtin_inf(), -__builtin_inf(), __builtin_nan(""), 2.25};
    unsigned uv[] = {0u, 1u, 0x7fffffffu, 0x80000000u, 0xffffffffu, 0xfffffffeu, 0x80000001u, 42u};
    for (int i = 0; i < 12; i++) { VF[i] = fv[i]; VD[i] = dv[i]; }
    for (int i = 0; i < 8; i++) VU[i] = uv[i];
}
static void sweep(void) {
    hf(CF0); hf(CFN); hf(CFNAN); hf(CFINF); hf(CFSUB); hf(CFNM);
    hf(CVF0); hf(CVFN); hf(CVFNAN); hf(CVFINF); hf(CVFSUB);
    hd(CD0); hd(CDN); hd(CDNAN); hd(CDINF); hd(CDSUB);
    hd(CVD0); hd(CVDN); hd(CVDNAN); hd(CVDINF); hd(CVDSUB);
    hv((unsigned)CI0); hv((unsigned)CIMIN); hv((unsigned)CIMAX);
    hv((unsigned)CVI0); hv((unsigned)CVIMIN); hv((unsigned)CVIMAX);
    hv((UL)(CFN == CVF0)); hv((UL)!(CFNAN == CVFNAN)); hv((UL)(CVDN == CD0));
    hv((UL)__builtin_isunordered(CFNAN, CVF0)); hv((UL)__builtin_isunordered(CDNAN, CVDNAN));
    hv((UL)(CFSUB <= CFNM && CVFSUB != CVF0)); hv((UL)(CVDSUB > CDN)); hv((UL)(CVDINF < CDINF));
    if (!(CFNAN < CF0)) { hv((UL)(CFNAN >= CVF0)); hv((UL)__builtin_isunordered(CFNAN, CVFNAN)); }
    if (CVF0 < CVFINF) { if (CVF0 < CVFINF) hf(CFN); else hv(7); }
    hf((CFNAN != CVF0) ? CFN : CF0); hd((CDNAN != CVD0) ? CDN : CVDN);
    for (int i = 0; i < 12; i++) {
        float a = VF[i], b = VF[11 - i];
        double x = VD[i], y = VD[11 - i];
        int cf = (a < b), cf2 = (a < b), cd = (x >= y), cd2 = (x >= y);
        hv((UL)cf); hv((UL)cf2); hv((UL)cd); hv((UL)cd2);
        hv((UL)(a == a)); hv((UL)(a != a)); hv((UL)(x == x)); hv((UL)(x != x));
        hv((UL)(!(a > CFINF))); hv((UL)(!(x < -CDINF))); hv((UL)(!(b >= CVFINF && b != CVFINF)));
        if (cf) { if (a < b) hf(a); else hv(9); hv((UL)(!__builtin_isunordered(a, b))); }
        else { if (!(a < b)) hf((a == b) ? b : a); else hv(8); hv((UL)__builtin_isunordered(a, b)); }
        if (a == a) hf(cf2 ? a : b); else { hv((UL)(a != a)); hf(CVFNAN); }
        hf((cf && !__builtin_isunordered(a, b)) ? a : ((a <= b) ? b : CFN));
        hv((UL)((a <= CVF0 || a != a) && !(b > CVFINF) || __builtin_isunordered(a, CVFNAN)));
        if (!cd) { hv((UL)(x >= y)); hv((UL)__builtin_isunordered(x, y)); hd((x != y) ? y : CDN); }
        else { if (x >= y) hd(cd2 ? x : y); else hv(6); hv((UL)(!(x < y))); }
        hd(__builtin_isunordered(x, y) ? x : ((x == y) ? CVDN : y));
        hv((UL)((x == CVD0 && y != CVDN) || !(x < CVDSUB) || __builtin_isunordered(x, CDNAN)));
        hv((UL)((double)a == x || __builtin_isunordered((double)b, y)));
    }
    for (int i = 0; i < 8; i++) {
        unsigned a = VU[i], b = VU[(i + 3) & 7];
        unsigned s = a + b, d = a - b, n = a & b, p = a + 1u, q = ~a;
        hv(s); hv(d); hv(n); hv(p); hv(q);
        hv((UL)(s == 0u)); hv((UL)(d == 0u)); hv((UL)(n == 0u)); hv((UL)(p == 0u));
        hv((UL)(((a + 1u) - 1u) == a)); hv((UL)(((b - 1u) + 1u) == b));
        if (s) hv(p); else hv(q);
        if ((d) == 0u) hv(~b); else hv(n);
        if (n) hv(b + 1u); else hv(~b);
        hv(n ? (b + 1u) : ~b); hv((p == 0u) ? q : (a - 1u)); hv(s ? p : (b - 1u));
        if (p) { if (a + 1u) hv(a); else hv(99); } else { if (!(a + 1u)) hv(q); else hv(98); }
        int g = (s <= 2147483647u) ? (int)s : CIMIN;
        hv((unsigned)g);
        hv((unsigned)((d == 0u) ? CVIMIN : ((n) ? CI0 : CVIMAX)));
    }
    unsigned cs = CUMAX + CVU0, ct = CUMIN + CUMIN, cu = CU0 - CVUMAX;
    hv(cs); hv(ct); hv(cu); hv((UL)((cs + 1u) == 0u)); hv((UL)(ct == CU0)); hv((UL)(cu != 0u));
    if (cs + 1u) hv(~CU0); else hv((unsigned)CI0);
    if (ct) hv((unsigned)CIMAX); else hv((unsigned)CIMIN);
    if (~CVUMAX) hv(1); else hv(2);
    if (CUMIN - CVUMIN) hv(3); else hv((unsigned)CVIMAX);
    if ((CU0 & CVUMAX) == 0u) hv((unsigned)CIMIN); else hv((unsigned)CI0);
    int cg = ((CUMAX - CUMAX) <= 2147483647u) ? (int)(CUMAX - CUMAX) : CVIMIN;
    hv((unsigned)cg);
    hv((unsigned)(((CUMIN - 1u) == 0x7fffffffu) ? CIMIN : CVI0));
    hv((UL)((~CU0) == CVUMAX)); hv((UL)((~CVUMAX) == CU0));
}
'''

OPS = ['<', '<=', '>', '>=', '==', '!=']


class Gen:
    def fsrc(self, kind):
        if kind == 'f':
            pool = ['VF[%d]' % random.randrange(12), 'VF[%d]' % random.randrange(12),
                    random.choice(['CF0', 'CFN', 'CFNAN', 'CFINF', 'CFSUB', 'CFNM']),
                    random.choice(['CVF0', 'CVFN', 'CVFNAN', 'CVFINF', 'CVFSUB'])]
        else:
            pool = ['VD[%d]' % random.randrange(12), 'VD[%d]' % random.randrange(12),
                    random.choice(['CD0', 'CDN', 'CDNAN', 'CDINF', 'CDSUB']),
                    random.choice(['CVD0', 'CVDN', 'CVDNAN', 'CVDINF', 'CVDSUB'])]
        return random.choice(pool)

    def usrc(self):
        return random.choice(['VU[%d]' % random.randrange(8), 'VU[%d]' % random.randrange(8),
                              'CU0', 'CUMAX', 'CUMIN', 'CVU0', 'CVUMAX', 'CVUMIN'])

    def atom(self, xs):
        a, b = random.choice(xs), random.choice(xs)
        if random.random() < 0.22:
            return '__builtin_isunordered(%s, %s)' % (a, b)
        return '(%s %s %s)' % (a, random.choice(OPS), b)

    def chain(self, xs, depth):
        e = self.atom(xs)
        if random.random() < 0.35:
            e = '!(%s)' % e
        for _ in range(depth):
            r = self.atom(xs)
            if random.random() < 0.3:
                r = '!(%s)' % r
            e = '(%s %s %s)' % (e, random.choice(['&&', '||']), r)
        return e

    def fp_block(self):
        kind = random.choice(['f', 'd'])
        ty, hfn = ('float', 'hf') if kind == 'f' else ('double', 'hd')
        op, op2 = random.choice(OPS), random.choice(OPS)
        rel, rel2 = '(a %s b)' % op, '(b %s c)' % op2
        sa, sb, sc = self.fsrc(kind), self.fsrc(kind), self.fsrc(kind)
        ch = self.chain(['a', 'b', 'c'], random.randint(1, 3))
        lines = [
            '{',
            '    %s a = %s, b = %s, c = %s;' % (ty, sa, sb, sc),
            '    int c1 = %s, c2 = %s;' % (rel, rel),
            '    hv((UL)c1); hv((UL)c2); hv((UL)(c1 == c2));',
            '    if (c1) {',
            '        if (%s) %s(a); else hv(9);' % (rel, hfn),
            '        hv((UL)(!__builtin_isunordered(a, b)));',
            '    } else {',
            '        if (!%s) %s(b); else hv(8);' % (rel, hfn),
            '        hv((UL)__builtin_isunordered(a, b));',
            '        hv((UL)%s);' % rel,
            '    }',
            '    %s s = c2 ? a : b;' % ty,
            '    %s t = !c1 ? ((%s) ? c : b) : a;' % (ty, ch),
            '    %s u = %s ? a : (%s ? b : c);' % (ty, rel2, rel),
            '    %s(s); %s(t); %s(u);' % (hfn, hfn, hfn),
            '    hv((UL)(c1 == %s));' % rel,
        ]
        if kind == 'f':
            lines.append('    hv((UL)(((double)a) %s %s));' % (random.choice(OPS), random.choice(
                ['CD0', 'CDN', 'CDNAN', 'CDINF', 'CVD0', 'CVDN', 'CVDNAN', 'VD[%d]' % random.randrange(12)])))
        else:
            lines.append('    hv((UL)(a %s (double)%s));' % (random.choice(OPS), random.choice(
                ['CF0', 'CFN', 'CFNAN', 'CFINF', 'CVF0', 'CVFN', 'CVFNAN'])))
        lines.append('}')
        return lines

    def int_block(self):
        expr = random.choice(['a + b', 'a - b', 'a & b', 'a + 1u', '~a', 'b + 1u', '~b', 'a - 1u'])
        arm = random.choice(['CI0', 'CIMIN', 'CIMAX', 'CVI0', 'CVIMIN', 'CVIMAX'])
        arm2 = random.choice(['CI0', 'CIMIN', 'CIMAX', 'CVI0', 'CVIMIN', 'CVIMAX'])
        return [
            '{',
            '    unsigned a = %s, b = %s;' % (self.usrc(), self.usrc()),
            '    unsigned r = %s, p = a + 1u, q = ~b;' % expr,
            '    hv(r); hv(p); hv(q); hv((UL)(r == 0u)); hv((UL)(r != 0u));',
            '    if (r) hv(p); else hv(q);',
            '    if ((r) == 0u) hv(a - 1u); else hv(a & b);',
            '    hv(r ? p : q); hv((r == 0u) ? ~a : (b + 1u));',
            '    int g = (r <= 2147483647u) ? (int)r : %s;' % arm,
            '    hv((unsigned)g);',
            '    hv((unsigned)((p == 0u) ? %s : %s));' % (arm, arm2),
            '}',
        ]


def program(it):
    g = Gen()
    lines = [HDR.rstrip('\n'), 'int main(void) {', '    init();', '    sweep();']
    body = []
    for _ in range(4 + (it & 1)):
        body += g.fp_block()
    for _ in range(3):
        body += g.int_block()
    lines += ['    ' + ln for ln in body]
    lines += ['    printf("%llu\\n", H);', '    return 0;', '}']
    return '\n'.join(lines) + '\n'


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
        src = os.path.join(WORK, 'fp%d_%d.c' % (SEED, it))
        open(src, 'w').write(program(it))
        rc, _, err = run([CC, '-O0', '-w', '-fsanitize=undefined,address', '-fno-sanitize-recover=all', src, '-o', src + '.ub'])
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
        run([CC, '-w', OPT, src, '-o', src + '.c.bin'])
        _, oc, _ = run([src + '.c.bin'], cap=True)
        rcg, _, _ = run([GCC, '-w', OPT, src, '-o', src + '.g.bin'])
        og = run([src + '.g.bin'], cap=True)[1] if rcg == 0 else None
        rcx, _, errx = run([CCC, '-w', OPT, src, '-o', src + '.x.bin'])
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
