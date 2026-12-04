/* C99 checks of every exported function, both precisions and caller-owned detail. */
#include "ricemath_stability.h"
#include <math.h>
#include <stddef.h>
#include <stdio.h>
#include <string.h>
#include <stdint.h>

static unsigned checks;
static int failed;
static void check(int ok, const char *name)
{
    ++checks;
    if (!ok) { (void)printf("FAIL: %s\n", name); failed = 1; }
}
#define CHECK(x) check((x), #x)
#define FN(name, suffix) rm_stability_##name##suffix
#define SUITE(T, S, relative, inverse, plate_tol) static void FN(checks, S)(void) { \
    T out = 0; T m = 0; T sigma = 0; \
    CHECK(FN(euler_load, S)(200000, 1e6, 3000, &out, NULL) == 0 && isfinite(out)); \
    CHECK(FN(euler_stress, S)(200000, 100, &out, NULL) == 0); \
    CHECK(fabs((double)out / 197.3920880217872 - 1) <= (relative)); \
    CHECK(FN(euler_slenderness, S)(200000, 250, &out, NULL) == 0 && isfinite(out)); \
    CHECK(FN(secant_yield_stress, S)(250, 200000, 100, 0.25, &sigma, NULL) == 0); \
    CHECK(isfinite(sigma)); \
    CHECK(FN(secant_max_stress, S)(sigma, 200000, 100, 0.25, &out, NULL) == 0); \
    CHECK(fabs((double)out - 250) <= (inverse)); \
    CHECK(FN(johnson_transition, S)(250, 200000, &out, NULL) == 0 && isfinite(out)); \
    CHECK(FN(johnson_stress, S)(250, 200000, 0, &out, NULL) == 0 && out == 250); \
    CHECK(FN(rankine_stress, S)(250, 200000, 100, &out, NULL) == 0 && isfinite(out)); \
    CHECK(FN(k_braced, S)(1, 1, &out, NULL) == 0 && isfinite(out)); \
    CHECK(FN(k_sway, S)(1, 1, &out, NULL) == 0 && isfinite(out)); \
    CHECK(FN(torsional_load, S)(200000, 80000, 1e4, 1e10, 3000, 100, &out, NULL) == 0 \
          && isfinite(out)); \
    CHECK(FN(flexural_torsional_symmetric, S)(3, 2, 0.5, &out, NULL) == 0 && isfinite(out)); \
    CHECK(FN(flexural_torsional_load, S)(3, 5, 4, 0, 0, 2, &out, NULL) == 0 && out == 3); \
    CHECK(FN(ltb_moment, S)(200000, 80000, 1e6, 1e4, 1e10, 3000, 1, 1, &out, NULL) == 0 \
          && isfinite(out)); \
    CHECK(FN(ltb_length, S)(200000, 80000, 1e6, 1e4, 1e10, out, &sigma, NULL) == 0 \
          && isfinite(sigma)); \
    CHECK(FN(plate_k_compression, S)(1, &out, &m, NULL) == 0); \
    CHECK(fabs((double)out - 4) <= (plate_tol) && fabs((double)m - 1) <= (plate_tol)); \
    CHECK(FN(plate_k_biaxial, S)(1.5, 0.5, &out, &m, NULL) == 0 \
          && isfinite(out) && isfinite(m)); \
    CHECK(FN(plate_critical_stress, S)(4, 200000, (T)0.3, 10, 500, &out, NULL) == 0 \
          && isfinite(out)); \
    CHECK(FN(amplification_uniform_load, S)(0.5, &out, NULL) == 0 && isfinite(out)); \
    CHECK(FN(amplification_point_load, S)(0.5, &out, NULL) == 0 && isfinite(out)); \
    CHECK(FN(amplification_end_moments, S)(0, 1, &out, NULL) == 0 && out == 1); \
    out = (T)7.5; \
    CHECK(FN(euler_load, S)(-1, 1e6, 3000, &out, NULL) == 257 && out == (T)7.5); \
    CHECK(FN(flexural_torsional_symmetric, S)(3, 2, 2, &out, NULL) == 769); \
    CHECK(FN(euler_load, S)(200000, 1e6, 3000, NULL, NULL) == 1028); \
}

static void detail_checks(void)
{
    rm_stability_error_detail d;
    unsigned nonzero = 0;
    const unsigned char *bytes = (const unsigned char *)&d;
    double out = 0;
    CHECK(sizeof d == 208);
    CHECK(offsetof(rm_stability_error_detail, code) == 0);
    CHECK(offsetof(rm_stability_error_detail, set) == 4);
    CHECK(offsetof(rm_stability_error_detail, expected) == 8);
    CHECK(offsetof(rm_stability_error_detail, found) == 16);
    CHECK(offsetof(rm_stability_error_detail, index) == 24);
    CHECK(offsetof(rm_stability_error_detail, expected_value) == 32);
    CHECK(offsetof(rm_stability_error_detail, found_value) == 40);
    CHECK(offsetof(rm_stability_error_detail, field) == 48);
    CHECK(offsetof(rm_stability_error_detail, reason) == 80);
    CHECK(rm_stability_euler_load(-1, 1e6, 3000, &out, &d) == 257);
    CHECK(d.code == 257 && d.set == 0 && strcmp(d.field, "e") == 0);
    CHECK(strcmp(d.reason, "must be finite and greater than 0") == 0);
    CHECK(rm_stability_euler_load(200000, 1e6, 3000, &out, &d) == 0);
    for (size_t i = 0; i < sizeof d; ++i) { nonzero |= bytes[i]; }
    CHECK(nonzero == 0);
}

#define EXTRA(T, S) static void FN(checks_extra, S)(void) { \
    T out = 0; T m = 0; \
    CHECK(FN(stepped_column_factor, S)((T)200.0, (T)1.0, (T)1.0, (T)1.0, (T)0.1, (T)0.25, (T)0.2, &out, NULL) == 0 && isfinite(out)); \
    CHECK(FN(euler_load_foundation, S)((T)200000.0, (T)10000000.0, (T)10.0, (T)0.0, &out, &m, NULL) == 0 && isfinite(out)); \
    CHECK(FN(secant_max_stress_unequal, S)((T)0.0, (T)200000.0, (T)20.0, (T)-1e-06, (T)1e-06, &out, NULL) == 0 && isfinite(out)); \
    CHECK(FN(secant_yield_stress_unequal, S)((T)250.0, (T)200000.0, (T)20.0, (T)-1e-06, (T)1e-06, &out, NULL) == 0 && isfinite(out)); \
    CHECK(FN(g_for_k_braced, S)((T)0.55, (T)0.1, &out, NULL) == 0 && isfinite(out)); \
    CHECK(FN(g_for_k_sway, S)((T)1.1, (T)0.1, &out, NULL) == 0 && isfinite(out)); \
    CHECK(FN(stability_functions, S)((T)0.0, &out, &m, NULL) == 0 && isfinite(out)); \
    CHECK(FN(amplification_fixed_uniform_end, S)((T)0.0, &out, NULL) == 0 && isfinite(out)); \
    CHECK(FN(amplification_fixed_uniform_mid, S)((T)0.0, &out, NULL) == 0 && isfinite(out)); \
    CHECK(FN(amplification_fixed_point_load, S)((T)0.0, &out, NULL) == 0 && isfinite(out)); \
    CHECK(FN(deflection_amplification_uniform_load, S)((T)0.0, &out, NULL) == 0 && isfinite(out)); \
    CHECK(FN(deflection_amplification_point_load, S)((T)0.0, &out, NULL) == 0 && isfinite(out)); \
    CHECK(FN(deflection_amplification_fixed_uniform_load, S)((T)0.0, &out, NULL) == 0 && isfinite(out)); \
    CHECK(FN(deflection_amplification_fixed_point_load, S)((T)0.0, &out, NULL) == 0 && isfinite(out)); \
    CHECK(FN(tangent_modulus, S)((T)200000.0, (T)250.0, (T)1.01, (T)0.0, &out, NULL) == 0 && isfinite(out)); \
    CHECK(FN(tangent_modulus_stress, S)((T)200000.0, (T)250.0, (T)1.01, (T)5.0, &out, NULL) == 0 && isfinite(out)); \
    CHECK(FN(ltb_moment_monosymmetric, S)((T)200000.0, (T)80000.0, (T)1000000.0, (T)10000.0, (T)10000000000.0, (T)0.0, (T)1.0, &out, NULL) == 0 && isfinite(out)); \
    CHECK(FN(plate_k_compression_clamped, S)((T)0.2, &out, &m, NULL) == 0 && isfinite(out)); \
    CHECK(FN(plate_k_compression_free_edge, S)((T)0.1, (T)0.0, &out, NULL) == 0 && isfinite(out)); \
}

EXTRA(double, )
EXTRA(float, _f32)

SUITE(double, , 1e-12, 1e-9, 1e-12)
SUITE(float, _f32, 1e-6, 1e-3, 1e-5)

int main(void)
{
    rm_stability_checks_extra();
    rm_stability_checks_extra_f32();
    const char *const names[] = {"ok", "invalid_input", "not_finite", "not_converged",
                                "null_pointer", "panic", "unknown_error"};
    float overflow = 0;
    rm_stability_checks();
    rm_stability_checks_f32();
    CHECK(rm_stability_error_kind(257) == 1);
    CHECK(strcmp(rm_stability_error_kind_name(257), "invalid_input") == 0);
    CHECK(rm_stability_euler_load_f32(3e38f, 1e10f, 1.0f, &overflow, NULL) == 2);
    CHECK(strcmp(rm_stability_error_kind_name(2), "not_finite") == 0);
    for (int32_t k = 0; k < 7; ++k) {
        CHECK(strcmp(rm_stability_error_kind_name(k), names[k]) == 0);
    }
    CHECK(strcmp(rm_stability_error_kind_name(99), "unknown") == 0);
    CHECK(rm_stability_version()[0] != '\0');
    detail_checks();
    (void)printf("%u checks\n", checks);
    return failed;
}
