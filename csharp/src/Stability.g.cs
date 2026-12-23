// Generated from capi/include/ricemath_stability.h.
namespace RiceMath.Stability;

/// <summary>Result of a plate coefficient function: coefficient and half-wave count.</summary>
public readonly record struct PlateResult<T>(T K, T M) where T : struct;

/// <summary>Result of the foundation function: critical load and mode number.</summary>
public readonly record struct FoundationResult<T>(T Load, T Mode) where T : struct;

/// <summary>Result of the stability functions: the two coefficients s and c.</summary>
public readonly record struct StabilityFunctionsResult<T>(T S, T C) where T : struct;

public static partial class Stability
{
    /// <summary>Calls <c>rm_stability_euler_load</c>.</summary>
    public static double EulerLoad(double e, double i, double lEff)
    {
        Detail detail = default;
        int code = Native.rm_stability_euler_load(e, i, lEff, out double result, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_stability_euler_load_f32</c>.</summary>
    public static float EulerLoad(float e, float i, float lEff)
    {
        Detail detail = default;
        int code = Native.rm_stability_euler_load_f32(e, i, lEff, out float result, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_stability_euler_stress</c>.</summary>
    public static double EulerStress(double e, double slenderness)
    {
        Detail detail = default;
        int code = Native.rm_stability_euler_stress(e, slenderness, out double result, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_stability_euler_stress_f32</c>.</summary>
    public static float EulerStress(float e, float slenderness)
    {
        Detail detail = default;
        int code = Native.rm_stability_euler_stress_f32(e, slenderness, out float result, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_stability_euler_slenderness</c>.</summary>
    public static double EulerSlenderness(double e, double stress)
    {
        Detail detail = default;
        int code = Native.rm_stability_euler_slenderness(e, stress, out double result, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_stability_euler_slenderness_f32</c>.</summary>
    public static float EulerSlenderness(float e, float stress)
    {
        Detail detail = default;
        int code = Native.rm_stability_euler_slenderness_f32(e, stress, out float result, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_stability_secant_max_stress</c>.</summary>
    public static double SecantMaxStress(double sigma, double e, double slenderness, double ecc)
    {
        Detail detail = default;
        int code = Native.rm_stability_secant_max_stress(sigma, e, slenderness, ecc, out double result, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_stability_secant_max_stress_f32</c>.</summary>
    public static float SecantMaxStress(float sigma, float e, float slenderness, float ecc)
    {
        Detail detail = default;
        int code = Native.rm_stability_secant_max_stress_f32(sigma, e, slenderness, ecc, out float result, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_stability_secant_yield_stress</c>.</summary>
    public static double SecantYieldStress(double yieldStress, double e, double slenderness, double ecc)
    {
        Detail detail = default;
        int code = Native.rm_stability_secant_yield_stress(yieldStress, e, slenderness, ecc, out double result, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_stability_secant_yield_stress_f32</c>.</summary>
    public static float SecantYieldStress(float yieldStress, float e, float slenderness, float ecc)
    {
        Detail detail = default;
        int code = Native.rm_stability_secant_yield_stress_f32(yieldStress, e, slenderness, ecc, out float result, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_stability_johnson_transition</c>.</summary>
    public static double JohnsonTransition(double yieldStress, double e)
    {
        Detail detail = default;
        int code = Native.rm_stability_johnson_transition(yieldStress, e, out double result, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_stability_johnson_transition_f32</c>.</summary>
    public static float JohnsonTransition(float yieldStress, float e)
    {
        Detail detail = default;
        int code = Native.rm_stability_johnson_transition_f32(yieldStress, e, out float result, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_stability_johnson_stress</c>.</summary>
    public static double JohnsonStress(double yieldStress, double e, double slenderness)
    {
        Detail detail = default;
        int code = Native.rm_stability_johnson_stress(yieldStress, e, slenderness, out double result, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_stability_johnson_stress_f32</c>.</summary>
    public static float JohnsonStress(float yieldStress, float e, float slenderness)
    {
        Detail detail = default;
        int code = Native.rm_stability_johnson_stress_f32(yieldStress, e, slenderness, out float result, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_stability_rankine_stress</c>.</summary>
    public static double RankineStress(double yieldStress, double e, double slenderness)
    {
        Detail detail = default;
        int code = Native.rm_stability_rankine_stress(yieldStress, e, slenderness, out double result, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_stability_rankine_stress_f32</c>.</summary>
    public static float RankineStress(float yieldStress, float e, float slenderness)
    {
        Detail detail = default;
        int code = Native.rm_stability_rankine_stress_f32(yieldStress, e, slenderness, out float result, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_stability_k_braced</c>.</summary>
    public static double KBraced(double ga, double gb)
    {
        Detail detail = default;
        int code = Native.rm_stability_k_braced(ga, gb, out double result, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_stability_k_braced_f32</c>.</summary>
    public static float KBraced(float ga, float gb)
    {
        Detail detail = default;
        int code = Native.rm_stability_k_braced_f32(ga, gb, out float result, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_stability_k_sway</c>.</summary>
    public static double KSway(double ga, double gb)
    {
        Detail detail = default;
        int code = Native.rm_stability_k_sway(ga, gb, out double result, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_stability_k_sway_f32</c>.</summary>
    public static float KSway(float ga, float gb)
    {
        Detail detail = default;
        int code = Native.rm_stability_k_sway_f32(ga, gb, out float result, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_stability_torsional_load</c>.</summary>
    public static double TorsionalLoad(double e, double g, double j, double cw, double lZ, double r0)
    {
        Detail detail = default;
        int code = Native.rm_stability_torsional_load(e, g, j, cw, lZ, r0, out double result, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_stability_torsional_load_f32</c>.</summary>
    public static float TorsionalLoad(float e, float g, float j, float cw, float lZ, float r0)
    {
        Detail detail = default;
        int code = Native.rm_stability_torsional_load_f32(e, g, j, cw, lZ, r0, out float result, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_stability_flexural_torsional_symmetric</c>.</summary>
    public static double FlexuralTorsionalSymmetric(double py, double pz, double h)
    {
        Detail detail = default;
        int code = Native.rm_stability_flexural_torsional_symmetric(py, pz, h, out double result, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_stability_flexural_torsional_symmetric_f32</c>.</summary>
    public static float FlexuralTorsionalSymmetric(float py, float pz, float h)
    {
        Detail detail = default;
        int code = Native.rm_stability_flexural_torsional_symmetric_f32(py, pz, h, out float result, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_stability_flexural_torsional_load</c>.</summary>
    public static double FlexuralTorsionalLoad(double px, double py, double pz, double x0, double y0, double r0)
    {
        Detail detail = default;
        int code = Native.rm_stability_flexural_torsional_load(px, py, pz, x0, y0, r0, out double result, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_stability_flexural_torsional_load_f32</c>.</summary>
    public static float FlexuralTorsionalLoad(float px, float py, float pz, float x0, float y0, float r0)
    {
        Detail detail = default;
        int code = Native.rm_stability_flexural_torsional_load_f32(px, py, pz, x0, y0, r0, out float result, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_stability_ltb_moment</c>.</summary>
    public static double LtbMoment(double e, double g, double iy, double j, double cw, double l, double k, double kw)
    {
        Detail detail = default;
        int code = Native.rm_stability_ltb_moment(e, g, iy, j, cw, l, k, kw, out double result, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_stability_ltb_moment_f32</c>.</summary>
    public static float LtbMoment(float e, float g, float iy, float j, float cw, float l, float k, float kw)
    {
        Detail detail = default;
        int code = Native.rm_stability_ltb_moment_f32(e, g, iy, j, cw, l, k, kw, out float result, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_stability_ltb_length</c>.</summary>
    public static double LtbLength(double e, double g, double iy, double j, double cw, double m)
    {
        Detail detail = default;
        int code = Native.rm_stability_ltb_length(e, g, iy, j, cw, m, out double result, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_stability_ltb_length_f32</c>.</summary>
    public static float LtbLength(float e, float g, float iy, float j, float cw, float m)
    {
        Detail detail = default;
        int code = Native.rm_stability_ltb_length_f32(e, g, iy, j, cw, m, out float result, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_stability_plate_k_compression</c>.</summary>
    public static PlateResult<double> PlateKCompression(double alpha)
    {
        Detail detail = default;
        int code = Native.rm_stability_plate_k_compression(alpha, out double first, out double second, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return new PlateResult<double>(first, second);
    }

    /// <summary>Calls <c>rm_stability_plate_k_compression_f32</c>.</summary>
    public static PlateResult<float> PlateKCompression(float alpha)
    {
        Detail detail = default;
        int code = Native.rm_stability_plate_k_compression_f32(alpha, out float first, out float second, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return new PlateResult<float>(first, second);
    }

    /// <summary>Calls <c>rm_stability_plate_k_biaxial</c>.</summary>
    public static PlateResult<double> PlateKBiaxial(double alpha, double phi)
    {
        Detail detail = default;
        int code = Native.rm_stability_plate_k_biaxial(alpha, phi, out double first, out double second, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return new PlateResult<double>(first, second);
    }

    /// <summary>Calls <c>rm_stability_plate_k_biaxial_f32</c>.</summary>
    public static PlateResult<float> PlateKBiaxial(float alpha, float phi)
    {
        Detail detail = default;
        int code = Native.rm_stability_plate_k_biaxial_f32(alpha, phi, out float first, out float second, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return new PlateResult<float>(first, second);
    }

    /// <summary>Calls <c>rm_stability_plate_critical_stress</c>.</summary>
    public static double PlateCriticalStress(double k, double e, double nu, double t, double b)
    {
        Detail detail = default;
        int code = Native.rm_stability_plate_critical_stress(k, e, nu, t, b, out double result, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_stability_plate_critical_stress_f32</c>.</summary>
    public static float PlateCriticalStress(float k, float e, float nu, float t, float b)
    {
        Detail detail = default;
        int code = Native.rm_stability_plate_critical_stress_f32(k, e, nu, t, b, out float result, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_stability_amplification_uniform_load</c>.</summary>
    public static double AmplificationUniformLoad(double p)
    {
        Detail detail = default;
        int code = Native.rm_stability_amplification_uniform_load(p, out double result, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_stability_amplification_uniform_load_f32</c>.</summary>
    public static float AmplificationUniformLoad(float p)
    {
        Detail detail = default;
        int code = Native.rm_stability_amplification_uniform_load_f32(p, out float result, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_stability_amplification_point_load</c>.</summary>
    public static double AmplificationPointLoad(double p)
    {
        Detail detail = default;
        int code = Native.rm_stability_amplification_point_load(p, out double result, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_stability_amplification_point_load_f32</c>.</summary>
    public static float AmplificationPointLoad(float p)
    {
        Detail detail = default;
        int code = Native.rm_stability_amplification_point_load_f32(p, out float result, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_stability_amplification_end_moments</c>.</summary>
    public static double AmplificationEndMoments(double p, double beta)
    {
        Detail detail = default;
        int code = Native.rm_stability_amplification_end_moments(p, beta, out double result, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_stability_amplification_end_moments_f32</c>.</summary>
    public static float AmplificationEndMoments(float p, float beta)
    {
        Detail detail = default;
        int code = Native.rm_stability_amplification_end_moments_f32(p, beta, out float result, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_stability_stepped_column_factor</c>.</summary>
    public static double SteppedColumnFactor(double e, double i1, double l1, double n1, double i2, double l2, double n2)
    {
        Detail detail = default;
        int code = Native.rm_stability_stepped_column_factor(e, i1, l1, n1, i2, l2, n2, out double result, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_stability_stepped_column_factor_f32</c>.</summary>
    public static float SteppedColumnFactor(float e, float i1, float l1, float n1, float i2, float l2, float n2)
    {
        Detail detail = default;
        int code = Native.rm_stability_stepped_column_factor_f32(e, i1, l1, n1, i2, l2, n2, out float result, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_stability_euler_load_foundation</c>.</summary>
    public static FoundationResult<double> EulerLoadFoundation(double e, double i, double l, double kF)
    {
        Detail detail = default;
        int code = Native.rm_stability_euler_load_foundation(e, i, l, kF, out double first, out double second, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return new FoundationResult<double>(first, second);
    }

    /// <summary>Calls <c>rm_stability_euler_load_foundation_f32</c>.</summary>
    public static FoundationResult<float> EulerLoadFoundation(float e, float i, float l, float kF)
    {
        Detail detail = default;
        int code = Native.rm_stability_euler_load_foundation_f32(e, i, l, kF, out float first, out float second, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return new FoundationResult<float>(first, second);
    }

    /// <summary>Calls <c>rm_stability_secant_max_stress_unequal</c>.</summary>
    public static double SecantMaxStressUnequal(double sigma, double e, double slenderness, double eccA, double eccB)
    {
        Detail detail = default;
        int code = Native.rm_stability_secant_max_stress_unequal(sigma, e, slenderness, eccA, eccB, out double result, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_stability_secant_max_stress_unequal_f32</c>.</summary>
    public static float SecantMaxStressUnequal(float sigma, float e, float slenderness, float eccA, float eccB)
    {
        Detail detail = default;
        int code = Native.rm_stability_secant_max_stress_unequal_f32(sigma, e, slenderness, eccA, eccB, out float result, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_stability_secant_yield_stress_unequal</c>.</summary>
    public static double SecantYieldStressUnequal(double yieldStress, double e, double slenderness, double eccA, double eccB)
    {
        Detail detail = default;
        int code = Native.rm_stability_secant_yield_stress_unequal(yieldStress, e, slenderness, eccA, eccB, out double result, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_stability_secant_yield_stress_unequal_f32</c>.</summary>
    public static float SecantYieldStressUnequal(float yieldStress, float e, float slenderness, float eccA, float eccB)
    {
        Detail detail = default;
        int code = Native.rm_stability_secant_yield_stress_unequal_f32(yieldStress, e, slenderness, eccA, eccB, out float result, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_stability_g_for_k_braced</c>.</summary>
    public static double GForKBraced(double k, double gb)
    {
        Detail detail = default;
        int code = Native.rm_stability_g_for_k_braced(k, gb, out double result, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_stability_g_for_k_braced_f32</c>.</summary>
    public static float GForKBraced(float k, float gb)
    {
        Detail detail = default;
        int code = Native.rm_stability_g_for_k_braced_f32(k, gb, out float result, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_stability_g_for_k_sway</c>.</summary>
    public static double GForKSway(double k, double gb)
    {
        Detail detail = default;
        int code = Native.rm_stability_g_for_k_sway(k, gb, out double result, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_stability_g_for_k_sway_f32</c>.</summary>
    public static float GForKSway(float k, float gb)
    {
        Detail detail = default;
        int code = Native.rm_stability_g_for_k_sway_f32(k, gb, out float result, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_stability_stability_functions</c>.</summary>
    public static StabilityFunctionsResult<double> StabilityFunctions(double p)
    {
        Detail detail = default;
        int code = Native.rm_stability_stability_functions(p, out double first, out double second, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return new StabilityFunctionsResult<double>(first, second);
    }

    /// <summary>Calls <c>rm_stability_stability_functions_f32</c>.</summary>
    public static StabilityFunctionsResult<float> StabilityFunctions(float p)
    {
        Detail detail = default;
        int code = Native.rm_stability_stability_functions_f32(p, out float first, out float second, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return new StabilityFunctionsResult<float>(first, second);
    }

    /// <summary>Calls <c>rm_stability_amplification_fixed_uniform_end</c>.</summary>
    public static double AmplificationFixedUniformEnd(double p)
    {
        Detail detail = default;
        int code = Native.rm_stability_amplification_fixed_uniform_end(p, out double result, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_stability_amplification_fixed_uniform_end_f32</c>.</summary>
    public static float AmplificationFixedUniformEnd(float p)
    {
        Detail detail = default;
        int code = Native.rm_stability_amplification_fixed_uniform_end_f32(p, out float result, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_stability_amplification_fixed_uniform_mid</c>.</summary>
    public static double AmplificationFixedUniformMid(double p)
    {
        Detail detail = default;
        int code = Native.rm_stability_amplification_fixed_uniform_mid(p, out double result, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_stability_amplification_fixed_uniform_mid_f32</c>.</summary>
    public static float AmplificationFixedUniformMid(float p)
    {
        Detail detail = default;
        int code = Native.rm_stability_amplification_fixed_uniform_mid_f32(p, out float result, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_stability_amplification_fixed_point_load</c>.</summary>
    public static double AmplificationFixedPointLoad(double p)
    {
        Detail detail = default;
        int code = Native.rm_stability_amplification_fixed_point_load(p, out double result, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_stability_amplification_fixed_point_load_f32</c>.</summary>
    public static float AmplificationFixedPointLoad(float p)
    {
        Detail detail = default;
        int code = Native.rm_stability_amplification_fixed_point_load_f32(p, out float result, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_stability_deflection_amplification_uniform_load</c>.</summary>
    public static double DeflectionAmplificationUniformLoad(double p)
    {
        Detail detail = default;
        int code = Native.rm_stability_deflection_amplification_uniform_load(p, out double result, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_stability_deflection_amplification_uniform_load_f32</c>.</summary>
    public static float DeflectionAmplificationUniformLoad(float p)
    {
        Detail detail = default;
        int code = Native.rm_stability_deflection_amplification_uniform_load_f32(p, out float result, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_stability_deflection_amplification_point_load</c>.</summary>
    public static double DeflectionAmplificationPointLoad(double p)
    {
        Detail detail = default;
        int code = Native.rm_stability_deflection_amplification_point_load(p, out double result, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_stability_deflection_amplification_point_load_f32</c>.</summary>
    public static float DeflectionAmplificationPointLoad(float p)
    {
        Detail detail = default;
        int code = Native.rm_stability_deflection_amplification_point_load_f32(p, out float result, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_stability_deflection_amplification_fixed_uniform_load</c>.</summary>
    public static double DeflectionAmplificationFixedUniformLoad(double p)
    {
        Detail detail = default;
        int code = Native.rm_stability_deflection_amplification_fixed_uniform_load(p, out double result, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_stability_deflection_amplification_fixed_uniform_load_f32</c>.</summary>
    public static float DeflectionAmplificationFixedUniformLoad(float p)
    {
        Detail detail = default;
        int code = Native.rm_stability_deflection_amplification_fixed_uniform_load_f32(p, out float result, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_stability_deflection_amplification_fixed_point_load</c>.</summary>
    public static double DeflectionAmplificationFixedPointLoad(double p)
    {
        Detail detail = default;
        int code = Native.rm_stability_deflection_amplification_fixed_point_load(p, out double result, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_stability_deflection_amplification_fixed_point_load_f32</c>.</summary>
    public static float DeflectionAmplificationFixedPointLoad(float p)
    {
        Detail detail = default;
        int code = Native.rm_stability_deflection_amplification_fixed_point_load_f32(p, out float result, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_stability_tangent_modulus</c>.</summary>
    public static double TangentModulus(double e, double sigma02, double n, double sigma)
    {
        Detail detail = default;
        int code = Native.rm_stability_tangent_modulus(e, sigma02, n, sigma, out double result, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_stability_tangent_modulus_f32</c>.</summary>
    public static float TangentModulus(float e, float sigma02, float n, float sigma)
    {
        Detail detail = default;
        int code = Native.rm_stability_tangent_modulus_f32(e, sigma02, n, sigma, out float result, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_stability_tangent_modulus_stress</c>.</summary>
    public static double TangentModulusStress(double e, double sigma02, double n, double slenderness)
    {
        Detail detail = default;
        int code = Native.rm_stability_tangent_modulus_stress(e, sigma02, n, slenderness, out double result, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_stability_tangent_modulus_stress_f32</c>.</summary>
    public static float TangentModulusStress(float e, float sigma02, float n, float slenderness)
    {
        Detail detail = default;
        int code = Native.rm_stability_tangent_modulus_stress_f32(e, sigma02, n, slenderness, out float result, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_stability_ltb_moment_monosymmetric</c>.</summary>
    public static double LtbMomentMonosymmetric(double e, double g, double iy, double j, double cw, double betaX, double l)
    {
        Detail detail = default;
        int code = Native.rm_stability_ltb_moment_monosymmetric(e, g, iy, j, cw, betaX, l, out double result, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_stability_ltb_moment_monosymmetric_f32</c>.</summary>
    public static float LtbMomentMonosymmetric(float e, float g, float iy, float j, float cw, float betaX, float l)
    {
        Detail detail = default;
        int code = Native.rm_stability_ltb_moment_monosymmetric_f32(e, g, iy, j, cw, betaX, l, out float result, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_stability_plate_k_compression_clamped</c>.</summary>
    public static PlateResult<double> PlateKCompressionClamped(double alpha)
    {
        Detail detail = default;
        int code = Native.rm_stability_plate_k_compression_clamped(alpha, out double first, out double second, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return new PlateResult<double>(first, second);
    }

    /// <summary>Calls <c>rm_stability_plate_k_compression_clamped_f32</c>.</summary>
    public static PlateResult<float> PlateKCompressionClamped(float alpha)
    {
        Detail detail = default;
        int code = Native.rm_stability_plate_k_compression_clamped_f32(alpha, out float first, out float second, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return new PlateResult<float>(first, second);
    }

    /// <summary>Calls <c>rm_stability_plate_k_compression_free_edge</c>.</summary>
    public static double PlateKCompressionFreeEdge(double alpha, double nu)
    {
        Detail detail = default;
        int code = Native.rm_stability_plate_k_compression_free_edge(alpha, nu, out double result, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Calls <c>rm_stability_plate_k_compression_free_edge_f32</c>.</summary>
    public static float PlateKCompressionFreeEdge(float alpha, float nu)
    {
        Detail detail = default;
        int code = Native.rm_stability_plate_k_compression_free_edge_f32(alpha, nu, out float result, ref detail);
        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        return result;
    }
}
