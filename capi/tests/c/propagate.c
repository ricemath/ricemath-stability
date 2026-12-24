/* C99 tests of the *_propagate exports. Usage: propagate uncertain_reference.tsv
 * Reference values come from the repository table (made by its generator); none is typed here. */
#include <math.h>
#include <pthread.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "ricemath_stability_uncertain.h"

#define CHECK(c) do { if (!(c)) { fprintf(stderr, "line %d: %s\n", __LINE__, #c); exit(1); } } while (0)

typedef void (*vfn)(void);
typedef int32_t (*prop_fn)(const double *, const double *, const double *, double *, double *,
                           int32_t *, double *, rm_stability_error_detail *);
typedef struct { const char *name; int n, nout; vfn plain; prop_fn prop; } entry;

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
    default: CHECK(0);
    }
    return -1;
}

static const entry *find_or_null(const char *name) {
    size_t i;
    for (i = 0; i < COUNT; i++) if (strcmp(TABLE[i].name, name) == 0) return &TABLE[i];
    return NULL;
}

/* Never returns NULL: a missing name ends the test. */
static const entry *find(const char *name) {
    const entry *e = find_or_null(name);
    if (e == NULL) { fprintf(stderr, "unknown function %s\n", name); exit(1); }
    return e;
}

static int parse(const char *s, double *out) {
    int n = 0;
    char *end;
    for (;;) { out[n++] = strtod(s, &end); if (*end != ',') return n; s = end + 1; }
}

static int close_to(double a, double b, double scale) { return fabs(a - b) <= 1e-9 * scale; }

static void replay(const char *path) {
    char line[4096];
    FILE *f = fopen(path, "r");
    int rows = 0, header = 1;
    CHECK(f != NULL);
    while (fgets(line, sizeof line, f)) {
        char *fld[6];
        int32_t note[2], status, i;
        const entry *e;
        double v[8], u[8], g[8], out[2], plain[2], sd[2], grad[16];
        double scale = 0.0, expected;
        rm_stability_error_detail d;
        if (line[0] == '#') continue;
        if (header) { header = 0; continue; }
        fld[0] = strtok(line, "\t");
        for (i = 1; i < 6; i++) fld[i] = strtok(NULL, "\t\n");
        e = find(fld[0]);
        CHECK(e != NULL);
        CHECK(parse(fld[1], v) == e->n && parse(fld[2], u) == e->n && parse(fld[4], g) == e->n);
        expected = strtod(fld[5], NULL);
        {
            double matrix[64];
            int a, b;
            for (a = 0; a < e->n; a++) for (b = 0; b < e->n; b++) matrix[a * e->n + b] = 1.0;
            status = e->prop(v, u, strcmp(fld[3], "linked") == 0 ? matrix : NULL, out, sd, note, grad, &d);
        }
        CHECK(status == 0);
        CHECK(call_plain(e, v, plain, &d) == 0);
        CHECK(memcmp(&out[0], &plain[0], sizeof(double)) == 0);
        CHECK(e->nout == 1 || memcmp(&out[1], &plain[1], sizeof(double)) == 0);
        for (i = 0; i < e->n; i++) {
            CHECK(close_to(grad[i], g[i], fabs(g[i]) > 1e-200 ? fabs(g[i]) : 1e-200));
            scale += fabs(g[i] * u[i]);
        }
        CHECK(close_to(sd[0], expected, scale > expected ? scale : expected));
        rows++;
    }
    fclose(f);
    CHECK(rows == 162);
}

static void linked_and_exact(void) {
    const entry *e = find("euler_load");
    double v[3] = { 200000.0, 8.0, 4.0 }, u[3] = { 20.0, 0.0008, 0.0004 };
    double r[9] = { 1, 0.3, 0.2, 0.3, 1, 0.1, 0.2, 0.1, 1 };
    double id[9] = { 1, 0, 0, 0, 1, 0, 0, 0, 1 };
    double out, sd, sd2, sd3, grad[3], grad2[3], var = 0.0;
    int32_t note, status;
    int a, b;
    rm_stability_error_detail d;
    status = e->prop(v, u, r, &out, &sd, &note, grad, &d);
    CHECK(status == 0 && note == 0);
    for (a = 0; a < 3; a++) for (b = 0; b < 3; b++) var += grad[a] * grad[b] * u[a] * u[b] * r[a * 3 + b];
    CHECK(close_to(sd, sqrt(var), sd));
    CHECK(e->prop(v, u, NULL, &out, &sd2, &note, grad2, &d) == 0);
    CHECK(e->prop(v, u, id, &out, &sd3, &note, NULL, &d) == 0);
    CHECK(sd2 == sd3);
    {
        double zero[3] = { 0, 0, 0 };
        CHECK(e->prop(v, zero, NULL, &out, &sd, &note, grad2, &d) == 0);
        CHECK(sd == 0.0 && grad2[0] != 0.0 && grad2[1] != 0.0 && grad2[2] != 0.0);
    }
}

static void invalid_inputs(void) {
    const entry *e = find("euler_load");
    double v[3] = { 200000.0, 8.0, 4.0 }, u[3] = { 20.0, 0.0008, 0.0004 };
    double bad[3] = { 20.0, 0.0008, 0.0004 };
    double out = 7.0, sd = 8.0, grad[3] = { 9, 9, 9 };
    int32_t note = 5, status, k;
    rm_stability_error_detail d;
    double values[3] = { -1.0, HUGE_VAL, NAN };
    for (k = 0; k < 3; k++) {
        bad[1] = values[k];
        status = e->prop(v, bad, NULL, &out, &sd, &note, grad, &d);
        CHECK(status != 0 && d.code == status && strcmp(d.field, "std_dev") == 0);
        CHECK(out == 7.0 && sd == 8.0 && note == 5 && grad[0] == 9 && grad[2] == 9);
    }
    {
        double nominal[3] = { 200000.0, 8.0, -4.0 }, plain;
        rm_stability_error_detail pd;
        int32_t plain_status = rm_stability_euler_load(nominal[0], nominal[1], nominal[2], &plain, &pd);
        status = e->prop(nominal, u, NULL, &out, &sd, &note, grad, &d);
        CHECK(plain_status != 0 && status == plain_status);
        CHECK(strcmp(d.field, pd.field) == 0 && out == 7.0 && sd == 8.0 && note == 5);
    }
    status = e->prop(NULL, u, NULL, &out, &sd, &note, grad, &d);
    CHECK((status & 255) == RM_STABILITY_NULL_POINTER && out == 7.0);
    status = e->prop(v, u, NULL, &out, &sd, NULL, grad, &d);
    CHECK((status & 255) == RM_STABILITY_NULL_POINTER && out == 7.0);
    CHECK(e->prop(v, u, NULL, &out, &sd, &note, grad, NULL) == 0);
}

static void limits_and_seams(void) {
    const entry *amp = find("amplification_uniform_load");
    const entry *end = find("amplification_end_moments");
    const entry *fnd = find("euler_load_foundation");
    double p = 0.95, up = 0.04, out, sd, grad[4], o2[2], s2[2], g2[8];
    int32_t note, n2[2];
    rm_stability_error_detail d;
    CHECK(amp->prop(&p, &up, NULL, &out, &sd, &note, grad, &d) == 0);
    CHECK(note == (RM_STABILITY_NOTE_NEAR_LIMIT + 256) && isfinite(out) && isfinite(sd));
    p = 0.3; up = 0.01;
    CHECK(amp->prop(&p, &up, NULL, &out, &sd, &note, grad, &d) == 0 && note == 0);
    {
        /* The end-moment maximum switches at beta = cos(pi sqrt(p)): a corner. */
        const double pi = 4.0 * atan(1.0);
        double v[2], u[2] = { 0.001, 0.0 };
        v[0] = 0.3;
        v[1] = cos(pi * sqrt(v[0]));
        CHECK(end->prop(v, u, NULL, &out, &sd, &note, grad, &d) == 0);
        CHECK((note & 255) == RM_STABILITY_NOTE_NEAR_LIMIT && isfinite(sd) && sd > 0.0);
    }
    {
        /* A mode crossing of the foundation load: the mode is lost, the load stays. */
        const double pi = 4.0 * atan(1.0);
        double v[4] = { 200.0, 3.0, 2.0, 0.0 }, u[4] = { 0, 0, 0, 0 };
        v[3] = 4.0 * pow(pi, 4.0) * v[0] * v[1] / pow(v[2], 4.0);
        u[3] = 0.01 * v[3];
        CHECK(fnd->prop(v, u, NULL, o2, s2, n2, g2, &d) == 0);
        CHECK((n2[0] & 255) == RM_STABILITY_NOTE_NEAR_LIMIT && isfinite(o2[0]) && isfinite(s2[0]));
        CHECK(n2[1] == RM_STABILITY_NOTE_UNAVAILABLE && isnan(o2[1]) && isnan(s2[1]));
    }
}

typedef struct { int ok; int which; } job;

static void *worker(void *arg) {
    job *j = arg;
    const entry *e = find("euler_load");
    double v[3] = { 200000.0 + 1000.0 * j->which, 8.0, 4.0 }, u[3] = { 20.0, 0.0008, 0.0004 };
    double want_out = 0.0, want_sd = 0.0, out, sd, grad[3];
    int32_t note, status, i;
    rm_stability_error_detail d;
    CHECK(e->prop(v, u, NULL, &want_out, &want_sd, &note, grad, &d) == 0);
    for (i = 0; i < 2000; i++) {
        double bad[3] = { -1.0, 0.0, 0.0 };
        status = e->prop(v, u, NULL, &out, &sd, &note, grad, &d);
        CHECK(status == 0 && out == want_out && sd == want_sd && note == 0 && d.code == 0);
        status = e->prop(v, bad, NULL, &out, &sd, &note, grad, &d);
        CHECK(status != 0 && d.code == status && strcmp(d.field, "std_dev") == 0);
    }
    j->ok = 1;
    return NULL;
}

static void threads(void) {
    pthread_t t[4];
    job jobs[4];
    int i;
    for (i = 0; i < 4; i++) { jobs[i].ok = 0; jobs[i].which = i; CHECK(pthread_create(&t[i], NULL, worker, &jobs[i]) == 0); }
    for (i = 0; i < 4; i++) { CHECK(pthread_join(t[i], NULL) == 0); CHECK(jobs[i].ok == 1); }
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
