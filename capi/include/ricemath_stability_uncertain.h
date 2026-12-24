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

/* Measured calls: one _u (double) and one _f32_u (float) form per plain call. Parameters keep the
 * plain order; each real input is a rm_measured (value, std_dev; std_dev 0 is an exact input) and
 * each output pointer is a rm_measured_out (value, std_dev, note). Error detail stays last. Status
 * is 0 with a note when an input is near a limit or one output is unavailable (kind 2: NaN value
 * and std_dev). A failure writes no output. An invalid std_dev names std_dev in detail.
 * Inputs are uncorrelated. For correlated inputs or gradients use the propagate calls above. */
/* BEGIN GENERATED MEASURED DECLARATIONS (python3 -I tools/gen_capi_propagate.py) */
int32_t rm_stability_k_braced_u(rm_measured ga, rm_measured gb, rm_measured_out *out, rm_stability_error_detail *detail);
int32_t rm_stability_k_braced_f32_u(rm_measured_f32 ga, rm_measured_f32 gb, rm_measured_out_f32 *out, rm_stability_error_detail *detail);
int32_t rm_stability_k_sway_u(rm_measured ga, rm_measured gb, rm_measured_out *out, rm_stability_error_detail *detail);
int32_t rm_stability_k_sway_f32_u(rm_measured_f32 ga, rm_measured_f32 gb, rm_measured_out_f32 *out, rm_stability_error_detail *detail);
int32_t rm_stability_g_for_k_braced_u(rm_measured k, rm_measured gb, rm_measured_out *out, rm_stability_error_detail *detail);
int32_t rm_stability_g_for_k_braced_f32_u(rm_measured_f32 k, rm_measured_f32 gb, rm_measured_out_f32 *out, rm_stability_error_detail *detail);
int32_t rm_stability_g_for_k_sway_u(rm_measured k, rm_measured gb, rm_measured_out *out, rm_stability_error_detail *detail);
int32_t rm_stability_g_for_k_sway_f32_u(rm_measured_f32 k, rm_measured_f32 gb, rm_measured_out_f32 *out, rm_stability_error_detail *detail);
int32_t rm_stability_stability_functions_u(rm_measured p, rm_measured_out *out_k, rm_measured_out *out_m, rm_stability_error_detail *detail);
int32_t rm_stability_stability_functions_f32_u(rm_measured_f32 p, rm_measured_out_f32 *out_k, rm_measured_out_f32 *out_m, rm_stability_error_detail *detail);
int32_t rm_stability_amplification_end_moments_u(rm_measured p, rm_measured beta, rm_measured_out *out, rm_stability_error_detail *detail);
int32_t rm_stability_amplification_end_moments_f32_u(rm_measured_f32 p, rm_measured_f32 beta, rm_measured_out_f32 *out, rm_stability_error_detail *detail);
int32_t rm_stability_amplification_uniform_load_u(rm_measured p, rm_measured_out *out, rm_stability_error_detail *detail);
int32_t rm_stability_amplification_uniform_load_f32_u(rm_measured_f32 p, rm_measured_out_f32 *out, rm_stability_error_detail *detail);
int32_t rm_stability_amplification_point_load_u(rm_measured p, rm_measured_out *out, rm_stability_error_detail *detail);
int32_t rm_stability_amplification_point_load_f32_u(rm_measured_f32 p, rm_measured_out_f32 *out, rm_stability_error_detail *detail);
int32_t rm_stability_amplification_fixed_uniform_end_u(rm_measured p, rm_measured_out *out, rm_stability_error_detail *detail);
int32_t rm_stability_amplification_fixed_uniform_end_f32_u(rm_measured_f32 p, rm_measured_out_f32 *out, rm_stability_error_detail *detail);
int32_t rm_stability_amplification_fixed_uniform_mid_u(rm_measured p, rm_measured_out *out, rm_stability_error_detail *detail);
int32_t rm_stability_amplification_fixed_uniform_mid_f32_u(rm_measured_f32 p, rm_measured_out_f32 *out, rm_stability_error_detail *detail);
int32_t rm_stability_amplification_fixed_point_load_u(rm_measured p, rm_measured_out *out, rm_stability_error_detail *detail);
int32_t rm_stability_amplification_fixed_point_load_f32_u(rm_measured_f32 p, rm_measured_out_f32 *out, rm_stability_error_detail *detail);
int32_t rm_stability_deflection_amplification_uniform_load_u(rm_measured p, rm_measured_out *out, rm_stability_error_detail *detail);
int32_t rm_stability_deflection_amplification_uniform_load_f32_u(rm_measured_f32 p, rm_measured_out_f32 *out, rm_stability_error_detail *detail);
int32_t rm_stability_deflection_amplification_point_load_u(rm_measured p, rm_measured_out *out, rm_stability_error_detail *detail);
int32_t rm_stability_deflection_amplification_point_load_f32_u(rm_measured_f32 p, rm_measured_out_f32 *out, rm_stability_error_detail *detail);
int32_t rm_stability_deflection_amplification_fixed_uniform_load_u(rm_measured p, rm_measured_out *out, rm_stability_error_detail *detail);
int32_t rm_stability_deflection_amplification_fixed_uniform_load_f32_u(rm_measured_f32 p, rm_measured_out_f32 *out, rm_stability_error_detail *detail);
int32_t rm_stability_deflection_amplification_fixed_point_load_u(rm_measured p, rm_measured_out *out, rm_stability_error_detail *detail);
int32_t rm_stability_deflection_amplification_fixed_point_load_f32_u(rm_measured_f32 p, rm_measured_out_f32 *out, rm_stability_error_detail *detail);
int32_t rm_stability_euler_load_u(rm_measured e, rm_measured i, rm_measured l_eff, rm_measured_out *out, rm_stability_error_detail *detail);
int32_t rm_stability_euler_load_f32_u(rm_measured_f32 e, rm_measured_f32 i, rm_measured_f32 l_eff, rm_measured_out_f32 *out, rm_stability_error_detail *detail);
int32_t rm_stability_euler_stress_u(rm_measured e, rm_measured slenderness, rm_measured_out *out, rm_stability_error_detail *detail);
int32_t rm_stability_euler_stress_f32_u(rm_measured_f32 e, rm_measured_f32 slenderness, rm_measured_out_f32 *out, rm_stability_error_detail *detail);
int32_t rm_stability_euler_slenderness_u(rm_measured e, rm_measured stress, rm_measured_out *out, rm_stability_error_detail *detail);
int32_t rm_stability_euler_slenderness_f32_u(rm_measured_f32 e, rm_measured_f32 stress, rm_measured_out_f32 *out, rm_stability_error_detail *detail);
int32_t rm_stability_stepped_column_factor_u(rm_measured e, rm_measured i1, rm_measured l1, rm_measured n1, rm_measured i2, rm_measured l2, rm_measured n2, rm_measured_out *out, rm_stability_error_detail *detail);
int32_t rm_stability_stepped_column_factor_f32_u(rm_measured_f32 e, rm_measured_f32 i1, rm_measured_f32 l1, rm_measured_f32 n1, rm_measured_f32 i2, rm_measured_f32 l2, rm_measured_f32 n2, rm_measured_out_f32 *out, rm_stability_error_detail *detail);
int32_t rm_stability_euler_load_foundation_u(rm_measured e, rm_measured i, rm_measured l, rm_measured k_f, rm_measured_out *out_k, rm_measured_out *out_m, rm_stability_error_detail *detail);
int32_t rm_stability_euler_load_foundation_f32_u(rm_measured_f32 e, rm_measured_f32 i, rm_measured_f32 l, rm_measured_f32 k_f, rm_measured_out_f32 *out_k, rm_measured_out_f32 *out_m, rm_stability_error_detail *detail);
int32_t rm_stability_johnson_transition_u(rm_measured yield_stress, rm_measured e, rm_measured_out *out, rm_stability_error_detail *detail);
int32_t rm_stability_johnson_transition_f32_u(rm_measured_f32 yield_stress, rm_measured_f32 e, rm_measured_out_f32 *out, rm_stability_error_detail *detail);
int32_t rm_stability_johnson_stress_u(rm_measured yield_stress, rm_measured e, rm_measured slenderness, rm_measured_out *out, rm_stability_error_detail *detail);
int32_t rm_stability_johnson_stress_f32_u(rm_measured_f32 yield_stress, rm_measured_f32 e, rm_measured_f32 slenderness, rm_measured_out_f32 *out, rm_stability_error_detail *detail);
int32_t rm_stability_rankine_stress_u(rm_measured yield_stress, rm_measured e, rm_measured slenderness, rm_measured_out *out, rm_stability_error_detail *detail);
int32_t rm_stability_rankine_stress_f32_u(rm_measured_f32 yield_stress, rm_measured_f32 e, rm_measured_f32 slenderness, rm_measured_out_f32 *out, rm_stability_error_detail *detail);
int32_t rm_stability_tangent_modulus_u(rm_measured e, rm_measured sigma_02, rm_measured n, rm_measured sigma, rm_measured_out *out, rm_stability_error_detail *detail);
int32_t rm_stability_tangent_modulus_f32_u(rm_measured_f32 e, rm_measured_f32 sigma_02, rm_measured_f32 n, rm_measured_f32 sigma, rm_measured_out_f32 *out, rm_stability_error_detail *detail);
int32_t rm_stability_tangent_modulus_stress_u(rm_measured e, rm_measured sigma_02, rm_measured n, rm_measured slenderness, rm_measured_out *out, rm_stability_error_detail *detail);
int32_t rm_stability_tangent_modulus_stress_f32_u(rm_measured_f32 e, rm_measured_f32 sigma_02, rm_measured_f32 n, rm_measured_f32 slenderness, rm_measured_out_f32 *out, rm_stability_error_detail *detail);
int32_t rm_stability_ltb_moment_u(rm_measured e, rm_measured g, rm_measured iy, rm_measured j, rm_measured cw, rm_measured l, rm_measured k, rm_measured kw, rm_measured_out *out, rm_stability_error_detail *detail);
int32_t rm_stability_ltb_moment_f32_u(rm_measured_f32 e, rm_measured_f32 g, rm_measured_f32 iy, rm_measured_f32 j, rm_measured_f32 cw, rm_measured_f32 l, rm_measured_f32 k, rm_measured_f32 kw, rm_measured_out_f32 *out, rm_stability_error_detail *detail);
int32_t rm_stability_ltb_length_u(rm_measured e, rm_measured g, rm_measured iy, rm_measured j, rm_measured cw, rm_measured m, rm_measured_out *out, rm_stability_error_detail *detail);
int32_t rm_stability_ltb_length_f32_u(rm_measured_f32 e, rm_measured_f32 g, rm_measured_f32 iy, rm_measured_f32 j, rm_measured_f32 cw, rm_measured_f32 m, rm_measured_out_f32 *out, rm_stability_error_detail *detail);
int32_t rm_stability_ltb_moment_monosymmetric_u(rm_measured e, rm_measured g, rm_measured iy, rm_measured j, rm_measured cw, rm_measured beta_x, rm_measured l, rm_measured_out *out, rm_stability_error_detail *detail);
int32_t rm_stability_ltb_moment_monosymmetric_f32_u(rm_measured_f32 e, rm_measured_f32 g, rm_measured_f32 iy, rm_measured_f32 j, rm_measured_f32 cw, rm_measured_f32 beta_x, rm_measured_f32 l, rm_measured_out_f32 *out, rm_stability_error_detail *detail);
int32_t rm_stability_plate_k_compression_u(rm_measured alpha, rm_measured_out *out_k, rm_measured_out *out_m, rm_stability_error_detail *detail);
int32_t rm_stability_plate_k_compression_f32_u(rm_measured_f32 alpha, rm_measured_out_f32 *out_k, rm_measured_out_f32 *out_m, rm_stability_error_detail *detail);
int32_t rm_stability_plate_k_biaxial_u(rm_measured alpha, rm_measured phi, rm_measured_out *out_k, rm_measured_out *out_m, rm_stability_error_detail *detail);
int32_t rm_stability_plate_k_biaxial_f32_u(rm_measured_f32 alpha, rm_measured_f32 phi, rm_measured_out_f32 *out_k, rm_measured_out_f32 *out_m, rm_stability_error_detail *detail);
int32_t rm_stability_plate_k_compression_clamped_u(rm_measured alpha, rm_measured_out *out_k, rm_measured_out *out_m, rm_stability_error_detail *detail);
int32_t rm_stability_plate_k_compression_clamped_f32_u(rm_measured_f32 alpha, rm_measured_out_f32 *out_k, rm_measured_out_f32 *out_m, rm_stability_error_detail *detail);
int32_t rm_stability_plate_k_compression_free_edge_u(rm_measured alpha, rm_measured nu, rm_measured_out *out, rm_stability_error_detail *detail);
int32_t rm_stability_plate_k_compression_free_edge_f32_u(rm_measured_f32 alpha, rm_measured_f32 nu, rm_measured_out_f32 *out, rm_stability_error_detail *detail);
int32_t rm_stability_plate_critical_stress_u(rm_measured k, rm_measured e, rm_measured nu, rm_measured t, rm_measured b, rm_measured_out *out, rm_stability_error_detail *detail);
int32_t rm_stability_plate_critical_stress_f32_u(rm_measured_f32 k, rm_measured_f32 e, rm_measured_f32 nu, rm_measured_f32 t, rm_measured_f32 b, rm_measured_out_f32 *out, rm_stability_error_detail *detail);
int32_t rm_stability_secant_max_stress_u(rm_measured sigma, rm_measured e, rm_measured slenderness, rm_measured ecc, rm_measured_out *out, rm_stability_error_detail *detail);
int32_t rm_stability_secant_max_stress_f32_u(rm_measured_f32 sigma, rm_measured_f32 e, rm_measured_f32 slenderness, rm_measured_f32 ecc, rm_measured_out_f32 *out, rm_stability_error_detail *detail);
int32_t rm_stability_secant_yield_stress_u(rm_measured yield_stress, rm_measured e, rm_measured slenderness, rm_measured ecc, rm_measured_out *out, rm_stability_error_detail *detail);
int32_t rm_stability_secant_yield_stress_f32_u(rm_measured_f32 yield_stress, rm_measured_f32 e, rm_measured_f32 slenderness, rm_measured_f32 ecc, rm_measured_out_f32 *out, rm_stability_error_detail *detail);
int32_t rm_stability_secant_max_stress_unequal_u(rm_measured sigma, rm_measured e, rm_measured slenderness, rm_measured ecc_a, rm_measured ecc_b, rm_measured_out *out, rm_stability_error_detail *detail);
int32_t rm_stability_secant_max_stress_unequal_f32_u(rm_measured_f32 sigma, rm_measured_f32 e, rm_measured_f32 slenderness, rm_measured_f32 ecc_a, rm_measured_f32 ecc_b, rm_measured_out_f32 *out, rm_stability_error_detail *detail);
int32_t rm_stability_secant_yield_stress_unequal_u(rm_measured yield_stress, rm_measured e, rm_measured slenderness, rm_measured ecc_a, rm_measured ecc_b, rm_measured_out *out, rm_stability_error_detail *detail);
int32_t rm_stability_secant_yield_stress_unequal_f32_u(rm_measured_f32 yield_stress, rm_measured_f32 e, rm_measured_f32 slenderness, rm_measured_f32 ecc_a, rm_measured_f32 ecc_b, rm_measured_out_f32 *out, rm_stability_error_detail *detail);
int32_t rm_stability_flexural_torsional_symmetric_u(rm_measured py, rm_measured pz, rm_measured h, rm_measured_out *out, rm_stability_error_detail *detail);
int32_t rm_stability_flexural_torsional_symmetric_f32_u(rm_measured_f32 py, rm_measured_f32 pz, rm_measured_f32 h, rm_measured_out_f32 *out, rm_stability_error_detail *detail);
int32_t rm_stability_flexural_torsional_load_u(rm_measured px, rm_measured py, rm_measured pz, rm_measured x0, rm_measured y0, rm_measured r0, rm_measured_out *out, rm_stability_error_detail *detail);
int32_t rm_stability_flexural_torsional_load_f32_u(rm_measured_f32 px, rm_measured_f32 py, rm_measured_f32 pz, rm_measured_f32 x0, rm_measured_f32 y0, rm_measured_f32 r0, rm_measured_out_f32 *out, rm_stability_error_detail *detail);
int32_t rm_stability_torsional_load_u(rm_measured e, rm_measured g, rm_measured j, rm_measured cw, rm_measured l_z, rm_measured r0, rm_measured_out *out, rm_stability_error_detail *detail);
int32_t rm_stability_torsional_load_f32_u(rm_measured_f32 e, rm_measured_f32 g, rm_measured_f32 j, rm_measured_f32 cw, rm_measured_f32 l_z, rm_measured_f32 r0, rm_measured_out_f32 *out, rm_stability_error_detail *detail);
/* END GENERATED MEASURED DECLARATIONS */

#ifdef __cplusplus
}
#endif
#endif
