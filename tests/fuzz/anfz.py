#!/usr/bin/env python3
"""Anonymous structs/unions and flexible array member fuzzer: 1-3 levels of
nested anonymous struct/union members (including bit-fields and arrays),
offsetof/sizeof checks on promoted members, static and automatic designated
initializers targeting anonymous members (out-of-order, repeated, compound
literals, and re-initialized in loops), value passing/returning through
noinline functions, address-of promoted members, and flexible array members
(with anonymous header fields) allocated on the heap. UBSan+ASan vetted.

usage: anfz.py CCC CLANG WORK SEED COUNT   (env OPT, default -O2)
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

HDR = r'''#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
typedef unsigned long long UL;
static UL H = 1469598103934665603ULL;
static volatile int VZ = 0;
static void hb(const void *p, unsigned n) {
    const unsigned char *c = p;
    while (n--) H = (H ^ *c++) * 1099511628211ULL;
}
static void hv(UL v) { H = (H ^ v) * 1099511628211ULL; }
'''

SCALARS = ['char', 'unsigned char', 'short', 'unsigned short', 'int', 'unsigned', 'long long', 'float', 'double']
FAM_ELEMS = ['char', 'short', 'int', 'long long', 'double']


def cval(ty, runtime=False):
    if ty in ('float', 'double'):
        v = random.choice(['0.5', '-1.25', '3.0', '7.5', '-2.25', '0.0', '12.5'])
        if runtime and random.random() < 0.5:
            return '(%s)(%s + VZ)' % (ty, v)
        return v + ('f' if ty == 'float' else '')
    v = random.randint(-90, 90) if not ty.startswith('unsigned') else random.randint(0, 200)
    if runtime and random.random() < 0.6:
        return '(%s)(%d + VZ)' % (ty, v)
    return '(%s)%d' % (ty, v)


class AnonStruct:
    """A struct containing normal fields, anonymous structs, and anonymous unions."""
    def __init__(self, k):
        self.k = k
        self.name = 'struct S%d' % k
        self.lines = []
        self.fields = []       # (name, kind, ty, extra) for hashing & init
        self.union_groups = [] # list of lists of (name, ty, full8) for 8-byte anon unions
        self.offset_names = [] # non-bitfield names valid for offsetof
        self.fn = 0
        self._build_members(depth=0, count=random.randint(3, 6))

    def _fresh(self, pfx='f'):
        nm = '%s%d_%d' % (pfx, self.k, self.fn)
        self.fn += 1
        return nm

    def _build_members(self, depth, count):
        ind = '    ' * (depth + 1)
        for _ in range(count):
            c = random.randrange(10)
            if c < 4:
                ty = random.choice(SCALARS)
                nm = self._fresh('s')
                self.lines.append('%s%s %s;' % (ind, ty, nm))
                self.fields.append((nm, 'scalar', ty, None))
                self.offset_names.append(nm)
            elif c == 4:
                ty = random.choice(['char', 'short', 'int'])
                n = random.choice([2, 3, 4])
                nm = self._fresh('a')
                self.lines.append('%s%s %s[%d];' % (ind, ty, nm, n))
                self.fields.append((nm, 'array', ty, n))
                self.offset_names.append(nm)
            elif c == 5:
                ty = random.choice(['unsigned', 'int'])
                w = random.randint(1, 13)
                nm = self._fresh('b')
                self.lines.append('%s%s %s : %d;' % (ind, ty, nm, w))
                self.fields.append((nm, 'bf', ty, w))
            elif c in (6, 7) and depth < 2:
                # Anonymous struct (possibly nested)
                self.lines.append('%sstruct {' % ind)
                self._build_members(depth + 1, random.randint(2, 3))
                self.lines.append('%s};' % ind)
            else:
                # Anonymous union where every arm defines all 8 bytes.
                uq = self._fresh('uq')
                ub = self._fresh('ub')
                ulo = self._fresh('ulo')
                uhi = self._fresh('uhi')
                ud = self._fresh('ud')
                self.lines.append('%sunion {' % ind)
                self.lines.append('%s    unsigned long long %s;' % (ind, uq))
                self.lines.append('%s    unsigned char %s[8];' % (ind, ub))
                self.lines.append('%s    double %s;' % (ind, ud))
                self.lines.append('%s    struct { unsigned %s; unsigned %s; };' % (ind, ulo, uhi))
                self.lines.append('%s};' % ind)
                self.union_groups.append((uq, ub, ud, ulo, uhi))
                self.offset_names.extend([uq, ub, ud, ulo, uhi])

    def decl(self):
        return '%s {\n%s\n};' % (self.name, '\n'.join(self.lines))

    def hasher(self):
        out = ['static void h%d(const %s *p) {' % (self.k, self.name)]
        for nm, kind, ty, extra in self.fields:
            if kind == 'scalar':
                out.append('    { %s v = p->%s; hb(&v, sizeof v); }' % (ty, nm))
            elif kind == 'array':
                out.append('    for (int i = 0; i < %d; i++) { %s v = p->%s[i]; hb(&v, sizeof v); }' % (extra, ty, nm))
            else:
                out.append('    hv((UL)(long long)p->%s);' % nm)
        for uq, ub, ud, ulo, uhi in self.union_groups:
            out.append('    hb(p->%s, 8);' % ub)
        out.append('}')
        return '\n'.join(out)

    def init_expr(self, runtime=False):
        items = []
        for nm, kind, ty, extra in self.fields:
            if random.random() < 0.75:
                if kind == 'scalar':
                    items.append('.%s = %s' % (nm, cval(ty, runtime)))
                elif kind == 'array':
                    if ty == 'char' and random.random() < 0.4:
                        s = 'abcdef'[:random.randint(1, extra)]
                        items.append('.%s = "%s"' % (nm, s))
                    else:
                        k = random.randint(1, extra)
                        if random.random() < 0.5:
                            items.append('.%s = { %s }' % (nm, ', '.join(cval(ty, runtime) for _ in range(k))))
                        else:
                            idx = random.randrange(extra)
                            items.append('.%s[%d] = %s' % (nm, idx, cval(ty, runtime)))
                else:
                    hi = (1 << (extra - 1)) - 1 if ty == 'int' else (1 << extra) - 1
                    v = random.randint(0, max(0, hi))
                    items.append('.%s = %s' % (nm, ('(%d + VZ)' % v) if runtime and random.random() < 0.5 else str(v)))
                # Occasionally override the same designator later.
                if random.random() < 0.2 and kind == 'scalar':
                    items.append('.%s = %s' % (nm, cval(ty, runtime)))
        for uq, ub, ud, ulo, uhi in self.union_groups:
            arm = random.randrange(4)
            if arm == 0:
                val = random.randint(1, (1 << 40))
                items.append('.%s = %s' % (uq, ('(%dULL + (UL)VZ)' % val) if runtime else ('%dULL' % val)))
            elif arm == 1:
                items.append('.%s = { %s }' % (ub, ', '.join(str(random.randint(0, 255)) for _ in range(8))))
            elif arm == 2:
                items.append('.%s = %s' % (ud, cval('double', runtime)))
            else:
                # Set both halves of the anonymous struct inside the anonymous union.
                items.append('.%s = %s' % (ulo, cval('unsigned', runtime)))
                items.append('.%s = %s' % (uhi, cval('unsigned', runtime)))
            # Occasionally override with a different arm (later designator wins).
            if random.random() < 0.25:
                items.append('.%s = %dULL' % (uq, random.randint(0, 1 << 32)))
        if not items:
            return '{ 0 }'
        # Shuffle non-overridden order while keeping override pairs meaningful.
        if random.random() < 0.7:
            random.shuffle(items)
        return '{ %s }' % ', '.join(items)


def program():
    structs = [AnonStruct(k) for k in range(random.randint(2, 4))]
    out = [HDR]
    for s in structs:
        out.append(s.decl())
        out.append(s.hasher())
        out.append('static %s G%d = %s;' % (s.name, s.k, s.init_expr(runtime=False)))
        # noinline pass-by-value & return-by-value helper touching promoted members
        muts = []
        for nm, kind, ty, extra in s.fields[:2]:
            if kind == 'scalar' and ty not in ('float', 'double'):
                muts.append('x.%s = (%s)(x.%s + d);' % (nm, ty, nm))
        for uq, ub, ud, ulo, uhi in s.union_groups[:1]:
            muts.append('x.%s ^= (unsigned)d;' % ulo)
        out.append('__attribute__((noinline)) static %s bounce%d(%s x, int d) { %s return x; }'
                   % (s.name, s.k, s.name, ' '.join(muts)))

    # Flexible array member struct with anonymous struct/union in header
    fam_ty = random.choice(FAM_ELEMS)
    out.append(r'''struct Fam {
    int n;
    union {
        unsigned long long hdr_q;
        struct { unsigned hdr_lo; unsigned hdr_hi; };
    };
    struct {
        char tag;
        short pad_v;
    };
    %s data[];
};
__attribute__((noinline)) static void fill_fam(struct Fam *f, int n) {
    f->n = n;
    f->hdr_lo = (unsigned)(n * 17 + 3);
    f->hdr_hi = (unsigned)(n * 31 + 9);
    f->tag = (char)(n + 65);
    f->pad_v = (short)(n * -3);
    for (int i = 0; i < n; i++) f->data[i] = (%s)(i * 3 - 5 + VZ);
}
static void hash_fam(const struct Fam *f) {
    hv((UL)(unsigned)f->n);
    hv(f->hdr_q);
    hv((UL)(unsigned char)f->tag);
    hv((UL)(unsigned short)f->pad_v);
    for (int i = 0; i < f->n; i++) { %s v = f->data[i]; hb(&v, sizeof v); }
}
''' % (fam_ty, fam_ty, fam_ty))

    body = []
    for s in structs:
        body.append('    hv(sizeof(%s));' % s.name)
        for nm in s.offset_names:
            body.append('    hv(offsetof(%s, %s));' % (s.name, nm))
        body.append('    h%d(&G%d);' % (s.k, s.k))
        # Automatic init + compound literal + pass/return + pointer access
        body.append('    { %s a = %s;' % (s.name, s.init_expr(runtime=True)))
        body.append('      h%d(&a);' % s.k)
        body.append('      %s b = bounce%d(a, 5 + VZ); h%d(&b);' % (s.name, s.k, s.k))
        body.append('      %s c = (%s)%s; h%d(&c);' % (s.name, s.name, s.init_expr(runtime=True), s.k))
        # Take address of promoted non-bitfield member
        if s.offset_names:
            nm = random.choice(s.offset_names)
            body.append('      { const void *ap = &a.%s; hv((UL)((const char *)ap - (const char *)&a)); }' % nm)
        # Re-initialize inside a loop so omitted anonymous members must be re-zeroed
        body.append('      for (int it = 0; it < 3; it++) {')
        body.append('          %s lp = %s;' % (s.name, s.init_expr(runtime=True)))
        body.append('          h%d(&lp);' % s.k)
        body.append('          %s arr[2] = { [1] = %s, [0] = lp };' % (s.name, s.init_expr(runtime=True)))
        body.append('          h%d(&arr[0]); h%d(&arr[1]);' % (s.k, s.k))
        body.append('      }')
        body.append('      printf("s%d %%llu\\n", H); }' % s.k)

    # FAM checks across multiple sizes including 0
    body.append('    hv(sizeof(struct Fam)); hv(offsetof(struct Fam, data)); hv(offsetof(struct Fam, hdr_hi)); hv(offsetof(struct Fam, tag));')
    body.append('    { int ns[4] = {0, 1, 7, 19}; for (int k = 0; k < 4; k++) { int n = ns[k] + VZ; struct Fam *f = calloc(1, sizeof(struct Fam) + (size_t)n * sizeof(%s)); fill_fam(f, n); hash_fam(f); free(f); } printf("fam %%llu\\n", H); }' % fam_ty)

    out.append('int main(void) {')
    out += body
    out.append('    return 0;\n}')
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
        src = os.path.join(WORK, 'a%d_%d.c' % (SEED, it))
        open(src, 'w').write(program())
        rc, _, err = run([CLANG, '-O0', '-w', '-fsanitize=undefined,address', '-fno-sanitize-recover=all', src, '-o', src + '.ub'])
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
        run([CLANG, '-w', OPT, src, '-o', src + '.c.bin'])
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
