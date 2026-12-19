/* Regression test for AArch64 outer-loop NEON vectorization (outer_vectorize)
 * and NEON backend primitives (VecGatherPair4, VecGather4, Splat, Sqrt,
 * by-element fmul/fmla/fmls, alias guards, shared-accumulator rejection,
 * switch preheader).
 *
 * Uses small dyadic inputs whose products and sums fit exactly in f32
 * mantissa bits so clang, gcc, and ccc produce bit-identical hashes
 * regardless of FP_CONTRACT / FMA contraction settings.
 */
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#define MAX_WAVES 32

typedef struct {
    float px, py, pz;
    float nx, ny, nz;
} Vertex;

typedef struct {
    int n;
    int nw;
    int pad;
    float k[MAX_WAVES];
    float amp[MAX_WAVES];
    float q[MAX_WAVES];
    float dx[MAX_WAVES];
    float dz[MAX_WAVES];
    float *coord;
    float *col_cs;
    float *row_cs;
} OceanMini;

static uint32_t fbits(float x) {
    uint32_t u;
    memcpy(&u, &x, 4);
    if ((u & 0x7f800000u) == 0x7f800000u && (u & 0x007fffffu) != 0)
        return 0x7fc00000u; /* canonicalize NaN payload/sign across compilers */
    return u;
}

static uint64_t hash_floats(const float *p, int count) {
    uint64_t h = 1469598103934665603ULL;
    for (int i = 0; i < count; i++) {
        h ^= (uint64_t)fbits(p[i]);
        h *= 1099511628211ULL;
    }
    return h;
}

static uint64_t hash_quantized(const float *p, int count) {
    uint64_t h = 1469598103934665603ULL;
    for (int i = 0; i < count; i++) {
        int32_t q = (int32_t)lrintf(p[i] * 4096.0f);
        h ^= (uint32_t)q;
        h *= 1099511628211ULL;
    }
    return h;
}

__attribute__((noinline))
void ocean_eval_rows(const OceanMini *o, int j0, int j1, Vertex *out) {
    int n = o->n;
    int nw = o->nw;
    for (int j = j0; j < j1; j++) {
        const float *row = &o->row_cs[j * nw * 2];
        float z0 = o->coord[j];
        for (int i = 0; i < n; i++) {
            const float *col = &o->col_cs[i * nw * 2];
            float px = o->coord[i], py = 0.0f, pz = z0;
            float nx = 0.0f, ny = 1.0f, nz = 0.0f;
            for (int w = 0; w < nw; w++) {
                float cc = col[2 * w], cs = col[2 * w + 1];
                float rc = row[2 * w], rs = row[2 * w + 1];
                float c = cc * rc - cs * rs;
                float s = cs * rc + cc * rs;
                float a = o->amp[w];
                float qa = o->q[w] * a;
                float wa = o->k[w] * a;
                float d = o->dx[w], e = o->dz[w];
                px += qa * d * c;
                pz += qa * e * c;
                py += a * s;
                nx -= d * wa * c;
                nz -= e * wa * c;
                ny -= o->q[w] * wa * s;
            }
            float inv = 1.0f / sqrtf(nx * nx + ny * ny + nz * nz);
            Vertex *v = &out[j * n + i];
            v->px = px; v->py = py; v->pz = pz;
            v->nx = nx * inv; v->ny = ny * inv; v->nz = nz * inv;
        }
    }
}

/* Two accumulators sharing an update instruction: must NOT collide in chain_at. */
__attribute__((noinline))
void shared_acc_update(const float *a, const float *b, float *out, int n, int nw) {
    for (int i = 0; i < n; i++) {
        float s1 = a[i], s2 = b[i];
        for (int w = 0; w < nw; w++) {
            float t = s1 + s2;
            s1 = t;
            s2 = t;
        }
        out[2 * i] = s1;
        out[2 * i + 1] = s2;
    }
}

/* Switch preheader before a vectorizable nested loop: must not crash compiler. */
__attribute__((noinline))
void switch_preheader_kernel(int mode, const OceanMini *o, float *out) {
    switch (mode) {
    case 1:
        for (int i = 0; i < o->n; i++) {
            const float *col = &o->col_cs[i * o->nw * 2];
            float px = o->coord[i], py = 0.0f;
            for (int w = 0; w < o->nw; w++) {
                px = col[2 * w] * o->amp[w] + px;
                py += col[2 * w + 1] * o->k[w];
            }
            out[2 * i] = px;
            out[2 * i + 1] = py;
        }
        break;
    default:
        out[0] = -1.0f;
        break;
    }
}

static uint32_t rng_state = 0x12345678u;
static float next_f(void) {
    rng_state = rng_state * 1664525u + 1013904223u;
    int32_t s = (int32_t)((rng_state >> 28) & 15u) - 7;
    return (float)s * 0.25f;
}

int main(void) {
    OceanMini o;
    memset(&o, 0, sizeof(o));
    for (int w = 0; w < MAX_WAVES; w++) {
        o.k[w]   = (float)((w % 4) + 1) * 0.25f;
        o.amp[w] = (float)((w % 3) + 1) * 0.125f;
        o.q[w]   = (float)((w % 3) + 1) * 0.25f;
        o.dx[w]  = (w & 1) ? 0.5f : -0.75f;
        o.dz[w]  = (w & 1) ? 0.75f : 0.5f;
    }

    float coord[32], col_cs[32 * MAX_WAVES * 2], row_cs[8 * MAX_WAVES * 2];
    Vertex out[8 * 32];
    o.coord = coord;
    o.col_cs = col_cs;
    o.row_cs = row_cs;

    uint64_t total_hash = 0;

    /* 1. Sweeps of n (0..17) and nw (0..11) including 0, 1..3 tails, multiples of 4. */
    const int ns[] = { 0, 1, 2, 3, 4, 5, 7, 8, 9, 12, 17 };
    const int nws[] = { 0, 1, 2, 4, 5, 11 };
    for (int ni = 0; ni < 11; ni++) {
        for (int wi = 0; wi < 6; wi++) {
            o.n = ns[ni];
            o.nw = nws[wi];
            for (int i = 0; i < 32; i++) coord[i] = next_f();
            for (int i = 0; i < o.n * o.nw * 2; i++) col_cs[i] = next_f();
            for (int i = 0; i < 2 * o.nw * 2; i++) row_cs[i] = next_f();
            memset(out, 0, sizeof(out));
            ocean_eval_rows(&o, 0, 2, out);
            total_hash ^= hash_floats(&out[0].px, 2 * o.n * 6);
            total_hash = (total_hash << 7) | (total_hash >> 57);
        }
    }

    /* 2. Special IEEE-754 values (-0.0, subnormal, Inf, NaN). */
    o.n = 9;
    o.nw = 4;
    for (int i = 0; i < 9; i++) coord[i] = (i == 0) ? -0.0f : (i == 4 ? 1e-40f : (float)i * 0.25f);
    for (int i = 0; i < 9 * 4 * 2; i++) col_cs[i] = 0.5f;
    for (int i = 0; i < 4 * 2; i++) row_cs[i] = 0.25f;
    col_cs[2 * 4 * 2 + 0] = -0.0f;
    col_cs[5 * 4 * 2 + 1] = INFINITY;
    col_cs[6 * 4 * 2 + 0] = NAN;
    memset(out, 0, sizeof(out));
    ocean_eval_rows(&o, 0, 1, out);
    uint64_t special_hash = hash_floats(&out[0].px, 9 * 6);

    /* 3. Aliasing traps: out overlaps col_cs, row_cs, and coord with varied shifts. */
    float arena[4096];
    uint64_t alias_hash = 0;
    const int shifts[] = { -5, -1, 0, 1, 3, 6, 12, 24 };
    for (int kind = 0; kind < 3; kind++) {
        for (int si = 0; si < 8; si++) {
            for (int k = 0; k < 4096; k++) arena[k] = next_f();
            o.n = 9;
            o.nw = 4;
            o.coord = arena + 100;
            o.col_cs = arena + 300;
            o.row_cs = arena + 900;
            Vertex *aliased_out = (Vertex *)((kind == 0 ? o.col_cs : (kind == 1 ? o.row_cs : o.coord)) + shifts[si]);
            ocean_eval_rows(&o, 0, 2, aliased_out);
            alias_hash ^= hash_quantized(arena, 1400);
            alias_hash = (alias_hash << 5) | (alias_hash >> 59);
        }
    }

    /* 4. Shared accumulator update regression. */
    float a[12], b[12], sout[24];
    for (int i = 0; i < 12; i++) { a[i] = (float)(i + 1) * 0.5f; b[i] = (float)(i + 2) * 0.25f; }
    shared_acc_update(a, b, sout, 12, 5);
    uint64_t shared_hash = hash_floats(sout, 24);

    /* 5. Switch preheader + commuted t + sum. */
    o.n = 9;
    o.nw = 4;
    o.coord = coord;
    o.col_cs = col_cs;
    o.row_cs = row_cs;
    for (int i = 0; i < 9; i++) coord[i] = (float)i * 0.125f;
    for (int i = 0; i < 9 * 4 * 2; i++) col_cs[i] = (float)(i % 7 - 3) * 0.25f;
    memset(sout, 0, sizeof(sout));
    switch_preheader_kernel(1, &o, sout);
    uint64_t sw_hash = hash_floats(sout, 18);

    printf("%016llx %016llx %016llx %016llx %016llx\n",
           (unsigned long long)total_hash,
           (unsigned long long)special_hash,
           (unsigned long long)alias_hash,
           (unsigned long long)shared_hash,
           (unsigned long long)sw_hash);
    return 0;
}
