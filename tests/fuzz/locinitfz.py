#!/usr/bin/env python3
"""Automatic aggregate/union initializer fuzzer (C11, macOS arm64 LP64, char signed).

Local structs, unions and arrays initialized from runtime values: jumping
designators (.c before .a, [3] before [0]), brace elision (including across
array elements and into nested anonymous structs), union-arm switches where a
later smaller or larger arm overwrites an earlier arm in the same initializer,
nested anonymous structs/unions, odd-sized char arrays initialized from string
literals (content length <= N, so the NUL is kept only when it fits), unsigned
bit-fields, and initializers that read earlier locals. Only the active union
arm is hashed. One FNV-1a line.

usage: locinitfz.py CCC CC WORK SEED COUNT   (env OPT, default -O2)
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
typedef unsigned long long UL;
static UL H = 1469598103934665603ULL;
static volatile int VZ = 0;
static void hv(UL v) { H = (H ^ v) * 1099511628211ULL; }
static void hchars(const char *p, unsigned n) {
    while (n--) hv((UL)(unsigned char)*p++);
}
'''

# name, size, kind. Sizes are the C object sizes on LP64 (not padding we read).
SIZED = [
    ('big', 8),
    ('mid', 4),
    ('sh', 2),
    ('tiny', 1),
    ('o1', 1),
    ('o5', 5),
    ('o9', 9),
    ('pr', 8),
]
SCALARISH = ('big', 'mid', 'sh', 'tiny', 'pr')
ODD = (1, 3, 5, 7, 9)


def jpath(bp, name):
    if name is None:
        return bp
    return (bp + '.' + name) if bp else ('.' + name)


def leaves_pos(ty, bp='', in_u=False):
    """Active leaves of a positional/elided init. A union contributes its first arm only."""
    k = ty[0]
    if k in ('sc', 'bf', 'carr'):
        return [(k, ty[1], bp, in_u)]
    if k == 'st':
        out = []
        for name, mty in ty[1]:
            out.extend(leaves_pos(mty, jpath(bp, name), in_u))
        return out
    if k == 'un':
        name, mty = ty[1][0]
        return leaves_pos(mty, jpath(bp, name), True)
    raise SystemExit('bad type')


def hash_one(kind, info, path, obj):
    if kind == 'carr':
        return 'hchars(%s%s, %d);' % (obj, path, info)
    return 'hv((UL)(unsigned long long)(%s%s));' % (obj, path)


def hash_leaves(leaves, obj, replace_union=None):
    lines = []
    plugged = False
    for kind, info, path, in_u in leaves:
        if in_u and replace_union is not None:
            if not plugged:
                lines.extend(replace_union)
                plugged = True
            continue
        lines.append(hash_one(kind, info, path, obj))
    return lines


class Gen:
    def __init__(self):
        self.bases = ['v0', 'v1', '(int)v2']
        self.serial = 0
        self.jod = random.choice(ODD)
        self.jbf = random.randint(1, 16)
        self.qn = random.choice(ODD)
        self.zn = random.choice(ODD)
        self.namen = random.choice(ODD)
        self.nbf = random.randint(1, 12)
        self.sw_bf = random.randint(1, 16)
        self.raw_n = random.choice((3, 5, 7, 9))
        self.el = self._build_el()
        self.el_leaves = leaves_pos(self.el)

    def mark(self):
        self.serial += 1
        return 'hv(%d);' % self.serial

    def iex(self):
        return '(%s + %d)' % (random.choice(self.bases), random.randint(0, 9))

    def slit(self, n, length=None):
        """C11 string literal whose content length (excluding the implicit NUL) is <= n."""
        L = random.randint(0, n) if length is None else length
        alpha = 'abcXYZ01qQ'
        chunks = []
        for _ in range(L):
            r = random.randrange(8)
            if r == 0:
                chunks.append('\\n')
            elif r == 1:
                chunks.append('\\t')
            elif r == 2:
                chunks.append('\\\\')
            else:
                chunks.append(random.choice(alpha))
        return '"' + ''.join(chunks) + '"'

    def add_bases(self, obj, leaves):
        for kind, _info, path, _in_u in leaves:
            if kind == 'carr':
                self.bases.append('(int)(unsigned char)(%s%s[0])' % (obj, path))
            else:
                self.bases.append('(int)(%s%s)' % (obj, path))

    def _build_el(self):
        name_n = random.choice(ODD)
        w_outer = random.randint(1, 12)
        w_inner = random.randint(1, 10)
        self.w_outer = w_outer
        uni = ('un', [
            ('first', ('sc', 'int')),
            ('big', ('sc', 'long long')),
            ('raw', ('carr', self.raw_n)),
            ('tiny', ('sc', 'unsigned char')),
        ])
        block = [(None, uni), ('ibf', ('bf', w_inner))]
        if random.random() < 0.7:
            block.append(('n0', ('sc', 'int')))
        if random.random() < 0.8:
            block.append(('n1', ('sc', 'int')))
        random.shuffle(block)
        members = [
            ('head', ('sc', 'int')),
            (None, ('st', block)),
            ('name', ('carr', name_n)),
            ('bf', ('bf', w_outer)),
        ]
        if random.random() < 0.5:
            members = [members[0], members[1], members[3], members[2]]
        return ('st', members)

    def render_members(self, members, indent):
        return '\n'.join(self.render_one(nm, ty, indent) for nm, ty in members)

    def render_one(self, name, ty, indent):
        ind = '    ' * indent
        k = ty[0]
        if k == 'sc':
            return '%s%s %s;' % (ind, ty[1], name)
        if k == 'bf':
            return '%sunsigned %s : %d;' % (ind, name, ty[1])
        if k == 'carr':
            return '%schar %s[%d];' % (ind, name, ty[1])
        kw = 'struct' if k == 'st' else 'union'
        body = self.render_members(ty[1], indent + 1)
        if name is None:
            return '%s%s {\n%s\n%s};' % (ind, kw, body, ind)
        return '%s%s {\n%s\n%s} %s;' % (ind, kw, body, ind, name)

    def emit(self, ty, allow_brace=True):
        """Positional initializer text. Unions: first arm only. Aggregates may omit inner braces."""
        k = ty[0]
        if k == 'sc':
            return self.iex()
        if k == 'bf':
            mask = (1 << ty[1]) - 1
            return '((unsigned)(%s) & %uu)' % (self.iex(), mask)
        if k == 'carr':
            return self.slit(ty[1])
        if k == 'un':
            return self.emit(ty[1][0][1], False)
        if k == 'st':
            parts = []
            for _name, mty in ty[1]:
                brace = allow_brace and (mty[0] in ('carr', 'st', 'un')) and random.random() < 0.5
                text = self.emit(mty, brace)
                if brace:
                    text = '{ %s }' % text
                parts.append(text)
            return ', '.join(parts)
        raise SystemExit('bad type')

    def pick_pair(self, smaller_winner):
        arms = list(SIZED)
        random.shuffle(arms)
        for d in arms:
            for w in arms:
                if d[0] == w[0]:
                    continue
                if smaller_winner and w[1] < d[1]:
                    return d[0], w[0]
                if (not smaller_winner) and w[1] > d[1]:
                    return d[0], w[0]
        raise SystemExit('no size pair')

    def clauses(self, name, read=None):
        def ex():
            base = self.iex()
            if read is None:
                return base
            return '(%s + %s)' % (read, base)

        if name == 'big':
            return ['.big = (unsigned long long)(%s) + 2ull' % ex()]
        if name == 'mid':
            return ['.mid = (unsigned)(%s)' % ex()]
        if name == 'sh':
            return ['.sh = (unsigned short)((%s) & 65535)' % ex()]
        if name == 'tiny':
            return ['.tiny = (unsigned char)((%s) & 255)' % ex()]
        if name == 'bfw':
            mask = (1 << self.sw_bf) - 1
            return ['.bfw = ((unsigned)(%s) & %uu)' % (ex(), mask)]
        if name in ('o1', 'o5', 'o9'):
            n = {'o1': 1, 'o5': 5, 'o9': 9}[name]
            cs = ['.%s = %s' % (name, self.slit(n))]
            if n > 1 and random.random() < 0.5:
                cs.append(".%s[%d] = '%s'" % (name, random.randrange(n), random.choice('abcd')))
            return cs
        if name == 'pr':
            cs = ['.pr = { (unsigned)(%s), (unsigned)(%s) }' % (ex(), self.iex())]
            if random.random() < 0.5:
                cs.append('.pr.x = (unsigned)(%s)' % self.iex())
            return cs
        raise SystemExit(name)

    def arm_hashes(self, name, obj):
        if name == 'big':
            return ['hv((UL)(unsigned long long)(%s.big));' % obj]
        if name == 'mid':
            return ['hv((UL)(unsigned long long)(%s.mid));' % obj]
        if name == 'sh':
            return ['hv((UL)(unsigned long long)(%s.sh));' % obj]
        if name == 'tiny':
            return ['hv((UL)(unsigned long long)(%s.tiny));' % obj]
        if name == 'bfw':
            return ['hv((UL)(unsigned long long)(%s.bfw));' % obj]
        if name in ('o1', 'o5', 'o9'):
            n = {'o1': 1, 'o5': 5, 'o9': 9}[name]
            return ['hchars(%s.%s, %d);' % (obj, name, n)]
        if name == 'pr':
            return [
                'hv((UL)(unsigned long long)(%s.pr.x));' % obj,
                'hv((UL)(unsigned long long)(%s.pr.y));' % obj,
            ]
        raise SystemExit(name)

    def arm_read(self, obj, name):
        if name in ('o1', 'o5', 'o9'):
            return '(int)(unsigned char)%s.%s[0]' % (obj, name)
        if name == 'pr':
            return '(int)%s.pr.x' % obj
        return '(int)%s.%s' % (obj, name)

    def union_clauses(self, smaller_winner, read=None):
        d, w = self.pick_pair(smaller_winner)
        cs = []
        if random.random() < 0.75:
            cs.extend(self.clauses('bfw'))
        if read is not None and w in SCALARISH:
            cs.extend(self.clauses(d))
            cs.extend(self.clauses(w, read))
        elif read is not None and d in SCALARISH:
            cs.extend(self.clauses(d, read))
            cs.extend(self.clauses(w))
        elif read is not None:
            # Both arms are char arrays: a scalar decoy carries the earlier-object read.
            cs.extend(self.clauses('sh', read))
            cs.extend(self.clauses(d))
            cs.extend(self.clauses(w))
        else:
            cs.extend(self.clauses(d))
            cs.extend(self.clauses(w))
        return cs, w

    def struct_arm(self, inner_small_wins, read=None):
        p_ex = self.iex() if read is None else '(%s + %s)' % (read, self.iex())
        p = '.p = %s' % p_ex
        mask = (1 << self.nbf) - 1
        nbf = '.nbf = ((unsigned)(%s) & %uu)' % (self.iex(), mask)
        q = ['.q = %s' % self.slit(self.qn)]
        if self.qn > 1 and random.random() < 0.5:
            q.append(".q[%d] = '%s'" % (random.randrange(self.qn), random.choice('mnop')))
        tiny = '.inner_tiny = (unsigned char)((%s) & 255)' % self.iex()
        big = '.inner_big = (unsigned long long)(%s) + 4ull' % self.iex()
        # Loser arm first, winner arm last, so the nested union's active member is known.
        inner = [big, tiny] if inner_small_wins else [tiny, big]
        blobs = [('p', [p]), ('nbf', [nbf]), ('q', q), ('in', inner)]
        random.shuffle(blobs)
        out = []
        for _k, cs in blobs:
            out.extend(cs)
        return out

    def nest_stable_hashes(self, obj):
        return [
            'hv((UL)(unsigned long long)(%s.tag));' % obj,
            'hv((UL)(unsigned long long)(%s.r));' % obj,
            'hv((UL)(unsigned long long)(%s.s));' % obj,
            'hchars(%s.name, %d);' % (obj, self.namen),
        ]

    def nest_arm_hashes(self, obj, win, inner_small):
        if win == 'tiny':
            return ['hv((UL)(unsigned long long)(%s.tiny));' % obj]
        if win == 'z':
            return ['hchars(%s.z, %d);' % (obj, self.zn)]
        inner = 'inner_tiny' if inner_small else 'inner_big'
        return [
            'hv((UL)(unsigned long long)(%s.p));' % obj,
            'hv((UL)(unsigned long long)(%s.%s));' % (obj, inner),
            'hv((UL)(unsigned long long)(%s.nbf));' % obj,
            'hchars(%s.q, %d);' % (obj, self.qn),
        ]

    def z_or_tiny(self, win):
        if win == 'tiny':
            return self.clauses('tiny')
        cs = ['.z = %s' % self.slit(self.zn)]
        if self.zn > 1 and random.random() < 0.5:
            cs.append(".z[%d] = '%s'" % (random.randrange(self.zn), random.choice('abc')))
        return cs

    def split_keep(self, items):
        before, after = [], []
        for it in items:
            (before if random.random() < 0.5 else after).append(it)
        return before, after

    def nest_init(self, smaller_winner, forced, inner_small, read=None):
        """forced: exprs for .tag / .r / .s. .s is textually before .tag (backward jump)."""
        if smaller_winner:
            # Anonymous struct arm contains int+long long so it is larger than tiny and z[<=9].
            win = 'z' if random.random() < 0.5 else 'tiny'
            decoy = self.struct_arm(False)
            winner = self.z_or_tiny(win)
            inner_flag = False
        else:
            win = 'struct'
            decoy = self.z_or_tiny('z' if random.random() < 0.5 else 'tiny')
            winner = self.struct_arm(inner_small, read)
            inner_flag = inner_small
        s_ex = forced.get('s', self.iex())
        tag_ex = forced.get('tag', self.iex())
        r_ex = forced.get('r', self.iex())
        front = ['.s = %s' % s_ex, '.name = %s' % self.slit(self.namen)]
        back = ['.tag = %s' % tag_ex, '.r = %s' % r_ex]
        random.shuffle(front)
        random.shuffle(back)
        before, after = self.split_keep(front + back)
        cs = before + decoy + winner + after
        if self.namen > 1 and random.random() < 0.5:
            cs.append(".name[%d] = '%s'" % (random.randrange(self.namen), random.choice('QRST')))
        return cs, win, inner_flag

    def jump_init(self):
        mask = (1 << self.jbf) - 1
        front = [
            '.c = %s' % self.iex(),
            '.s = %s' % self.slit(self.jod),
            '.e = %s' % self.iex(),
            '.bf = ((unsigned)(%s) & %uu)' % (self.iex(), mask),
        ]
        back = [
            '.a = %s' % self.iex(),
            '.b = ((int)(unsigned char)exs[0] + ia[0] + %s)' % self.iex(),
            '.d = ((int)(unsigned char)mxs[0] + ia[1])',
        ]
        random.shuffle(front)
        random.shuffle(back)
        # front holds .c and back holds .a, so .c is a backward jump onto .a.
        cs = front + back
        if random.random() < 0.5:
            cs.append('.a = (%s + 1)' % self.iex())
        if random.random() < 0.5:
            cs.append('.c = (%s + 2)' % self.iex())
        if self.jod > 1 and random.random() < 0.6:
            cs.append(".s[%d] = '%s'" % (random.randrange(self.jod), random.choice('xyz')))
        return cs

    def build(self, it):
        n_exact = random.choice(ODD)
        n_short = random.choice((3, 5, 7, 9))
        n_mix = random.choice(ODD)
        mix_k = random.randrange(n_mix)
        lit_exact = self.slit(n_exact, n_exact)
        lit_short = self.slit(n_short, random.randint(0, n_short - 1))
        lit_mix = self.slit(n_mix)
        mask_j = (1 << self.jbf) - 1

        lines = [HDR]
        lines.append('/* locinitfz seed %d iter %d */' % (SEED, it))
        lines.append('union Sw {')
        lines.append('    unsigned long long big;')
        lines.append('    unsigned mid;')
        lines.append('    unsigned short sh;')
        lines.append('    unsigned char tiny;')
        lines.append('    char o1[1];')
        lines.append('    char o5[5];')
        lines.append('    char o9[9];')
        lines.append('    unsigned bfw : %d;' % self.sw_bf)
        lines.append('    struct { unsigned x; unsigned y; } pr;')
        lines.append('};')
        lines.append('struct Jump {')
        lines.append('    int a;')
        lines.append('    int b;')
        lines.append('    int c;')
        lines.append('    unsigned bf : %d;' % self.jbf)
        lines.append('    char s[%d];' % self.jod)
        lines.append('    struct { int d; int e; };')
        lines.append('};')
        lines.append('struct El {\n%s\n};' % self.render_members(self.el[1], 1))
        lines.append('struct Nest {')
        lines.append('    int tag;')
        lines.append('    union {')
        lines.append('        struct {')
        lines.append('            int p;')
        lines.append('            union { unsigned char inner_tiny; unsigned long long inner_big; };')
        lines.append('            unsigned nbf : %d;' % self.nbf)
        lines.append('            char q[%d];' % self.qn)
        lines.append('        };')
        lines.append('        unsigned long long big;')
        lines.append('        unsigned char tiny;')
        lines.append('        char z[%d];' % self.zn)
        lines.append('    };')
        lines.append('    struct { int r; int s; };')
        lines.append('    char name[%d];' % self.namen)
        lines.append('};')
        lines.append('static void hash_Jump(const struct Jump *p) {')
        lines.append('    hv((UL)(unsigned long long)(p->a));')
        lines.append('    hv((UL)(unsigned long long)(p->b));')
        lines.append('    hv((UL)(unsigned long long)(p->c));')
        lines.append('    hv((UL)(unsigned long long)(p->bf));')
        lines.append('    hchars(p->s, %d);' % self.jod)
        lines.append('    hv((UL)(unsigned long long)(p->d));')
        lines.append('    hv((UL)(unsigned long long)(p->e));')
        lines.append('}')
        lines.append('static void hash_El(const struct El *p) {')
        for h in hash_leaves(self.el_leaves, '(*p)'):
            lines.append('    ' + h)
        lines.append('}')
        lines.append('int main(void) {')
        lines.append('    int v0 = 1 + VZ;')
        lines.append('    int v1 = v0 * 3 + 2;')
        lines.append('    unsigned v2 = (unsigned)v1 + 5u;')
        lines.append('    /* odd char arrays: exact fit drops the NUL; shorter literal keeps it (C11 6.7.9). */')
        lines.append('    char exs[%d] = %s;' % (n_exact, lit_exact))
        lines.append('    char shs[%d] = { %s };' % (n_short, lit_short))
        lines.append("    char mxs[%d] = { [%d] = 'Q', [0] = 'a', [%d] = 'R' };" % (n_mix, mix_k, mix_k))
        lines.append('    int v3 = (int)(unsigned char)exs[0] + (int)(unsigned char)shs[%d] + (int)(unsigned char)mxs[%d] + v0;' % (n_short - 1, mix_k))
        self.bases.append('v3')
        self.bases.append('(int)(unsigned char)exs[0]')
        self.bases.append('(int)(unsigned char)shs[%d]' % (n_short - 1))
        self.bases.append('(int)(unsigned char)mxs[%d]' % mix_k)

        lines.append('    %s' % self.mark())
        lines.append('    hchars(exs, %d);' % n_exact)
        lines.append('    hchars(shs, %d);' % n_short)
        lines.append('    hchars(mxs, %d);' % n_mix)

        lines.append('    /* jumping index designators; omitted elements are zero. */')
        lines.append('    int ia[5] = { [3] = %s, [1] = %s, [0] = (v0 + v3), [3] = %s };' % (self.iex(), self.iex(), self.iex()))
        lines.append('    int ib[3] = { ia[3], [2] = (ia[0] + v1), [0] = (ia[1] + v0) };')
        lines.append('    %s' % self.mark())
        for i in range(5):
            lines.append('    hv((UL)(unsigned long long)ia[%d]);' % i)
        for i in range(3):
            lines.append('    hv((UL)(unsigned long long)ib[%d]);' % i)
        self.bases.extend(['ia[0]', 'ia[1]', 'ia[3]', 'ib[0]', 'ib[2]'])

        cs, w = self.union_clauses(True)
        lines.append('    /* union: a smaller arm overwrites a larger arm. */')
        lines.append('    union Sw u_small = { %s };' % ', '.join(cs))
        lines.append('    %s' % self.mark())
        for h in self.arm_hashes(w, 'u_small'):
            lines.append('    ' + h)
        self.bases.append(self.arm_read('u_small', w))

        cs, w = self.union_clauses(False)
        self.u_large = w
        lines.append('    /* union: a larger arm overwrites a smaller arm. */')
        lines.append('    union Sw u_large = { %s };' % ', '.join(cs))
        lines.append('    %s' % self.mark())
        for h in self.arm_hashes(w, 'u_large'):
            lines.append('    ' + h)
        self.bases.append(self.arm_read('u_large', w))

        lines.append('    /* .c then .a is a backward jump; a later designator wins. */')
        lines.append('    struct Jump j = { %s };' % ', '.join(self.jump_init()))
        lines.append('    %s' % self.mark())
        lines.append('    hash_Jump(&j);')
        for f in ('a', 'b', 'c', 'd', 'e'):
            self.bases.append('j.%s' % f)
        self.bases.append('(int)j.bf')
        self.bases.append('(int)(unsigned char)j.s[0]')

        lines.append('    /* brace elision: string sits between scalars and the anonymous {d, e}. */')
        lines.append('    struct Jump jpos = { j.a, v0, (j.c + 1), ((unsigned)(j.bf + v0) & %uu), %s, j.d, (j.e + v1) };' % (mask_j, self.slit(self.jod)))
        lines.append('    %s' % self.mark())
        lines.append('    hash_Jump(&jpos);')
        self.bases.append('jpos.a')
        self.bases.append('jpos.d')
        self.bases.append('(int)jpos.bf')

        lines.append('    /* full brace elision into the nested anonymous struct/union (first arm only). */')
        lines.append('    struct El e = { %s };' % self.emit(self.el))
        lines.append('    %s' % self.mark())
        lines.append('    hash_El(&e);')
        self.add_bases('e', self.el_leaves)

        raw_hash = ['hchars(em.raw, %d);' % self.raw_n]
        lines.append('    /* elision, then tiny overwrites first, then raw (larger) overwrites tiny; .head jumps back. */')
        em_cs = [self.emit(self.el)]
        em_cs.extend(self.clauses('tiny'))
        em_cs.append('.raw = %s' % self.slit(self.raw_n))
        if self.raw_n > 1 and random.random() < 0.5:
            em_cs.append(".raw[%d] = '%s'" % (random.randrange(self.raw_n), random.choice('abcd')))
        em_cs.append('.bf = ((unsigned)(e.bf + v0) & %uu)' % ((1 << self.w_outer) - 1))
        em_cs.append('.head = (e.head + e.first + v0)')
        lines.append('    struct El em = { %s };' % ', '.join(em_cs))
        lines.append('    %s' % self.mark())
        for h in hash_leaves(self.el_leaves, 'em', raw_hash):
            lines.append('    ' + h)
        safe = [lf for lf in self.el_leaves if not lf[3]]
        self.add_bases('em', safe)
        self.bases.append('(int)(unsigned char)em.raw[0]')

        a0 = self.emit(self.el, False)
        a1 = self.emit(self.el, False)
        lines.append('    /* elision across two array elements, no per-element braces. */')
        lines.append('    struct El arr[2] = { %s, %s };' % (a0, a1))
        lines.append('    %s' % self.mark())
        lines.append('    hash_El(&arr[0]);')
        lines.append('    hash_El(&arr[1]);')
        self.bases.append('arr[0].head')
        self.bases.append('arr[1].head')

        b1 = self.emit(self.el)
        b0 = self.emit(self.el)
        lines.append('    struct El ea[2] = { [1] = { %s }, [0] = { %s, .head = (arr[0].head + ia[0] + v0) } };' % (b1, b0))
        lines.append('    %s' % self.mark())
        lines.append('    hash_El(&ea[0]);')
        lines.append('    hash_El(&ea[1]);')

        cs, win, _inner = self.nest_init(
            True,
            {'tag': '(j.c + (int)(unsigned char)exs[0] + v1)', 'r': self.iex(), 's': self.iex()},
            False,
        )
        lines.append('    /* nested anonymous struct/union; smaller outer arm overwrites the struct arm. */')
        lines.append('    struct Nest nA = { %s };' % ', '.join(cs))
        lines.append('    %s' % self.mark())
        for h in self.nest_arm_hashes('nA', win, False):
            lines.append('    ' + h)
        # stable fields are outside the union; hash them too (tag, r, s, name).
        # nest_arm_hashes is only the arm — stable included below in declaration-ish order.
        # Re-do as tag, arm, r, s, name. The arm lines were just appended; that's fine
        # (checksum order is part of the program). Append the stable fields now.
        for h in self.nest_stable_hashes('nA'):
            lines.append('    ' + h)
        self.bases.append('nA.tag')
        self.bases.append('nA.r')
        self.bases.append('nA.s')
        self.bases.append('(int)(unsigned char)nA.name[0]')
        if win == 'tiny':
            self.bases.append('(int)nA.tiny')
            nA_read = '(int)nA.tiny'
        else:
            self.bases.append('(int)(unsigned char)nA.z[0]')
            nA_read = '(int)(unsigned char)nA.z[0]'

        inner_small = random.random() < 0.5
        cs, win, inner_flag = self.nest_init(
            False,
            {
                'tag': '(nA.tag + 1)',
                'r': '((int)(unsigned char)nA.name[0] + nA.s)',
                's': '(%s + v0)' % nA_read,
            },
            inner_small,
            read='(nA.tag + (int)(unsigned char)nA.name[0])',
        )
        lines.append("    /* larger struct arm overwrites a smaller arm; reads nA's active fields. */")
        lines.append('    struct Nest nB = { %s };' % ', '.join(cs))
        lines.append('    %s' % self.mark())
        for h in self.nest_arm_hashes('nB', win, inner_flag):
            lines.append('    ' + h)
        for h in self.nest_stable_hashes('nB'):
            lines.append('    ' + h)

        old_read = self.arm_read('u_large', self.u_large)
        cs, w = self.union_clauses(random.random() < 0.5, read=old_read)
        lines.append('    /* compound literal re-inits u_large from its previous active arm. */')
        lines.append('    u_large = (union Sw){ %s };' % ', '.join(cs))
        lines.append('    %s' % self.mark())
        for h in self.arm_hashes(w, 'u_large'):
            lines.append('    ' + h)

        lines.append('    /* each iteration re-zeros omitted .e and jumps .c back to .a. */')
        lines.append('    for (int i = 0; i < 3; i++) {')
        lines.append('        j = (struct Jump){')
        lines.append('            .c = (j.a + i + VZ),')
        lines.append('            .s = %s,' % self.slit(self.jod))
        lines.append('            .bf = ((unsigned)((unsigned)j.bf + (unsigned)i) & %uu),' % mask_j)
        lines.append('            .d = ((int)j.bf + i),')
        lines.append('            .b = (j.c + i),')
        lines.append('            .a = (j.b + i),')
        lines.append('            .a = (j.a + i + 1)')
        lines.append('        };')
        lines.append('        %s' % self.mark())
        lines.append('        hash_Jump(&j);')
        lines.append('    }')
        lines.append('    printf("%llu\\n", H);')
        lines.append('    return 0;')
        lines.append('}')
        return '\n'.join(lines) + '\n'


def program(it):
    return Gen().build(it)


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
        src = os.path.join(WORK, 'li%d_%d.c' % (SEED, it))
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
