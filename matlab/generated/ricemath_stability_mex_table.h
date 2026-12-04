static int32_t call_euler_load(const double *a, double *out,
    rm_stability_error_detail *detail) {
    double v0 = 0;
    int32_t code = rm_stability_euler_load((double)a[0], (double)a[1], (double)a[2], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t call_euler_load_f32(const double *a, double *out,
    rm_stability_error_detail *detail) {
    float v0 = 0;
    int32_t code = rm_stability_euler_load_f32((float)a[0], (float)a[1], (float)a[2], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t call_euler_stress(const double *a, double *out,
    rm_stability_error_detail *detail) {
    double v0 = 0;
    int32_t code = rm_stability_euler_stress((double)a[0], (double)a[1], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t call_euler_stress_f32(const double *a, double *out,
    rm_stability_error_detail *detail) {
    float v0 = 0;
    int32_t code = rm_stability_euler_stress_f32((float)a[0], (float)a[1], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t call_euler_slenderness(const double *a, double *out,
    rm_stability_error_detail *detail) {
    double v0 = 0;
    int32_t code = rm_stability_euler_slenderness((double)a[0], (double)a[1], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t call_euler_slenderness_f32(const double *a, double *out,
    rm_stability_error_detail *detail) {
    float v0 = 0;
    int32_t code = rm_stability_euler_slenderness_f32((float)a[0], (float)a[1], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t call_secant_max_stress(const double *a, double *out,
    rm_stability_error_detail *detail) {
    double v0 = 0;
    int32_t code = rm_stability_secant_max_stress((double)a[0], (double)a[1], (double)a[2], (double)a[3], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t call_secant_max_stress_f32(const double *a, double *out,
    rm_stability_error_detail *detail) {
    float v0 = 0;
    int32_t code = rm_stability_secant_max_stress_f32((float)a[0], (float)a[1], (float)a[2], (float)a[3], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t call_secant_yield_stress(const double *a, double *out,
    rm_stability_error_detail *detail) {
    double v0 = 0;
    int32_t code = rm_stability_secant_yield_stress((double)a[0], (double)a[1], (double)a[2], (double)a[3], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t call_secant_yield_stress_f32(const double *a, double *out,
    rm_stability_error_detail *detail) {
    float v0 = 0;
    int32_t code = rm_stability_secant_yield_stress_f32((float)a[0], (float)a[1], (float)a[2], (float)a[3], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t call_johnson_transition(const double *a, double *out,
    rm_stability_error_detail *detail) {
    double v0 = 0;
    int32_t code = rm_stability_johnson_transition((double)a[0], (double)a[1], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t call_johnson_transition_f32(const double *a, double *out,
    rm_stability_error_detail *detail) {
    float v0 = 0;
    int32_t code = rm_stability_johnson_transition_f32((float)a[0], (float)a[1], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t call_johnson_stress(const double *a, double *out,
    rm_stability_error_detail *detail) {
    double v0 = 0;
    int32_t code = rm_stability_johnson_stress((double)a[0], (double)a[1], (double)a[2], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t call_johnson_stress_f32(const double *a, double *out,
    rm_stability_error_detail *detail) {
    float v0 = 0;
    int32_t code = rm_stability_johnson_stress_f32((float)a[0], (float)a[1], (float)a[2], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t call_rankine_stress(const double *a, double *out,
    rm_stability_error_detail *detail) {
    double v0 = 0;
    int32_t code = rm_stability_rankine_stress((double)a[0], (double)a[1], (double)a[2], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t call_rankine_stress_f32(const double *a, double *out,
    rm_stability_error_detail *detail) {
    float v0 = 0;
    int32_t code = rm_stability_rankine_stress_f32((float)a[0], (float)a[1], (float)a[2], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t call_k_braced(const double *a, double *out,
    rm_stability_error_detail *detail) {
    double v0 = 0;
    int32_t code = rm_stability_k_braced((double)a[0], (double)a[1], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t call_k_braced_f32(const double *a, double *out,
    rm_stability_error_detail *detail) {
    float v0 = 0;
    int32_t code = rm_stability_k_braced_f32((float)a[0], (float)a[1], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t call_k_sway(const double *a, double *out,
    rm_stability_error_detail *detail) {
    double v0 = 0;
    int32_t code = rm_stability_k_sway((double)a[0], (double)a[1], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t call_k_sway_f32(const double *a, double *out,
    rm_stability_error_detail *detail) {
    float v0 = 0;
    int32_t code = rm_stability_k_sway_f32((float)a[0], (float)a[1], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t call_torsional_load(const double *a, double *out,
    rm_stability_error_detail *detail) {
    double v0 = 0;
    int32_t code = rm_stability_torsional_load((double)a[0], (double)a[1], (double)a[2], (double)a[3], (double)a[4], (double)a[5], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t call_torsional_load_f32(const double *a, double *out,
    rm_stability_error_detail *detail) {
    float v0 = 0;
    int32_t code = rm_stability_torsional_load_f32((float)a[0], (float)a[1], (float)a[2], (float)a[3], (float)a[4], (float)a[5], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t call_flexural_torsional_symmetric(const double *a, double *out,
    rm_stability_error_detail *detail) {
    double v0 = 0;
    int32_t code = rm_stability_flexural_torsional_symmetric((double)a[0], (double)a[1], (double)a[2], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t call_flexural_torsional_symmetric_f32(const double *a, double *out,
    rm_stability_error_detail *detail) {
    float v0 = 0;
    int32_t code = rm_stability_flexural_torsional_symmetric_f32((float)a[0], (float)a[1], (float)a[2], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t call_flexural_torsional_load(const double *a, double *out,
    rm_stability_error_detail *detail) {
    double v0 = 0;
    int32_t code = rm_stability_flexural_torsional_load((double)a[0], (double)a[1], (double)a[2], (double)a[3], (double)a[4], (double)a[5], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t call_flexural_torsional_load_f32(const double *a, double *out,
    rm_stability_error_detail *detail) {
    float v0 = 0;
    int32_t code = rm_stability_flexural_torsional_load_f32((float)a[0], (float)a[1], (float)a[2], (float)a[3], (float)a[4], (float)a[5], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t call_ltb_moment(const double *a, double *out,
    rm_stability_error_detail *detail) {
    double v0 = 0;
    int32_t code = rm_stability_ltb_moment((double)a[0], (double)a[1], (double)a[2], (double)a[3], (double)a[4], (double)a[5], (double)a[6], (double)a[7], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t call_ltb_moment_f32(const double *a, double *out,
    rm_stability_error_detail *detail) {
    float v0 = 0;
    int32_t code = rm_stability_ltb_moment_f32((float)a[0], (float)a[1], (float)a[2], (float)a[3], (float)a[4], (float)a[5], (float)a[6], (float)a[7], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t call_ltb_length(const double *a, double *out,
    rm_stability_error_detail *detail) {
    double v0 = 0;
    int32_t code = rm_stability_ltb_length((double)a[0], (double)a[1], (double)a[2], (double)a[3], (double)a[4], (double)a[5], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t call_ltb_length_f32(const double *a, double *out,
    rm_stability_error_detail *detail) {
    float v0 = 0;
    int32_t code = rm_stability_ltb_length_f32((float)a[0], (float)a[1], (float)a[2], (float)a[3], (float)a[4], (float)a[5], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t call_plate_k_compression(const double *a, double *out,
    rm_stability_error_detail *detail) {
    double v0 = 0, v1 = 0;
    int32_t code = rm_stability_plate_k_compression((double)a[0], &v0, &v1, detail);
    out[0] = (double)v0;
    out[1] = (double)v1;
    return code;
}
static int32_t call_plate_k_compression_f32(const double *a, double *out,
    rm_stability_error_detail *detail) {
    float v0 = 0, v1 = 0;
    int32_t code = rm_stability_plate_k_compression_f32((float)a[0], &v0, &v1, detail);
    out[0] = (double)v0;
    out[1] = (double)v1;
    return code;
}
static int32_t call_plate_k_biaxial(const double *a, double *out,
    rm_stability_error_detail *detail) {
    double v0 = 0, v1 = 0;
    int32_t code = rm_stability_plate_k_biaxial((double)a[0], (double)a[1], &v0, &v1, detail);
    out[0] = (double)v0;
    out[1] = (double)v1;
    return code;
}
static int32_t call_plate_k_biaxial_f32(const double *a, double *out,
    rm_stability_error_detail *detail) {
    float v0 = 0, v1 = 0;
    int32_t code = rm_stability_plate_k_biaxial_f32((float)a[0], (float)a[1], &v0, &v1, detail);
    out[0] = (double)v0;
    out[1] = (double)v1;
    return code;
}
static int32_t call_plate_critical_stress(const double *a, double *out,
    rm_stability_error_detail *detail) {
    double v0 = 0;
    int32_t code = rm_stability_plate_critical_stress((double)a[0], (double)a[1], (double)a[2], (double)a[3], (double)a[4], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t call_plate_critical_stress_f32(const double *a, double *out,
    rm_stability_error_detail *detail) {
    float v0 = 0;
    int32_t code = rm_stability_plate_critical_stress_f32((float)a[0], (float)a[1], (float)a[2], (float)a[3], (float)a[4], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t call_amplification_uniform_load(const double *a, double *out,
    rm_stability_error_detail *detail) {
    double v0 = 0;
    int32_t code = rm_stability_amplification_uniform_load((double)a[0], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t call_amplification_uniform_load_f32(const double *a, double *out,
    rm_stability_error_detail *detail) {
    float v0 = 0;
    int32_t code = rm_stability_amplification_uniform_load_f32((float)a[0], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t call_amplification_point_load(const double *a, double *out,
    rm_stability_error_detail *detail) {
    double v0 = 0;
    int32_t code = rm_stability_amplification_point_load((double)a[0], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t call_amplification_point_load_f32(const double *a, double *out,
    rm_stability_error_detail *detail) {
    float v0 = 0;
    int32_t code = rm_stability_amplification_point_load_f32((float)a[0], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t call_amplification_end_moments(const double *a, double *out,
    rm_stability_error_detail *detail) {
    double v0 = 0;
    int32_t code = rm_stability_amplification_end_moments((double)a[0], (double)a[1], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t call_amplification_end_moments_f32(const double *a, double *out,
    rm_stability_error_detail *detail) {
    float v0 = 0;
    int32_t code = rm_stability_amplification_end_moments_f32((float)a[0], (float)a[1], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static const binding bindings[] = {
    {"euler_load", 3, 1, {"out"}, call_euler_load, call_euler_load_f32},
    {"euler_stress", 2, 1, {"out"}, call_euler_stress, call_euler_stress_f32},
    {"euler_slenderness", 2, 1, {"out"}, call_euler_slenderness, call_euler_slenderness_f32},
    {"secant_max_stress", 4, 1, {"out"}, call_secant_max_stress, call_secant_max_stress_f32},
    {"secant_yield_stress", 4, 1, {"out"}, call_secant_yield_stress, call_secant_yield_stress_f32},
    {"johnson_transition", 2, 1, {"out"}, call_johnson_transition, call_johnson_transition_f32},
    {"johnson_stress", 3, 1, {"out"}, call_johnson_stress, call_johnson_stress_f32},
    {"rankine_stress", 3, 1, {"out"}, call_rankine_stress, call_rankine_stress_f32},
    {"k_braced", 2, 1, {"out"}, call_k_braced, call_k_braced_f32},
    {"k_sway", 2, 1, {"out"}, call_k_sway, call_k_sway_f32},
    {"torsional_load", 6, 1, {"out"}, call_torsional_load, call_torsional_load_f32},
    {"flexural_torsional_symmetric", 3, 1, {"out"}, call_flexural_torsional_symmetric, call_flexural_torsional_symmetric_f32},
    {"flexural_torsional_load", 6, 1, {"out"}, call_flexural_torsional_load, call_flexural_torsional_load_f32},
    {"ltb_moment", 8, 1, {"out"}, call_ltb_moment, call_ltb_moment_f32},
    {"ltb_length", 6, 1, {"out"}, call_ltb_length, call_ltb_length_f32},
    {"plate_k_compression", 1, 2, {"out_k", "out_m"}, call_plate_k_compression, call_plate_k_compression_f32},
    {"plate_k_biaxial", 2, 2, {"out_k", "out_m"}, call_plate_k_biaxial, call_plate_k_biaxial_f32},
    {"plate_critical_stress", 5, 1, {"out"}, call_plate_critical_stress, call_plate_critical_stress_f32},
    {"amplification_uniform_load", 1, 1, {"out"}, call_amplification_uniform_load, call_amplification_uniform_load_f32},
    {"amplification_point_load", 1, 1, {"out"}, call_amplification_point_load, call_amplification_point_load_f32},
    {"amplification_end_moments", 2, 1, {"out"}, call_amplification_end_moments, call_amplification_end_moments_f32},
};
