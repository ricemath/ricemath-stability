/* C99 tests of the *_propagate exports. Usage: propagate uncertain_reference.tsv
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
typedef int32_t (*prop_fn)(const double *, const double *, const double *, double *, double *,
                           int32_t *, double *, rm_stability_error_detail *);
typedef struct {
    const char *name;
    int n;
    int nout;
    vfn plain;
    prop_fn prop;
} entry;

#define E(nm, n, k) { #nm, n, k, (vfn)rm_stability_##nm, rm_stability_##nm##_propagate }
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

#define D double
#define O double *
#define T rm_stability_error_detail *
static int32_t call_plain(const entry *e, const double *v, double *out, T d) {
    vfn f = e->plain;
    switch (e->n * 10 + e->nout) {
    case 11: return ((int32_t (*)(D, O, T))f)(v[0], out, d);
    case 12: return ((int32_t (*)(D, O, O, T))f)(v[0], out, out + 1, d);
    case 21: return ((int32_t (*)(D, D, O, T))f)(v[0], v[1], out, d);
    case 22: return ((int32_t (*)(D, D, O, O, T))f)(v[0], v[1], out, out + 1, d);
    case 31: return ((int32_t (*)(D, D, D, O, T))f)(v[0], v[1], v[2], out, d);
    case 41: return ((int32_t (*)(D, D, D, D, O, T))f)(v[0], v[1], v[2], v[3], out, d);
    case 42: return ((int32_t (*)(D, D, D, D, O, O, T))f)(v[0], v[1], v[2], v[3], out, out + 1, d);
    case 51: return ((int32_t (*)(D, D, D, D, D, O, T))f)(v[0], v[1], v[2], v[3], v[4], out, d);
    case 61: return ((int32_t (*)(D, D, D, D, D, D, O, T))f)(v[0], v[1], v[2], v[3], v[4], v[5], out, d);
    case 71: return ((int32_t (*)(D, D, D, D, D, D, D, O, T))f)(v[0], v[1], v[2], v[3], v[4], v[5], v[6], out, d);
    case 81: return ((int32_t (*)(D, D, D, D, D, D, D, D, O, T))f)(v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7], out, d);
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

static int close_to(double a, double b, double scale) { return fabs(a - b) <= 1e-9 * scale; }

static int same_bits(double a, double b) {
    uint64_t ua = 0;
    uint64_t ub = 0;
    memcpy(&ua, &a, sizeof ua);
    memcpy(&ub, &b, sizeof ub);
    return ua == ub;
}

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

static void check_row(const row *r) {
    const entry *e = r->e;
    double matrix[64];
    double out[2];
    double plain[2];
    double sd[2];
    double grad[16];
    int32_t note[2];
    rm_stability_error_detail d;
    double scale = 0.0;
    for (int k = 0; k < e->n * e->n; k++) {
        matrix[k] = 1.0;
    }
    CHECK(e->prop(r->v, r->u, r->linked ? matrix : NULL, out, sd, note, grad, &d) == 0);
    CHECK(call_plain(e, r->v, plain, &d) == 0);
    CHECK(same_bits(out[0], plain[0]));
    CHECK(e->nout == 1 || same_bits(out[1], plain[1]));
    for (int i = 0; i < e->n; i++) {
        CHECK(close_to(grad[i], r->g[i], fabs(r->g[i]) > 1e-200 ? fabs(r->g[i]) : 1e-200));
        scale += fabs(r->g[i] * r->u[i]);
    }
    CHECK(close_to(sd[0], r->expected, scale > r->expected ? scale : r->expected));
}

static void replay(const char *path) {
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
    CHECK(rows == 162);
}

static const double EULER_V[3] = { 200000.0, 8.0, 4.0 };
static const double EULER_U[3] = { 20.0, 0.0008, 0.0004 };

static double quad_var(const double *grad, const double *u, const double *r) {
    double var = 0.0;
    for (int a = 0; a < 3; a++) {
        for (int b = 0; b < 3; b++) {
            var += grad[a] * grad[b] * u[a] * u[b] * r[a * 3 + b];
        }
    }
    return var;
}

static void linked_and_exact(void) {
    const entry *e = find("euler_load");
    const double r[9] = { 1, 0.3, 0.2, 0.3, 1, 0.1, 0.2, 0.1, 1 };
    const double id[9] = { 1, 0, 0, 0, 1, 0, 0, 0, 1 };
    const double zero[3] = { 0, 0, 0 };
    double out = 0.0;
    double sd = 0.0;
    double sd2 = 0.0;
    double sd3 = 0.0;
    double grad[3];
    double grad2[3];
    int32_t note = 0;
    rm_stability_error_detail d;
    CHECK(e->prop(EULER_V, EULER_U, r, &out, &sd, &note, grad, &d) == 0);
    CHECK(note == 0);
    CHECK(close_to(sd, sqrt(quad_var(grad, EULER_U, r)), sd));
    CHECK(e->prop(EULER_V, EULER_U, NULL, &out, &sd2, &note, grad2, &d) == 0);
    CHECK(e->prop(EULER_V, EULER_U, id, &out, &sd3, &note, NULL, &d) == 0);
    CHECK(same_bits(sd2, sd3));
    CHECK(e->prop(EULER_V, zero, NULL, &out, &sd, &note, grad2, &d) == 0);
    CHECK(sd == 0.0);
    CHECK(grad2[0] != 0.0 && grad2[1] != 0.0 && grad2[2] != 0.0);
}

typedef struct {
    double out;
    double sd;
    double grad[3];
    int32_t note;
} sentinel;

static void sentinel_init(sentinel *s) {
    s->out = 7.0;
    s->sd = 8.0;
    s->note = 5;
    for (int i = 0; i < 3; i++) {
        s->grad[i] = 9.0;
    }
}

static int sentinel_intact(const sentinel *s) {
    return s->out == 7.0 && s->sd == 8.0 && s->note == 5 && s->grad[0] == 9.0 &&
           s->grad[1] == 9.0 && s->grad[2] == 9.0;
}

static void bad_std_dev(void) {
    const entry *e = find("euler_load");
    const double values[3] = { -1.0, HUGE_VAL, NAN };
    for (int k = 0; k < 3; k++) {
        double bad[3] = { 20.0, 0.0008, 0.0004 };
        sentinel s;
        rm_stability_error_detail d;
        sentinel_init(&s);
        bad[1] = values[k];
        int32_t status = e->prop(EULER_V, bad, NULL, &s.out, &s.sd, &s.note, s.grad, &d);
        CHECK(status != 0 && d.code == status);
        CHECK(strcmp(d.field, "std_dev") == 0);
        CHECK(sentinel_intact(&s));
    }
}

static void bad_nominal_and_null(void) {
    const entry *e = find("euler_load");
    const double nominal[3] = { 200000.0, 8.0, -4.0 };
    double plain = 0.0;
    sentinel s;
    rm_stability_error_detail pd;
    rm_stability_error_detail d;
    sentinel_init(&s);
    int32_t plain_status = rm_stability_euler_load(nominal[0], nominal[1], nominal[2], &plain, &pd);
    int32_t status = e->prop(nominal, EULER_U, NULL, &s.out, &s.sd, &s.note, s.grad, &d);
    CHECK(plain_status != 0 && status == plain_status);
    CHECK(strcmp(d.field, pd.field) == 0);
    CHECK(sentinel_intact(&s));
    status = e->prop(NULL, EULER_U, NULL, &s.out, &s.sd, &s.note, s.grad, &d);
    CHECK((status & 255) == RM_STABILITY_NULL_POINTER);
    CHECK(sentinel_intact(&s));
    status = e->prop(EULER_V, EULER_U, NULL, &s.out, &s.sd, NULL, s.grad, &d);
    CHECK((status & 255) == RM_STABILITY_NULL_POINTER);
    CHECK(sentinel_intact(&s));
    CHECK(e->prop(EULER_V, EULER_U, NULL, &s.out, &s.sd, &s.note, s.grad, NULL) == 0);
}

static void invalid_inputs(void) {
    bad_std_dev();
    bad_nominal_and_null();
}

static void near_limit_cases(void) {
    const entry *amp = find("amplification_uniform_load");
    double p = 0.95;
    double up = 0.04;
    double out = 0.0;
    double sd = 0.0;
    double grad[4];
    int32_t note = 0;
    rm_stability_error_detail d;
    CHECK(amp->prop(&p, &up, NULL, &out, &sd, &note, grad, &d) == 0);
    CHECK(note == (RM_STABILITY_NOTE_NEAR_LIMIT + 256));
    CHECK(isfinite(out) && isfinite(sd));
    p = 0.3;
    up = 0.01;
    CHECK(amp->prop(&p, &up, NULL, &out, &sd, &note, grad, &d) == 0);
    CHECK(note == 0);
}

static void corner_case(void) {
    /* The end-moment maximum switches at beta = cos(pi sqrt(p)): a corner. */
    const entry *end = find("amplification_end_moments");
    const double pi = 4.0 * atan(1.0);
    const double u[2] = { 0.001, 0.0 };
    double v[2];
    double out = 0.0;
    double sd = 0.0;
    double grad[4];
    int32_t note = 0;
    rm_stability_error_detail d;
    v[0] = 0.3;
    v[1] = cos(pi * sqrt(v[0]));
    CHECK(end->prop(v, u, NULL, &out, &sd, &note, grad, &d) == 0);
    CHECK((note & 255) == RM_STABILITY_NOTE_NEAR_LIMIT);
    CHECK(isfinite(sd) && sd > 0.0);
}

static void mode_loss_case(void) {
    /* A mode crossing of the foundation load: the mode is lost, the load stays. */
    const entry *fnd = find("euler_load_foundation");
    const double pi = 4.0 * atan(1.0);
    double v[4] = { 200.0, 3.0, 2.0, 0.0 };
    double u[4] = { 0, 0, 0, 0 };
    double o2[2];
    double s2[2];
    double g2[8];
    int32_t n2[2];
    rm_stability_error_detail d;
    v[3] = 4.0 * pow(pi, 4.0) * v[0] * v[1] / pow(v[2], 4.0);
    u[3] = 0.01 * v[3];
    CHECK(fnd->prop(v, u, NULL, o2, s2, n2, g2, &d) == 0);
    CHECK((n2[0] & 255) == RM_STABILITY_NOTE_NEAR_LIMIT);
    CHECK(isfinite(o2[0]) && isfinite(s2[0]));
    CHECK(n2[1] == RM_STABILITY_NOTE_UNAVAILABLE);
    CHECK(isnan(o2[1]) && isnan(s2[1]));
}

static void limits_and_seams(void) {
    near_limit_cases();
    corner_case();
    mode_loss_case();
}

typedef struct {
    int ok;
    int which;
} job;

static void worker_loop(const entry *e, const double *v, double want_out, double want_sd) {
    const double bad[3] = { -1.0, 0.0, 0.0 };
    double out = 0.0;
    double sd = 0.0;
    double grad[3];
    int32_t note = 0;
    rm_stability_error_detail d;
    for (int i = 0; i < 2000; i++) {
        int32_t status = e->prop(v, EULER_U, NULL, &out, &sd, &note, grad, &d);
        CHECK(status == 0 && same_bits(out, want_out) && same_bits(sd, want_sd));
        CHECK(note == 0 && d.code == 0);
        status = e->prop(v, bad, NULL, &out, &sd, &note, grad, &d);
        CHECK(status != 0 && d.code == status);
        CHECK(strcmp(d.field, "std_dev") == 0);
    }
}

static void *worker(void *arg) {
    job *j = arg;
    const entry *e = find("euler_load");
    double v[3] = { 200000.0 + 1000.0 * j->which, 8.0, 4.0 };
    double want_out = 0.0;
    double want_sd = 0.0;
    double grad[3];
    int32_t note = 0;
    rm_stability_error_detail d;
    CHECK(e->prop(v, EULER_U, NULL, &want_out, &want_sd, &note, grad, &d) == 0);
    worker_loop(e, v, want_out, want_sd);
    j->ok = 1;
    return NULL;
}

static void threads(void) {
    pthread_t t[4];
    job jobs[4];
    for (int i = 0; i < 4; i++) {
        jobs[i].ok = 0;
        jobs[i].which = i;
        CHECK(pthread_create(&t[i], NULL, worker, &jobs[i]) == 0);
    }
    for (int i = 0; i < 4; i++) {
        CHECK(pthread_join(t[i], NULL) == 0);
        CHECK(jobs[i].ok == 1);
    }
}

int main(int argc, char **argv) {
    CHECK(argc == 2);
    replay(argv[1]);
    linked_and_exact();
    invalid_inputs();
    limits_and_seams();
    threads();
    puts("propagate ok");
    return 0;
}
