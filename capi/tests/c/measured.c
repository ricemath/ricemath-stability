/* C99 tests of the measured _u and _f32_u calls. Usage: measured uncertain_reference.tsv
 * Reference values come from the repository table (made by its generator); none is typed here. */
#include <math.h>
#include <pthread.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "ricemath_stability_uncertain.h"

static void check(int ok, int line, const char *text) {
    if (ok == 0) {
        fprintf(stderr, "line %d: %s\n", line, text);
        exit(1);
    }
}
#define CHECK(c) check((c) ? 1 : 0, __LINE__, #c)

typedef void (*vfn)(void);
typedef struct {
    const char *name;
    int n;
    int nout;
    vfn plain, plain32, u, u32, prop;
} entry;

#define E(nm, n, k) { #nm, n, k, (vfn)rm_stability_##nm, (vfn)rm_stability_##nm##_f32, \
    (vfn)rm_stability_##nm##_u, (vfn)rm_stability_##nm##_f32_u, (vfn)rm_stability_##nm##_propagate }
static const entry TABLE[] = {
    E(k_braced, 2, 1), E(k_sway, 2, 1), E(g_for_k_braced, 2, 1), E(g_for_k_sway, 2, 1),
    E(stability_functions, 1, 2), E(amplification_end_moments, 2, 1),
    E(amplification_fixed_point_load, 1, 1), E(amplification_fixed_uniform_end, 1, 1),
    E(amplification_fixed_uniform_mid, 1, 1), E(amplification_point_load, 1, 1),
    E(amplification_uniform_load, 1, 1), E(deflection_amplification_fixed_point_load, 1, 1),
    E(deflection_amplification_fixed_uniform_load, 1, 1),
    E(deflection_amplification_point_load, 1, 1), E(deflection_amplification_uniform_load, 1, 1),
    E(euler_load, 3, 1), E(euler_load_foundation, 4, 2), E(euler_slenderness, 2, 1),
    E(euler_stress, 2, 1), E(stepped_column_factor, 7, 1), E(johnson_stress, 3, 1),
    E(johnson_transition, 2, 1), E(rankine_stress, 3, 1), E(tangent_modulus, 4, 1),
    E(tangent_modulus_stress, 4, 1), E(ltb_length, 6, 1), E(ltb_moment, 8, 1),
    E(ltb_moment_monosymmetric, 7, 1), E(plate_critical_stress, 5, 1), E(plate_k_biaxial, 2, 2),
    E(plate_k_compression, 1, 2), E(plate_k_compression_clamped, 1, 2),
    E(plate_k_compression_free_edge, 2, 1), E(secant_max_stress, 4, 1),
    E(secant_max_stress_unequal, 5, 1), E(secant_yield_stress, 4, 1),
    E(secant_yield_stress_unequal, 5, 1), E(flexural_torsional_load, 6, 1),
    E(flexural_torsional_symmetric, 3, 1), E(torsional_load, 6, 1)
};
#define COUNT (sizeof TABLE / sizeof TABLE[0])

typedef rm_stability_error_detail *DT;
static int32_t plain_f64(const entry *e, vfn f, const double *v, double *out, DT d) {
    double a[8] = { 0 };
    for (int i = 0; i < e->n; i++) { a[i] = (double)v[i]; }
    switch (e->n * 10 + e->nout) {
    case 11: return ((int32_t (*)(double, double *, DT))f)(a[0], out, d);
    case 12: return ((int32_t (*)(double, double *, double *, DT))f)(a[0], out, out + 1, d);
    case 21: return ((int32_t (*)(double, double, double *, DT))f)(a[0], a[1], out, d);
    case 22: return ((int32_t (*)(double, double, double *, double *, DT))f)(a[0], a[1], out, out + 1, d);
    case 31: return ((int32_t (*)(double, double, double, double *, DT))f)(a[0], a[1], a[2], out, d);
    case 41: return ((int32_t (*)(double, double, double, double, double *, DT))f)(a[0], a[1], a[2], a[3], out, d);
    case 42: return ((int32_t (*)(double, double, double, double, double *, double *, DT))f)(a[0], a[1], a[2], a[3], out,
                                                               out + 1, d);
    case 51: return ((int32_t (*)(double, double, double, double, double, double *, DT))f)(a[0], a[1], a[2], a[3], a[4], out,
                                                             d);
    case 61: return ((int32_t (*)(double, double, double, double, double, double, double *, DT))f)(a[0], a[1], a[2], a[3], a[4],
                                                                a[5], out, d);
    case 71: return ((int32_t (*)(double, double, double, double, double, double, double, double *, DT))f)(a[0], a[1], a[2], a[3], a[4],
                                                                   a[5], a[6], out, d);
    case 81: return ((int32_t (*)(double, double, double, double, double, double, double, double, double *, DT))f)(a[0], a[1], a[2], a[3],
                                                                      a[4], a[5], a[6], a[7],
                                                                      out, d);
    default: break;
    }
    CHECK(0);
    return -1;
}
static int32_t meas_f64(const entry *e, vfn f, const double *v, const double *s, rm_measured_out *o, DT d) {
    rm_measured m[8] = { { 0 } };
    for (int i = 0; i < e->n; i++) { m[i].value = (double)v[i]; m[i].std_dev = (double)s[i]; }
    switch (e->n * 10 + e->nout) {
    case 11: return ((int32_t (*)(rm_measured, rm_measured_out *, DT))f)(m[0], o, d);
    case 12: return ((int32_t (*)(rm_measured, rm_measured_out *, rm_measured_out *, DT))f)(m[0], o, o + 1, d);
    case 21: return ((int32_t (*)(rm_measured, rm_measured, rm_measured_out *, DT))f)(m[0], m[1], o, d);
    case 22: return ((int32_t (*)(rm_measured, rm_measured, rm_measured_out *, rm_measured_out *, DT))f)(m[0], m[1], o, o + 1, d);
    case 31: return ((int32_t (*)(rm_measured, rm_measured, rm_measured, rm_measured_out *, DT))f)(m[0], m[1], m[2], o, d);
    case 41: return ((int32_t (*)(rm_measured, rm_measured, rm_measured, rm_measured, rm_measured_out *, DT))f)(m[0], m[1], m[2], m[3], o, d);
    case 42: return ((int32_t (*)(rm_measured, rm_measured, rm_measured, rm_measured, rm_measured_out *, rm_measured_out *, DT))f)(m[0], m[1], m[2], m[3], o,
                                                                 o + 1, d);
    case 51: return ((int32_t (*)(rm_measured, rm_measured, rm_measured, rm_measured, rm_measured, rm_measured_out *, DT))f)(m[0], m[1], m[2], m[3], m[4], o,
                                                              d);
    case 61: return ((int32_t (*)(rm_measured, rm_measured, rm_measured, rm_measured, rm_measured, rm_measured, rm_measured_out *, DT))f)(m[0], m[1], m[2], m[3], m[4],
                                                                 m[5], o, d);
    case 71: return ((int32_t (*)(rm_measured, rm_measured, rm_measured, rm_measured, rm_measured, rm_measured, rm_measured, rm_measured_out *, DT))f)(m[0], m[1], m[2], m[3],
                                                                    m[4], m[5], m[6], o, d);
    case 81: return ((int32_t (*)(rm_measured, rm_measured, rm_measured, rm_measured, rm_measured, rm_measured, rm_measured, rm_measured, rm_measured_out *, DT))f)(m[0], m[1], m[2], m[3],
                                                                       m[4], m[5], m[6], m[7],
                                                                       o, d);
    default: break;
    }
    CHECK(0);
    return -1;
}

static int32_t plain_f32(const entry *e, vfn f, const double *v, float *out, DT d) {
    float a[8] = { 0 };
    for (int i = 0; i < e->n; i++) { a[i] = (float)v[i]; }
    switch (e->n * 10 + e->nout) {
    case 11: return ((int32_t (*)(float, float *, DT))f)(a[0], out, d);
    case 12: return ((int32_t (*)(float, float *, float *, DT))f)(a[0], out, out + 1, d);
    case 21: return ((int32_t (*)(float, float, float *, DT))f)(a[0], a[1], out, d);
    case 22: return ((int32_t (*)(float, float, float *, float *, DT))f)(a[0], a[1], out, out + 1, d);
    case 31: return ((int32_t (*)(float, float, float, float *, DT))f)(a[0], a[1], a[2], out, d);
    case 41: return ((int32_t (*)(float, float, float, float, float *, DT))f)(a[0], a[1], a[2], a[3], out, d);
    case 42: return ((int32_t (*)(float, float, float, float, float *, float *, DT))f)(a[0], a[1], a[2], a[3], out,
                                                               out + 1, d);
    case 51: return ((int32_t (*)(float, float, float, float, float, float *, DT))f)(a[0], a[1], a[2], a[3], a[4], out,
                                                             d);
    case 61: return ((int32_t (*)(float, float, float, float, float, float, float *, DT))f)(a[0], a[1], a[2], a[3], a[4],
                                                                a[5], out, d);
    case 71: return ((int32_t (*)(float, float, float, float, float, float, float, float *, DT))f)(a[0], a[1], a[2], a[3], a[4],
                                                                   a[5], a[6], out, d);
    case 81: return ((int32_t (*)(float, float, float, float, float, float, float, float, float *, DT))f)(a[0], a[1], a[2], a[3],
                                                                      a[4], a[5], a[6], a[7],
                                                                      out, d);
    default: break;
    }
    CHECK(0);
    return -1;
}
static int32_t meas_f32(const entry *e, vfn f, const double *v, const double *s, rm_measured_out_f32 *o, DT d) {
    rm_measured_f32 m[8] = { { 0 } };
    for (int i = 0; i < e->n; i++) { m[i].value = (float)v[i]; m[i].std_dev = (float)s[i]; }
    switch (e->n * 10 + e->nout) {
    case 11: return ((int32_t (*)(rm_measured_f32, rm_measured_out_f32 *, DT))f)(m[0], o, d);
    case 12: return ((int32_t (*)(rm_measured_f32, rm_measured_out_f32 *, rm_measured_out_f32 *, DT))f)(m[0], o, o + 1, d);
    case 21: return ((int32_t (*)(rm_measured_f32, rm_measured_f32, rm_measured_out_f32 *, DT))f)(m[0], m[1], o, d);
    case 22: return ((int32_t (*)(rm_measured_f32, rm_measured_f32, rm_measured_out_f32 *, rm_measured_out_f32 *, DT))f)(m[0], m[1], o, o + 1, d);
    case 31: return ((int32_t (*)(rm_measured_f32, rm_measured_f32, rm_measured_f32, rm_measured_out_f32 *, DT))f)(m[0], m[1], m[2], o, d);
    case 41: return ((int32_t (*)(rm_measured_f32, rm_measured_f32, rm_measured_f32, rm_measured_f32, rm_measured_out_f32 *, DT))f)(m[0], m[1], m[2], m[3], o, d);
    case 42: return ((int32_t (*)(rm_measured_f32, rm_measured_f32, rm_measured_f32, rm_measured_f32, rm_measured_out_f32 *, rm_measured_out_f32 *, DT))f)(m[0], m[1], m[2], m[3], o,
                                                                 o + 1, d);
    case 51: return ((int32_t (*)(rm_measured_f32, rm_measured_f32, rm_measured_f32, rm_measured_f32, rm_measured_f32, rm_measured_out_f32 *, DT))f)(m[0], m[1], m[2], m[3], m[4], o,
                                                              d);
    case 61: return ((int32_t (*)(rm_measured_f32, rm_measured_f32, rm_measured_f32, rm_measured_f32, rm_measured_f32, rm_measured_f32, rm_measured_out_f32 *, DT))f)(m[0], m[1], m[2], m[3], m[4],
                                                                 m[5], o, d);
    case 71: return ((int32_t (*)(rm_measured_f32, rm_measured_f32, rm_measured_f32, rm_measured_f32, rm_measured_f32, rm_measured_f32, rm_measured_f32, rm_measured_out_f32 *, DT))f)(m[0], m[1], m[2], m[3],
                                                                    m[4], m[5], m[6], o, d);
    case 81: return ((int32_t (*)(rm_measured_f32, rm_measured_f32, rm_measured_f32, rm_measured_f32, rm_measured_f32, rm_measured_f32, rm_measured_f32, rm_measured_f32, rm_measured_out_f32 *, DT))f)(m[0], m[1], m[2], m[3],
                                                                       m[4], m[5], m[6], m[7],
                                                                       o, d);
    default: break;
    }
    CHECK(0);
    return -1;
}

static const entry *find(const char *name) {
    for (size_t i = 0; i < COUNT; i++) {
        if (strcmp(TABLE[i].name, name) == 0) {
            return &TABLE[i];
        }
    }
    fprintf(stderr, "unknown function %s\n", name);
    exit(1);
}

static int parse(const char *s, double *out) {
    int n = 0;
    for (;;) {
        char *end = NULL;
        out[n++] = strtod(s, &end);
        if (*end != ',') {
            return n;
        }
        s = end + 1;
    }
}

static int close_to(double a, double b, double rel) {
    double scale = fabs(a) > fabs(b) ? fabs(a) : fabs(b);
    return fabs(a - b) <= rel * scale || a == b;
}

static int same64(double a, double b) {
    uint64_t ua = 0;
    uint64_t ub = 0;
    memcpy(&ua, &a, sizeof ua);
    memcpy(&ub, &b, sizeof ub);
    return ua == ub;
}

static int same32(float a, float b) {
    uint32_t ua = 0;
    uint32_t ub = 0;
    memcpy(&ua, &a, sizeof ua);
    memcpy(&ub, &b, sizeof ub);
    return ua == ub;
}

static int same_out(const rm_measured_out *a, const rm_measured_out *b) {
    return same64(a->value, b->value) && same64(a->std_dev, b->std_dev) && a->note == b->note;
}

typedef int32_t (*prop_fn)(const double *, const double *, const double *, double *, double *,
                           int32_t *, double *, rm_stability_error_detail *);

typedef struct {
    const entry *e;
    double v[8];
    double u[8];
    double g[8];
    double expected;
    int linked;
} row;

static void parse_row(char *line, row *r) {
    char *fld[6];
    fld[0] = strtok(line, "\t");
    for (int i = 1; i < 6; i++) {
        fld[i] = strtok(NULL, "\t\n");
    }
    r->e = find(fld[0]);
    CHECK(parse(fld[1], r->v) == r->e->n);
    CHECK(parse(fld[2], r->u) == r->e->n);
    CHECK(parse(fld[4], r->g) == r->e->n);
    r->linked = strcmp(fld[3], "linked") == 0;
    r->expected = strtod(fld[5], NULL);
}

static void check_gradient(const row *r, const rm_measured_out *o) {
    const entry *e = r->e;
    double lo[2];
    double sd2[2];
    int32_t note2[2];
    double grad[16];
    rm_stability_error_detail d;
    CHECK(((prop_fn)e->prop)(r->v, r->u, NULL, lo, sd2, note2, grad, &d) == 0);
    for (int i = 0; i < e->n; i++) {
        CHECK(close_to(grad[i], r->g[i], 1e-9));
    }
    CHECK(same64(sd2[0], o[0].std_dev) && note2[0] == o[0].note);
}

static void check_f32(const row *r) {
    const entry *e = r->e;
    rm_measured_out_f32 o32[2];
    float plain32[2];
    rm_stability_error_detail d;
    CHECK(meas_f32(e, e->u32, r->v, r->u, o32, &d) == 0);
    CHECK(plain_f32(e, e->plain32, r->v, plain32, &d) == 0);
    CHECK(same32(o32[0].value, plain32[0]));
    CHECK(close_to((double)o32[0].std_dev, r->expected, 1e-2));
}

static void check_row(const row *r) {
    const entry *e = r->e;
    rm_stability_error_detail d;
    rm_measured_out o[2];
    double plain[2];
    const double exact[8] = { 0 };
    CHECK(meas_f64(e, e->u, r->v, r->u, o, &d) == 0);
    CHECK(plain_f64(e, e->plain, r->v, plain, &d) == 0);
    CHECK(same64(o[0].value, plain[0]));
    CHECK(e->nout == 1 || same64(o[1].value, plain[1]));
    if (r->linked == 0) {
        CHECK(close_to(o[0].std_dev, r->expected, 1e-9));
        check_gradient(r, o);
        check_f32(r);
    }
    CHECK(meas_f64(e, e->u, r->v, exact, o, &d) == 0);
    CHECK(o[0].std_dev == 0.0);
}

static int replay(const char *path) {
    char line[4096];
    FILE *f = fopen(path, "r");
    int rows = 0;
    int header = 1;
    CHECK(f != NULL);
    while (f != NULL && fgets(line, sizeof line, f) != NULL) {
        row r;
        if (line[0] == '#') {
            continue;
        }
        if (header) {
            header = 0;
            continue;
        }
        parse_row(line, &r);
        check_row(&r);
        rows++;
    }
    if (f != NULL) {
        fclose(f);
    }
    return rows;
}

static const double EULER_V[3] = { 200000.0, 8.0, 4.0 };
static const double EULER_U[3] = { 20.0, 0.0008, 0.0004 };

typedef struct {
    rm_measured_out o;
    rm_measured_out_f32 o32;
} sentinel;

static void sentinel_init(sentinel *s) {
    s->o.value = 7.0;
    s->o.std_dev = 8.0;
    s->o.note = 5;
    s->o32.value = 7.0f;
    s->o32.std_dev = 8.0f;
    s->o32.note = 5;
}

static int intact(const sentinel *s) {
    return s->o.value == 7.0 && s->o.std_dev == 8.0 && s->o.note == 5 && s->o32.value == 7.0f &&
           s->o32.std_dev == 8.0f && s->o32.note == 5;
}

static void bad_std_dev(void) {
    const entry *e = find("euler_load");
    const double bad_values[3] = { -1.0, HUGE_VAL, NAN };
    rm_stability_error_detail d;
    sentinel s;
    for (int k = 0; k < 3; k++) {
        double bad[3] = { 20.0, 0.0008, 0.0004 };
        int32_t status;
        sentinel_init(&s);
        bad[1] = bad_values[k];
        status = meas_f64(e, e->u, EULER_V, bad, &s.o, &d);
        CHECK(status != 0 && d.code == status && strcmp(d.field, "std_dev") == 0);
        CHECK(status == (RM_STABILITY_INVALID_INPUT + 256 * 2));
        status = meas_f32(e, e->u32, EULER_V, bad, &s.o32, &d);
        CHECK(status != 0 && d.code == status && strcmp(d.field, "std_dev") == 0);
        CHECK(intact(&s));
    }
}

static void bad_nominal_and_null(void) {
    const entry *e = find("euler_load");
    const double nominal[3] = { 200000.0, 8.0, -4.0 };
    rm_stability_error_detail d;
    rm_stability_error_detail pd;
    double plain = 0.0;
    sentinel s;
    sentinel_init(&s);
    CHECK(rm_stability_euler_load(nominal[0], nominal[1], nominal[2], &plain, &pd) != 0);
    CHECK(meas_f64(e, e->u, nominal, EULER_U, &s.o, &d) == pd.code);
    CHECK(strcmp(d.field, pd.field) == 0 && strcmp(d.reason, pd.reason) == 0);
    CHECK(meas_f32(e, e->u32, nominal, EULER_U, &s.o32, &d) != 0);
    CHECK(intact(&s));
    /* A NULL required output is an error and nothing else is written. */
    sentinel_init(&s);
    CHECK((meas_f64(e, e->u, EULER_V, EULER_U, NULL, &d) & 255) == RM_STABILITY_NULL_POINTER);
    CHECK((meas_f32(e, e->u32, EULER_V, EULER_U, NULL, &d) & 255) == RM_STABILITY_NULL_POINTER);
    CHECK(meas_f64(e, e->u, EULER_V, EULER_U, &s.o, NULL) == 0);
    CHECK(s.o.note == 0);
}

static void limit_case(void) {
    const entry *amp = find("amplification_uniform_load");
    double p = 0.95;
    double up = 0.04;
    rm_measured_out o[2];
    rm_measured_out_f32 o32[2];
    rm_stability_error_detail d;
    CHECK(meas_f64(amp, amp->u, &p, &up, o, &d) == 0);
    CHECK(o[0].note == (RM_STABILITY_NOTE_NEAR_LIMIT + 256));
    CHECK(isfinite(o[0].value) && isfinite(o[0].std_dev));
    CHECK(meas_f32(amp, amp->u32, &p, &up, o32, &d) == 0);
    CHECK(o32[0].note == (RM_STABILITY_NOTE_NEAR_LIMIT + 256));
    p = 0.3;
    up = 0.01;
    CHECK(meas_f64(amp, amp->u, &p, &up, o, &d) == 0 && o[0].note == 0);
    CHECK(strcmp(rm_stability_note_text(RM_STABILITY_NOTE_NEAR_LIMIT + 256),
                 "near_limit at a named input") == 0);
}

static void corner_case(void) {
    const entry *end = find("amplification_end_moments");
    rm_measured_out o[2];
    rm_stability_error_detail d;
    {
        /* A corner of the end-moment maximum: deviation is still available and finite. */
        const double pi = 4.0 * atan(1.0);
        const double v[2] = { 0.25, cos(pi * sqrt(0.25)) };
        const double u[2] = { 0.0, 0.001 };
        CHECK(meas_f64(end, end->u, v, u, o, &d) == 0);
        CHECK(isfinite(o[0].std_dev));
    }
}

static void check_output(const rm_measured_out *o) {
    if ((o->note & 255) == RM_STABILITY_NOTE_UNAVAILABLE) {
        CHECK(isnan(o->value) && isnan(o->std_dev));
    } else {
        CHECK(isfinite(o->value));
    }
}

static void lost_output(void) {
    /* A pair keeps an available output when the other is lost; kind 2 is NaN. */
    const entry *near = find("plate_k_compression");
    const double v[1] = { 1.5 };
    const double u[1] = { 0.6 };
    rm_measured_out o[2];
    rm_stability_error_detail d;
    int32_t status = meas_f64(near, near->u, v, u, o, &d);
    if (status == 0) {
        check_output(&o[0]);
        check_output(&o[1]);
    } else {
        CHECK((status & 255) == RM_STABILITY_JUMP);
    }
}

typedef struct {
    int ok;
} work;

static void *worker(void *arg) {
    work *w = (work *)arg;
    const entry *e = find("euler_load");
    rm_measured_out ref;
    rm_stability_error_detail d;
    int32_t want = meas_f64(e, e->u, EULER_V, EULER_U, &ref, &d);
    const double bad[3] = { 20.0, -1.0, 0.0004 };
    int32_t want_bad = 0;
    rm_stability_error_detail dbad;
    rm_measured_out sentinel_out = { 1.0, 2.0, 3 };
    w->ok = 1;
    want_bad = meas_f64(e, e->u, EULER_V, bad, &sentinel_out, &dbad);
    for (int i = 0; i < 2000; i++) {
        rm_measured_out o;
        rm_measured_out_f32 o32;
        rm_stability_error_detail d2;
        rm_measured_out s2 = { 1.0, 2.0, 3 };
        if (meas_f64(e, e->u, EULER_V, EULER_U, &o, &d2) != want ||
            same_out(&o, &ref) == 0) {
            w->ok = 0;
        }
        if (meas_f32(e, e->u32, EULER_V, EULER_U, &o32, &d2) != 0) {
            w->ok = 0;
        }
        if (meas_f64(e, e->u, EULER_V, bad, &s2, &d2) != want_bad || strcmp(d2.field, "std_dev") != 0 ||
            s2.value != 1.0 || s2.std_dev != 2.0 || s2.note != 3) {
            w->ok = 0;
        }
    }
    return NULL;
}

static void four_threads(void) {
    pthread_t t[4];
    work w[4];
    for (int i = 0; i < 4; i++) {
        CHECK(pthread_create(&t[i], NULL, worker, &w[i]) == 0);
    }
    for (int i = 0; i < 4; i++) {
        CHECK(pthread_join(t[i], NULL) == 0);
        CHECK(w[i].ok == 1);
    }
}

int main(int argc, char **argv) {
    CHECK(argc == 2);
    CHECK(replay(argv[1]) == 162);
    bad_std_dev();
    bad_nominal_and_null();
    limit_case();
    corner_case();
    lost_output();
    four_threads();
    printf("measured ok\n");
    return 0;
}
