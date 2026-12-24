/* Optional uncertainty interface. The plain header is unchanged and is included here.
 *
 * Measured types: each has its own guard, so a second header of another library
 * may define the same type with the same layout. Each guard name is also defined
 * inside its guard.
 *
 * Note encoding (outputs only): 0 is nothing to report; otherwise
 * kind + 256 * (input position + 1), where input position is zero-based.
 * Kind 1 is near_limit. Kind 2 is unavailable (value and std_dev are NaN).
 * A kind alone is a seam with no named input. A call with a note returns status 0.
 * rm_stability_note_text returns static text that must not be freed.
 */
#ifndef RICEMATH_STABILITY_UNCERTAIN_H
#define RICEMATH_STABILITY_UNCERTAIN_H
#include <stdint.h>
#include "ricemath_stability.h"
#ifdef __cplusplus
extern "C" {
#endif

#define RM_STABILITY_NOTE_NONE 0
#define RM_STABILITY_NOTE_NEAR_LIMIT 1
#define RM_STABILITY_NOTE_UNAVAILABLE 2

/* Error code 7: every output of a propagate call lost its uncertainty at a seam jump. */
#define RM_STABILITY_JUMP 7

#ifndef RM_MEASURED_DEFINED
#define RM_MEASURED_DEFINED
typedef struct { double value, std_dev; } rm_measured;
#endif
#ifndef RM_MEASURED_OUT_DEFINED
#define RM_MEASURED_OUT_DEFINED
typedef struct { double value, std_dev; int32_t note; } rm_measured_out;
#endif
#ifndef RM_MEASURED_F32_DEFINED
#define RM_MEASURED_F32_DEFINED
typedef struct { float value, std_dev; } rm_measured_f32;
#endif
#ifndef RM_MEASURED_OUT_F32_DEFINED
#define RM_MEASURED_OUT_F32_DEFINED
typedef struct { float value, std_dev; int32_t note; } rm_measured_out_f32;
#endif

/* Static text for a note. */
const char *rm_stability_note_text(int32_t note);

/* Propagation: value and std_dev hold the real inputs in plain parameter order; corr is NULL
 * (identity) or a row-major n by n matrix. Outputs follow the plain outputs; out_grad is NULL or
 * holds one row of n partial derivatives per output (output-by-input, row-major, exact inputs
 * included). An unavailable output has NaN value, std_dev and gradient row, with note kind 2.
 * Nothing is written on failure. A std_dev error names the field std_dev in detail. */
/* BEGIN GENERATED PROPAGATE DECLARATIONS (python3 -I tools/gen_capi_propagate.py) */
int32_t rm_stability_k_braced_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_stability_error_detail *detail);
int32_t rm_stability_k_braced_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_stability_error_detail *detail);
int32_t rm_stability_k_sway_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_stability_error_detail *detail);
int32_t rm_stability_k_sway_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_stability_error_detail *detail);
int32_t rm_stability_g_for_k_braced_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_stability_error_detail *detail);
int32_t rm_stability_g_for_k_braced_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_stability_error_detail *detail);
int32_t rm_stability_g_for_k_sway_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_stability_error_detail *detail);
int32_t rm_stability_g_for_k_sway_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_stability_error_detail *detail);
int32_t rm_stability_stability_functions_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_stability_error_detail *detail);
int32_t rm_stability_stability_functions_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_stability_error_detail *detail);
int32_t rm_stability_amplification_end_moments_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_stability_error_detail *detail);
int32_t rm_stability_amplification_end_moments_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_stability_error_detail *detail);
int32_t rm_stability_amplification_uniform_load_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_stability_error_detail *detail);
int32_t rm_stability_amplification_uniform_load_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_stability_error_detail *detail);
int32_t rm_stability_amplification_point_load_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_stability_error_detail *detail);
int32_t rm_stability_amplification_point_load_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_stability_error_detail *detail);
int32_t rm_stability_amplification_fixed_uniform_end_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_stability_error_detail *detail);
int32_t rm_stability_amplification_fixed_uniform_end_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_stability_error_detail *detail);
int32_t rm_stability_amplification_fixed_uniform_mid_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_stability_error_detail *detail);
int32_t rm_stability_amplification_fixed_uniform_mid_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_stability_error_detail *detail);
int32_t rm_stability_amplification_fixed_point_load_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_stability_error_detail *detail);
int32_t rm_stability_amplification_fixed_point_load_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_stability_error_detail *detail);
int32_t rm_stability_deflection_amplification_uniform_load_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_stability_error_detail *detail);
int32_t rm_stability_deflection_amplification_uniform_load_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_stability_error_detail *detail);
int32_t rm_stability_deflection_amplification_point_load_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_stability_error_detail *detail);
int32_t rm_stability_deflection_amplification_point_load_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_stability_error_detail *detail);
int32_t rm_stability_deflection_amplification_fixed_uniform_load_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_stability_error_detail *detail);
int32_t rm_stability_deflection_amplification_fixed_uniform_load_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_stability_error_detail *detail);
int32_t rm_stability_deflection_amplification_fixed_point_load_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_stability_error_detail *detail);
int32_t rm_stability_deflection_amplification_fixed_point_load_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_stability_error_detail *detail);
int32_t rm_stability_euler_load_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_stability_error_detail *detail);
int32_t rm_stability_euler_load_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_stability_error_detail *detail);
int32_t rm_stability_euler_stress_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_stability_error_detail *detail);
int32_t rm_stability_euler_stress_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_stability_error_detail *detail);
int32_t rm_stability_euler_slenderness_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_stability_error_detail *detail);
int32_t rm_stability_euler_slenderness_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_stability_error_detail *detail);
int32_t rm_stability_stepped_column_factor_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_stability_error_detail *detail);
int32_t rm_stability_stepped_column_factor_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_stability_error_detail *detail);
int32_t rm_stability_euler_load_foundation_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_stability_error_detail *detail);
int32_t rm_stability_euler_load_foundation_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_stability_error_detail *detail);
int32_t rm_stability_johnson_transition_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_stability_error_detail *detail);
int32_t rm_stability_johnson_transition_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_stability_error_detail *detail);
int32_t rm_stability_johnson_stress_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_stability_error_detail *detail);
int32_t rm_stability_johnson_stress_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_stability_error_detail *detail);
int32_t rm_stability_rankine_stress_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_stability_error_detail *detail);
int32_t rm_stability_rankine_stress_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_stability_error_detail *detail);
int32_t rm_stability_tangent_modulus_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_stability_error_detail *detail);
int32_t rm_stability_tangent_modulus_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_stability_error_detail *detail);
int32_t rm_stability_tangent_modulus_stress_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_stability_error_detail *detail);
int32_t rm_stability_tangent_modulus_stress_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_stability_error_detail *detail);
int32_t rm_stability_ltb_moment_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_stability_error_detail *detail);
int32_t rm_stability_ltb_moment_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_stability_error_detail *detail);
int32_t rm_stability_ltb_length_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_stability_error_detail *detail);
int32_t rm_stability_ltb_length_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_stability_error_detail *detail);
int32_t rm_stability_ltb_moment_monosymmetric_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_stability_error_detail *detail);
int32_t rm_stability_ltb_moment_monosymmetric_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_stability_error_detail *detail);
int32_t rm_stability_plate_k_compression_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_stability_error_detail *detail);
int32_t rm_stability_plate_k_compression_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_stability_error_detail *detail);
int32_t rm_stability_plate_k_biaxial_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_stability_error_detail *detail);
int32_t rm_stability_plate_k_biaxial_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_stability_error_detail *detail);
int32_t rm_stability_plate_k_compression_clamped_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_stability_error_detail *detail);
int32_t rm_stability_plate_k_compression_clamped_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_stability_error_detail *detail);
int32_t rm_stability_plate_k_compression_free_edge_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_stability_error_detail *detail);
int32_t rm_stability_plate_k_compression_free_edge_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_stability_error_detail *detail);
int32_t rm_stability_plate_critical_stress_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_stability_error_detail *detail);
int32_t rm_stability_plate_critical_stress_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_stability_error_detail *detail);
int32_t rm_stability_secant_max_stress_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_stability_error_detail *detail);
int32_t rm_stability_secant_max_stress_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_stability_error_detail *detail);
int32_t rm_stability_secant_yield_stress_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_stability_error_detail *detail);
int32_t rm_stability_secant_yield_stress_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_stability_error_detail *detail);
int32_t rm_stability_secant_max_stress_unequal_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_stability_error_detail *detail);
int32_t rm_stability_secant_max_stress_unequal_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_stability_error_detail *detail);
int32_t rm_stability_secant_yield_stress_unequal_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_stability_error_detail *detail);
int32_t rm_stability_secant_yield_stress_unequal_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_stability_error_detail *detail);
int32_t rm_stability_flexural_torsional_symmetric_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_stability_error_detail *detail);
int32_t rm_stability_flexural_torsional_symmetric_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_stability_error_detail *detail);
int32_t rm_stability_flexural_torsional_load_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_stability_error_detail *detail);
int32_t rm_stability_flexural_torsional_load_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_stability_error_detail *detail);
int32_t rm_stability_torsional_load_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_stability_error_detail *detail);
int32_t rm_stability_torsional_load_propagate_f32(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_stability_error_detail *detail);
/* END GENERATED PROPAGATE DECLARATIONS */

#ifdef __cplusplus
}
#endif
#endif
