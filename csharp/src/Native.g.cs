// Generated from capi/include/ricemath_stability.h.
using System;
using System.Runtime.InteropServices;

namespace RiceMath.Stability;

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct Detail
{
    public int Code;
    public uint Set;
    public ulong Expected;
    public ulong Found;
    public ulong Index;
    public double ExpectedValue;
    public double FoundValue;
    public fixed byte Field[32];
    public fixed byte Reason[128];
}

internal static partial class Native
{
    [LibraryImport(Name, EntryPoint = "rm_stability_euler_load")]
    internal static partial int rm_stability_euler_load(double e, double i, double lEff, out double result, ref Detail detail);

    [LibraryImport(Name, EntryPoint = "rm_stability_euler_load_f32")]
    internal static partial int rm_stability_euler_load_f32(float e, float i, float lEff, out float result, ref Detail detail);

    [LibraryImport(Name, EntryPoint = "rm_stability_euler_stress")]
    internal static partial int rm_stability_euler_stress(double e, double slenderness, out double result, ref Detail detail);

    [LibraryImport(Name, EntryPoint = "rm_stability_euler_stress_f32")]
    internal static partial int rm_stability_euler_stress_f32(float e, float slenderness, out float result, ref Detail detail);

    [LibraryImport(Name, EntryPoint = "rm_stability_euler_slenderness")]
    internal static partial int rm_stability_euler_slenderness(double e, double stress, out double result, ref Detail detail);

    [LibraryImport(Name, EntryPoint = "rm_stability_euler_slenderness_f32")]
    internal static partial int rm_stability_euler_slenderness_f32(float e, float stress, out float result, ref Detail detail);

    [LibraryImport(Name, EntryPoint = "rm_stability_secant_max_stress")]
    internal static partial int rm_stability_secant_max_stress(double sigma, double e, double slenderness, double ecc, out double result, ref Detail detail);

    [LibraryImport(Name, EntryPoint = "rm_stability_secant_max_stress_f32")]
    internal static partial int rm_stability_secant_max_stress_f32(float sigma, float e, float slenderness, float ecc, out float result, ref Detail detail);

    [LibraryImport(Name, EntryPoint = "rm_stability_secant_yield_stress")]
    internal static partial int rm_stability_secant_yield_stress(double yieldStress, double e, double slenderness, double ecc, out double result, ref Detail detail);

    [LibraryImport(Name, EntryPoint = "rm_stability_secant_yield_stress_f32")]
    internal static partial int rm_stability_secant_yield_stress_f32(float yieldStress, float e, float slenderness, float ecc, out float result, ref Detail detail);

    [LibraryImport(Name, EntryPoint = "rm_stability_johnson_transition")]
    internal static partial int rm_stability_johnson_transition(double yieldStress, double e, out double result, ref Detail detail);

    [LibraryImport(Name, EntryPoint = "rm_stability_johnson_transition_f32")]
    internal static partial int rm_stability_johnson_transition_f32(float yieldStress, float e, out float result, ref Detail detail);

    [LibraryImport(Name, EntryPoint = "rm_stability_johnson_stress")]
    internal static partial int rm_stability_johnson_stress(double yieldStress, double e, double slenderness, out double result, ref Detail detail);

    [LibraryImport(Name, EntryPoint = "rm_stability_johnson_stress_f32")]
    internal static partial int rm_stability_johnson_stress_f32(float yieldStress, float e, float slenderness, out float result, ref Detail detail);

    [LibraryImport(Name, EntryPoint = "rm_stability_rankine_stress")]
    internal static partial int rm_stability_rankine_stress(double yieldStress, double e, double slenderness, out double result, ref Detail detail);

    [LibraryImport(Name, EntryPoint = "rm_stability_rankine_stress_f32")]
    internal static partial int rm_stability_rankine_stress_f32(float yieldStress, float e, float slenderness, out float result, ref Detail detail);

    [LibraryImport(Name, EntryPoint = "rm_stability_k_braced")]
    internal static partial int rm_stability_k_braced(double ga, double gb, out double result, ref Detail detail);

    [LibraryImport(Name, EntryPoint = "rm_stability_k_braced_f32")]
    internal static partial int rm_stability_k_braced_f32(float ga, float gb, out float result, ref Detail detail);

    [LibraryImport(Name, EntryPoint = "rm_stability_k_sway")]
    internal static partial int rm_stability_k_sway(double ga, double gb, out double result, ref Detail detail);

    [LibraryImport(Name, EntryPoint = "rm_stability_k_sway_f32")]
    internal static partial int rm_stability_k_sway_f32(float ga, float gb, out float result, ref Detail detail);

    [LibraryImport(Name, EntryPoint = "rm_stability_torsional_load")]
    internal static partial int rm_stability_torsional_load(double e, double g, double j, double cw, double lZ, double r0, out double result, ref Detail detail);

    [LibraryImport(Name, EntryPoint = "rm_stability_torsional_load_f32")]
    internal static partial int rm_stability_torsional_load_f32(float e, float g, float j, float cw, float lZ, float r0, out float result, ref Detail detail);

    [LibraryImport(Name, EntryPoint = "rm_stability_flexural_torsional_symmetric")]
    internal static partial int rm_stability_flexural_torsional_symmetric(double py, double pz, double h, out double result, ref Detail detail);

    [LibraryImport(Name, EntryPoint = "rm_stability_flexural_torsional_symmetric_f32")]
    internal static partial int rm_stability_flexural_torsional_symmetric_f32(float py, float pz, float h, out float result, ref Detail detail);

    [LibraryImport(Name, EntryPoint = "rm_stability_flexural_torsional_load")]
    internal static partial int rm_stability_flexural_torsional_load(double px, double py, double pz, double x0, double y0, double r0, out double result, ref Detail detail);

    [LibraryImport(Name, EntryPoint = "rm_stability_flexural_torsional_load_f32")]
    internal static partial int rm_stability_flexural_torsional_load_f32(float px, float py, float pz, float x0, float y0, float r0, out float result, ref Detail detail);

    [LibraryImport(Name, EntryPoint = "rm_stability_ltb_moment")]
    internal static partial int rm_stability_ltb_moment(double e, double g, double iy, double j, double cw, double l, double k, double kw, out double result, ref Detail detail);

    [LibraryImport(Name, EntryPoint = "rm_stability_ltb_moment_f32")]
    internal static partial int rm_stability_ltb_moment_f32(float e, float g, float iy, float j, float cw, float l, float k, float kw, out float result, ref Detail detail);

    [LibraryImport(Name, EntryPoint = "rm_stability_ltb_length")]
    internal static partial int rm_stability_ltb_length(double e, double g, double iy, double j, double cw, double m, out double result, ref Detail detail);

    [LibraryImport(Name, EntryPoint = "rm_stability_ltb_length_f32")]
    internal static partial int rm_stability_ltb_length_f32(float e, float g, float iy, float j, float cw, float m, out float result, ref Detail detail);

    [LibraryImport(Name, EntryPoint = "rm_stability_plate_k_compression")]
    internal static partial int rm_stability_plate_k_compression(double alpha, out double first, out double second, ref Detail detail);

    [LibraryImport(Name, EntryPoint = "rm_stability_plate_k_compression_f32")]
    internal static partial int rm_stability_plate_k_compression_f32(float alpha, out float first, out float second, ref Detail detail);

    [LibraryImport(Name, EntryPoint = "rm_stability_plate_k_biaxial")]
    internal static partial int rm_stability_plate_k_biaxial(double alpha, double phi, out double first, out double second, ref Detail detail);

    [LibraryImport(Name, EntryPoint = "rm_stability_plate_k_biaxial_f32")]
    internal static partial int rm_stability_plate_k_biaxial_f32(float alpha, float phi, out float first, out float second, ref Detail detail);

    [LibraryImport(Name, EntryPoint = "rm_stability_plate_critical_stress")]
    internal static partial int rm_stability_plate_critical_stress(double k, double e, double nu, double t, double b, out double result, ref Detail detail);

    [LibraryImport(Name, EntryPoint = "rm_stability_plate_critical_stress_f32")]
    internal static partial int rm_stability_plate_critical_stress_f32(float k, float e, float nu, float t, float b, out float result, ref Detail detail);

    [LibraryImport(Name, EntryPoint = "rm_stability_amplification_uniform_load")]
    internal static partial int rm_stability_amplification_uniform_load(double p, out double result, ref Detail detail);

    [LibraryImport(Name, EntryPoint = "rm_stability_amplification_uniform_load_f32")]
    internal static partial int rm_stability_amplification_uniform_load_f32(float p, out float result, ref Detail detail);

    [LibraryImport(Name, EntryPoint = "rm_stability_amplification_point_load")]
    internal static partial int rm_stability_amplification_point_load(double p, out double result, ref Detail detail);

    [LibraryImport(Name, EntryPoint = "rm_stability_amplification_point_load_f32")]
    internal static partial int rm_stability_amplification_point_load_f32(float p, out float result, ref Detail detail);

    [LibraryImport(Name, EntryPoint = "rm_stability_amplification_end_moments")]
    internal static partial int rm_stability_amplification_end_moments(double p, double beta, out double result, ref Detail detail);

    [LibraryImport(Name, EntryPoint = "rm_stability_amplification_end_moments_f32")]
    internal static partial int rm_stability_amplification_end_moments_f32(float p, float beta, out float result, ref Detail detail);

    [LibraryImport(Name, EntryPoint = "rm_stability_error_kind")]
    internal static partial int rm_stability_error_kind(int code);

    [LibraryImport(Name, EntryPoint = "rm_stability_error_kind_name")]
    internal static partial IntPtr rm_stability_error_kind_name(int code);

    [LibraryImport(Name, EntryPoint = "rm_stability_version")]
    internal static partial IntPtr rm_stability_version();

    [LibraryImport(Name, EntryPoint = "rm_stability_stepped_column_factor")]
    internal static partial int rm_stability_stepped_column_factor(double e, double i1, double l1, double n1, double i2, double l2, double n2, out double result, ref Detail detail);

    [LibraryImport(Name, EntryPoint = "rm_stability_stepped_column_factor_f32")]
    internal static partial int rm_stability_stepped_column_factor_f32(float e, float i1, float l1, float n1, float i2, float l2, float n2, out float result, ref Detail detail);

    [LibraryImport(Name, EntryPoint = "rm_stability_euler_load_foundation")]
    internal static partial int rm_stability_euler_load_foundation(double e, double i, double l, double kF, out double first, out double second, ref Detail detail);

    [LibraryImport(Name, EntryPoint = "rm_stability_euler_load_foundation_f32")]
    internal static partial int rm_stability_euler_load_foundation_f32(float e, float i, float l, float kF, out float first, out float second, ref Detail detail);

    [LibraryImport(Name, EntryPoint = "rm_stability_secant_max_stress_unequal")]
    internal static partial int rm_stability_secant_max_stress_unequal(double sigma, double e, double slenderness, double eccA, double eccB, out double result, ref Detail detail);

    [LibraryImport(Name, EntryPoint = "rm_stability_secant_max_stress_unequal_f32")]
    internal static partial int rm_stability_secant_max_stress_unequal_f32(float sigma, float e, float slenderness, float eccA, float eccB, out float result, ref Detail detail);

    [LibraryImport(Name, EntryPoint = "rm_stability_secant_yield_stress_unequal")]
    internal static partial int rm_stability_secant_yield_stress_unequal(double yieldStress, double e, double slenderness, double eccA, double eccB, out double result, ref Detail detail);

    [LibraryImport(Name, EntryPoint = "rm_stability_secant_yield_stress_unequal_f32")]
    internal static partial int rm_stability_secant_yield_stress_unequal_f32(float yieldStress, float e, float slenderness, float eccA, float eccB, out float result, ref Detail detail);

    [LibraryImport(Name, EntryPoint = "rm_stability_g_for_k_braced")]
    internal static partial int rm_stability_g_for_k_braced(double k, double gb, out double result, ref Detail detail);

    [LibraryImport(Name, EntryPoint = "rm_stability_g_for_k_braced_f32")]
    internal static partial int rm_stability_g_for_k_braced_f32(float k, float gb, out float result, ref Detail detail);

    [LibraryImport(Name, EntryPoint = "rm_stability_g_for_k_sway")]
    internal static partial int rm_stability_g_for_k_sway(double k, double gb, out double result, ref Detail detail);

    [LibraryImport(Name, EntryPoint = "rm_stability_g_for_k_sway_f32")]
    internal static partial int rm_stability_g_for_k_sway_f32(float k, float gb, out float result, ref Detail detail);

    [LibraryImport(Name, EntryPoint = "rm_stability_stability_functions")]
    internal static partial int rm_stability_stability_functions(double p, out double first, out double second, ref Detail detail);

    [LibraryImport(Name, EntryPoint = "rm_stability_stability_functions_f32")]
    internal static partial int rm_stability_stability_functions_f32(float p, out float first, out float second, ref Detail detail);

    [LibraryImport(Name, EntryPoint = "rm_stability_amplification_fixed_uniform_end")]
    internal static partial int rm_stability_amplification_fixed_uniform_end(double p, out double result, ref Detail detail);

    [LibraryImport(Name, EntryPoint = "rm_stability_amplification_fixed_uniform_end_f32")]
    internal static partial int rm_stability_amplification_fixed_uniform_end_f32(float p, out float result, ref Detail detail);

    [LibraryImport(Name, EntryPoint = "rm_stability_amplification_fixed_uniform_mid")]
    internal static partial int rm_stability_amplification_fixed_uniform_mid(double p, out double result, ref Detail detail);

    [LibraryImport(Name, EntryPoint = "rm_stability_amplification_fixed_uniform_mid_f32")]
    internal static partial int rm_stability_amplification_fixed_uniform_mid_f32(float p, out float result, ref Detail detail);

    [LibraryImport(Name, EntryPoint = "rm_stability_amplification_fixed_point_load")]
    internal static partial int rm_stability_amplification_fixed_point_load(double p, out double result, ref Detail detail);

    [LibraryImport(Name, EntryPoint = "rm_stability_amplification_fixed_point_load_f32")]
    internal static partial int rm_stability_amplification_fixed_point_load_f32(float p, out float result, ref Detail detail);

    [LibraryImport(Name, EntryPoint = "rm_stability_deflection_amplification_uniform_load")]
    internal static partial int rm_stability_deflection_amplification_uniform_load(double p, out double result, ref Detail detail);

    [LibraryImport(Name, EntryPoint = "rm_stability_deflection_amplification_uniform_load_f32")]
    internal static partial int rm_stability_deflection_amplification_uniform_load_f32(float p, out float result, ref Detail detail);

    [LibraryImport(Name, EntryPoint = "rm_stability_deflection_amplification_point_load")]
    internal static partial int rm_stability_deflection_amplification_point_load(double p, out double result, ref Detail detail);

    [LibraryImport(Name, EntryPoint = "rm_stability_deflection_amplification_point_load_f32")]
    internal static partial int rm_stability_deflection_amplification_point_load_f32(float p, out float result, ref Detail detail);

    [LibraryImport(Name, EntryPoint = "rm_stability_deflection_amplification_fixed_uniform_load")]
    internal static partial int rm_stability_deflection_amplification_fixed_uniform_load(double p, out double result, ref Detail detail);

    [LibraryImport(Name, EntryPoint = "rm_stability_deflection_amplification_fixed_uniform_load_f32")]
    internal static partial int rm_stability_deflection_amplification_fixed_uniform_load_f32(float p, out float result, ref Detail detail);

    [LibraryImport(Name, EntryPoint = "rm_stability_deflection_amplification_fixed_point_load")]
    internal static partial int rm_stability_deflection_amplification_fixed_point_load(double p, out double result, ref Detail detail);

    [LibraryImport(Name, EntryPoint = "rm_stability_deflection_amplification_fixed_point_load_f32")]
    internal static partial int rm_stability_deflection_amplification_fixed_point_load_f32(float p, out float result, ref Detail detail);

    [LibraryImport(Name, EntryPoint = "rm_stability_tangent_modulus")]
    internal static partial int rm_stability_tangent_modulus(double e, double sigma02, double n, double sigma, out double result, ref Detail detail);

    [LibraryImport(Name, EntryPoint = "rm_stability_tangent_modulus_f32")]
    internal static partial int rm_stability_tangent_modulus_f32(float e, float sigma02, float n, float sigma, out float result, ref Detail detail);

    [LibraryImport(Name, EntryPoint = "rm_stability_tangent_modulus_stress")]
    internal static partial int rm_stability_tangent_modulus_stress(double e, double sigma02, double n, double slenderness, out double result, ref Detail detail);

    [LibraryImport(Name, EntryPoint = "rm_stability_tangent_modulus_stress_f32")]
    internal static partial int rm_stability_tangent_modulus_stress_f32(float e, float sigma02, float n, float slenderness, out float result, ref Detail detail);

    [LibraryImport(Name, EntryPoint = "rm_stability_ltb_moment_monosymmetric")]
    internal static partial int rm_stability_ltb_moment_monosymmetric(double e, double g, double iy, double j, double cw, double betaX, double l, out double result, ref Detail detail);

    [LibraryImport(Name, EntryPoint = "rm_stability_ltb_moment_monosymmetric_f32")]
    internal static partial int rm_stability_ltb_moment_monosymmetric_f32(float e, float g, float iy, float j, float cw, float betaX, float l, out float result, ref Detail detail);

    [LibraryImport(Name, EntryPoint = "rm_stability_plate_k_compression_clamped")]
    internal static partial int rm_stability_plate_k_compression_clamped(double alpha, out double first, out double second, ref Detail detail);

    [LibraryImport(Name, EntryPoint = "rm_stability_plate_k_compression_clamped_f32")]
    internal static partial int rm_stability_plate_k_compression_clamped_f32(float alpha, out float first, out float second, ref Detail detail);

    [LibraryImport(Name, EntryPoint = "rm_stability_plate_k_compression_free_edge")]
    internal static partial int rm_stability_plate_k_compression_free_edge(double alpha, double nu, out double result, ref Detail detail);

    [LibraryImport(Name, EntryPoint = "rm_stability_plate_k_compression_free_edge_f32")]
    internal static partial int rm_stability_plate_k_compression_free_edge_f32(float alpha, float nu, out float result, ref Detail detail);
}
