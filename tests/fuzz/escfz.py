"""Escaped local fuzzer: locals (scalars of every width, struct members,
array elements) whose address a noinline callee keeps, through a global,
an out-parameter or a struct, then read and written both directly and
through the kept pointer, and changed behind the function's back by calls
that write through it. Passes and peepholes that reason about a stack
slot from the code that names it (store forwarding, dead and overwritten
stores, values held in registers across a slot's reloads, scalar
promotion of locals) must see that any load or store through a pointer,
and any call, may touch an escaped slot.

Every access through an alias has the object's own type or is a byte
read through unsigned char, so nothing depends on strict aliasing.
Straight-line runs, loops (counted and with early exits) and branches mix
the accesses; each function returns a hash of what it read. clang is the
oracle; lines where gcc disagrees are dropped.

usage: escfz.py CCC CLANG WORK SEED COUNT   (env OPT, default -O2)
"""
import os, random, resource, subprocess, sys, tempfile

CCC, CLANG, WORK, SEED, COUNT = sys.argv[1], sys.argv[2], sys.argv[3], int(sys.argv[4]), int(sys.argv[5])
OPT = os.environ.get('OPT', '-O2')
GCC = os.environ.get('GCC', '/opt/homebrew/bin/gcc-15')
os.makedirs(WORK, exist_ok=True)

TYPES = ['unsigned char', 'signed char', 'short', 'unsigned short', 'int', 'unsigned', 'long', 'unsigned long']

HDR = r'''#include <stdio.h>
static volatile int VIN[8] = { 3, -7, 100, 1, 0, 255, -1, 40000 };
static unsigned long long H;
static void mix(long long v) { H = (H ^ (unsigned long long)v) * 1099511628211ULL; }
'''


class Obj:
    """A local the function declares: name, C type, how its address
    escapes, and the C expression of the kept pointer."""
    def __init__(self, k, f):
        self.ty = random.choice(TYPES)
        self.kind = random.choice(['scalar', 'scalar', 'member', 'elem'])
        self.name = 'o%d' % k
        self.f, self.k = f, k
        self.via = random.choice(['global', 'out', 'holder'])
        self.idx = random.randrange(4)

    def lvalue(self):
        if self.kind == 'member':
            return '%s.b' % self.name
        if self.kind == 'elem':
            return '%s[%d]' % (self.name, self.idx)
        return self.name

    def decl(self):
        if self.kind == 'member':
            return 'struct { int a; %s b; long c; } %s = { 1, 2, 3 };' % (self.ty, self.name)
        if self.kind == 'elem':
            return '%s %s[4] = { 1, 2, 3, 4 };' % (self.ty, self.name)
        return '%s %s = %d;' % (self.ty, self.name, random.randint(-50, 50))

    def gname(self):
        return 'g%d_%d' % (self.f, self.k)

    def alias(self):
        """The expression of the kept pointer (of type ty *)."""
        if self.via == 'global':
            return self.gname()
        if self.via == 'out':
            return 'a%d' % self.k
        return 'h%d.p' % self.k

    def escape(self):
        addr = '&%s' % self.lvalue()
        if self.via == 'global':
            return ['keep_%s(%s);' % (self.gname(), addr)]
        if self.via == 'out':
            return ['%s *a%d;' % (self.ty, self.k), 'out_%s(&a%d, %s);' % (self.gname(), self.k, addr)]
        return ['struct { %s *p; } h%d;' % (self.ty, self.k), 'hold_%s(&h%d.p, %s);' % (self.gname(), self.k, addr)]

    def helpers(self):
        g = self.gname()
        return ['static %s *%s;' % (self.ty, g),
                '__attribute__((noinline)) static void keep_%s(%s *p) { %s = p; }' % (g, self.ty, g),
                '__attribute__((noinline)) static void out_%s(%s **o, %s *p) { *o = p; %s = p; }' % (g, self.ty, self.ty, g),
                '__attribute__((noinline)) static void hold_%s(%s **o, %s *p) { *o = p; %s = p; }' % (g, self.ty, self.ty, g),
                # Changes the object behind its owner's back.
                '__attribute__((noinline)) static void bump_%s(int d) { *%s = (%s)(*%s + d); }' % (g, g, self.ty, g)]


def val():
    return random.choice([str(random.randint(-300, 300)), 'VIN[%d]' % random.randrange(8), 'i', '(i * 3 - 1)'])


def stmt(objs, depth=0):
    o = random.choice(objs)
    c = random.randrange(12)
    lv, al = o.lvalue(), o.alias()
    if c == 0:
        return ['%s = (%s)(%s);' % (lv, o.ty, val())]
    if c == 1:
        return ['*%s = (%s)(%s);' % (al, o.ty, val())]
    if c == 2:
        return ['mix(%s);' % lv]
    if c == 3:
        return ['mix(*%s);' % al]
    if c == 4:
        return ['mix(*(unsigned char *)%s);' % al]
    if c == 5:
        return ['%s = (%s)(%s + 1);' % (lv, o.ty, lv), 'mix(*%s);' % al]
    if c == 6:
        return ['*%s = (%s)(*%s + %s);' % (al, o.ty, al, val()), 'mix(%s);' % lv]
    if c == 7:
        return ['bump_%s(%d);' % (o.gname(), random.randint(-9, 9)), 'mix(%s);' % lv]
    if c == 8:
        return ['%s = (%s)(%s);' % (lv, o.ty, val()), 'mix(*%s);' % al, '%s = (%s)(%s);' % (lv, o.ty, val())]
    if c == 9 and depth < 2:
        n = random.randint(1, 9)
        body = []
        for _ in range(random.randint(1, 4)):
            body += stmt(objs, depth + 1)
        if random.random() < 0.3:
            body.append('if (*%s == %d) break;' % (al, random.randint(-3, 12)))
        return ['for (int i = 0; i < %d; i++) {' % n] + ['    ' + s for s in body] + ['}']
    if c == 10 and depth < 2:
        then = []
        for _ in range(random.randint(1, 3)):
            then += stmt(objs, depth + 1)
        other = stmt(objs, depth + 1)
        return ['if (VIN[%d] > %d) {' % (random.randrange(8), random.randint(-5, 50))] + ['    ' + s for s in then] + \
               ['} else {'] + ['    ' + s for s in other] + ['}']
    return ['%s = (%s)(%s);' % (lv, o.ty, val()), '*%s = (%s)(*%s ^ %d);' % (al, o.ty, al, random.randint(1, 255)),
            'mix(%s);' % lv]


def program():
    helpers, fns = [], []
    nf = random.randint(2, 4)
    for f in range(nf):
        objs = [Obj(k, f) for k in range(random.randint(1, 3))]
        for o in objs:
            helpers += o.helpers()
        body = ['__attribute__((noinline)) static void f%d(void) {' % f, '    int i = 0;']
        for o in objs:
            body.append('    ' + o.decl())
        for o in objs:
            body += ['    ' + s for s in o.escape()]
        for _ in range(random.randint(4, 12)):
            body += ['    ' + s for s in stmt(objs)]
        for o in objs:
            body.append('    mix(%s); mix(*%s);' % (o.lvalue(), o.alias()))
        body.append('    (void)i;')
        body.append('}')
        fns.append('\n'.join(body))
    main = ['int main(void) {']
    for f in range(nf):
        main += ['    H = 0; f%d(); printf("f%d %%llu\\n", H);' % (f, f)]
    main += ['    return 0;', '}']
    return HDR + '\n'.join(helpers) + '\n' + '\n'.join(fns) + '\n' + '\n'.join(main) + '\n'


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
        src = os.path.join(WORK, 'e%d_%d.c' % (SEED, it))
        open(src, 'w').write(program())
        if os.environ.get('ESCFZ_UBSAN') == '1':
            rc, _, err = run([CLANG, '-O0', '-w', '-fsanitize=undefined,address', '-fno-sanitize-recover=all', src, '-o', src + '.ub'])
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
