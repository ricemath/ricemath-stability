package com.ricemath.stability;

/**
 * Elastic stability calculations in one consistent unit system; angles are radians.
 * All numeric calls use their argument precision and throw {@link StabilityException}
 * on a rejected input, overflow or convergence failure. Calls are safe across threads.
 */
public final class Stability {
    private Stability() {}

    /** Paired result in double precision.
     * @param k the k component
     * @param m the m component
     */
    public record PlateResult(double k, double m) {}

    /** Paired result in float precision.
     * @param k the k component
     * @param m the m component
     */
    public record PlateResultF32(float k, float m) {}

    /** Paired result in double precision.
     * @param load the load component
     * @param mode the mode component
     */
    public record FoundationResult(double load, double mode) {}

    /** Paired result in float precision.
     * @param load the load component
     * @param mode the mode component
     */
    public record FoundationResultF32(float load, float mode) {}

    /** Paired result in double precision.
     * @param s the s component
     * @param c the c component
     */
    public record StabilityFunctions(double s, double c) {}

    /** Paired result in float precision.
     * @param s the s component
     * @param c the c component
     */
    public record StabilityFunctionsF32(float s, float c) {}

    /** Calculate euler load in double precision.
     * @param e e input in consistent units; see the user page
     * @param i i input in consistent units; see the user page
     * @param lEff lEff input in consistent units; see the user page
     * @return the euler load result
     * @throws StabilityException if the C library rejects the call
     */
    public static double eulerLoad(double e, double i, double lEff) {
        double[] result = Native.call("euler_load", false, 1, e, i, lEff);
        return result[0];
    }

    /** Calculate euler load in float precision.
     * @param e e input in consistent units; see the user page
     * @param i i input in consistent units; see the user page
     * @param lEff lEff input in consistent units; see the user page
     * @return the euler load result
     * @throws StabilityException if the C library rejects the call
     */
    public static float eulerLoad(float e, float i, float lEff) {
        double[] result = Native.call("euler_load", true, 1, e, i, lEff);
        return (float) result[0];
    }

    /** Calculate euler stress in double precision.
     * @param e e input in consistent units; see the user page
     * @param slenderness slenderness input in consistent units; see the user page
     * @return the euler stress result
     * @throws StabilityException if the C library rejects the call
     */
    public static double eulerStress(double e, double slenderness) {
        double[] result = Native.call("euler_stress", false, 1, e, slenderness);
        return result[0];
    }

    /** Calculate euler stress in float precision.
     * @param e e input in consistent units; see the user page
     * @param slenderness slenderness input in consistent units; see the user page
     * @return the euler stress result
     * @throws StabilityException if the C library rejects the call
     */
    public static float eulerStress(float e, float slenderness) {
        double[] result = Native.call("euler_stress", true, 1, e, slenderness);
        return (float) result[0];
    }

    /** Calculate euler slenderness in double precision.
     * @param e e input in consistent units; see the user page
     * @param stress stress input in consistent units; see the user page
     * @return the euler slenderness result
     * @throws StabilityException if the C library rejects the call
     */
    public static double eulerSlenderness(double e, double stress) {
        double[] result = Native.call("euler_slenderness", false, 1, e, stress);
        return result[0];
    }

    /** Calculate euler slenderness in float precision.
     * @param e e input in consistent units; see the user page
     * @param stress stress input in consistent units; see the user page
     * @return the euler slenderness result
     * @throws StabilityException if the C library rejects the call
     */
    public static float eulerSlenderness(float e, float stress) {
        double[] result = Native.call("euler_slenderness", true, 1, e, stress);
        return (float) result[0];
    }

    /** Calculate secant max stress in double precision.
     * @param sigma sigma input in consistent units; see the user page
     * @param e e input in consistent units; see the user page
     * @param slenderness slenderness input in consistent units; see the user page
     * @param ecc ecc input in consistent units; see the user page
     * @return the secant max stress result
     * @throws StabilityException if the C library rejects the call
     */
    public static double secantMaxStress(double sigma, double e, double slenderness, double ecc) {
        double[] result = Native.call("secant_max_stress", false, 1, sigma, e, slenderness, ecc);
        return result[0];
    }

    /** Calculate secant max stress in float precision.
     * @param sigma sigma input in consistent units; see the user page
     * @param e e input in consistent units; see the user page
     * @param slenderness slenderness input in consistent units; see the user page
     * @param ecc ecc input in consistent units; see the user page
     * @return the secant max stress result
     * @throws StabilityException if the C library rejects the call
     */
    public static float secantMaxStress(float sigma, float e, float slenderness, float ecc) {
        double[] result = Native.call("secant_max_stress", true, 1, sigma, e, slenderness, ecc);
        return (float) result[0];
    }

    /** Calculate secant yield stress in double precision.
     * @param yieldStress yieldStress input in consistent units; see the user page
     * @param e e input in consistent units; see the user page
     * @param slenderness slenderness input in consistent units; see the user page
     * @param ecc ecc input in consistent units; see the user page
     * @return the secant yield stress result
     * @throws StabilityException if the C library rejects the call
     */
    public static double secantYieldStress(double yieldStress, double e, double slenderness, double ecc) {
        double[] result = Native.call("secant_yield_stress", false, 1, yieldStress, e, slenderness, ecc);
        return result[0];
    }

    /** Calculate secant yield stress in float precision.
     * @param yieldStress yieldStress input in consistent units; see the user page
     * @param e e input in consistent units; see the user page
     * @param slenderness slenderness input in consistent units; see the user page
     * @param ecc ecc input in consistent units; see the user page
     * @return the secant yield stress result
     * @throws StabilityException if the C library rejects the call
     */
    public static float secantYieldStress(float yieldStress, float e, float slenderness, float ecc) {
        double[] result = Native.call("secant_yield_stress", true, 1, yieldStress, e, slenderness, ecc);
        return (float) result[0];
    }

    /** Calculate johnson transition in double precision.
     * @param yieldStress yieldStress input in consistent units; see the user page
     * @param e e input in consistent units; see the user page
     * @return the johnson transition result
     * @throws StabilityException if the C library rejects the call
     */
    public static double johnsonTransition(double yieldStress, double e) {
        double[] result = Native.call("johnson_transition", false, 1, yieldStress, e);
        return result[0];
    }

    /** Calculate johnson transition in float precision.
     * @param yieldStress yieldStress input in consistent units; see the user page
     * @param e e input in consistent units; see the user page
     * @return the johnson transition result
     * @throws StabilityException if the C library rejects the call
     */
    public static float johnsonTransition(float yieldStress, float e) {
        double[] result = Native.call("johnson_transition", true, 1, yieldStress, e);
        return (float) result[0];
    }

    /** Calculate johnson stress in double precision.
     * @param yieldStress yieldStress input in consistent units; see the user page
     * @param e e input in consistent units; see the user page
     * @param slenderness slenderness input in consistent units; see the user page
     * @return the johnson stress result
     * @throws StabilityException if the C library rejects the call
     */
    public static double johnsonStress(double yieldStress, double e, double slenderness) {
        double[] result = Native.call("johnson_stress", false, 1, yieldStress, e, slenderness);
        return result[0];
    }

    /** Calculate johnson stress in float precision.
     * @param yieldStress yieldStress input in consistent units; see the user page
     * @param e e input in consistent units; see the user page
     * @param slenderness slenderness input in consistent units; see the user page
     * @return the johnson stress result
     * @throws StabilityException if the C library rejects the call
     */
    public static float johnsonStress(float yieldStress, float e, float slenderness) {
        double[] result = Native.call("johnson_stress", true, 1, yieldStress, e, slenderness);
        return (float) result[0];
    }

    /** Calculate rankine stress in double precision.
     * @param yieldStress yieldStress input in consistent units; see the user page
     * @param e e input in consistent units; see the user page
     * @param slenderness slenderness input in consistent units; see the user page
     * @return the rankine stress result
     * @throws StabilityException if the C library rejects the call
     */
    public static double rankineStress(double yieldStress, double e, double slenderness) {
        double[] result = Native.call("rankine_stress", false, 1, yieldStress, e, slenderness);
        return result[0];
    }

    /** Calculate rankine stress in float precision.
     * @param yieldStress yieldStress input in consistent units; see the user page
     * @param e e input in consistent units; see the user page
     * @param slenderness slenderness input in consistent units; see the user page
     * @return the rankine stress result
     * @throws StabilityException if the C library rejects the call
     */
    public static float rankineStress(float yieldStress, float e, float slenderness) {
        double[] result = Native.call("rankine_stress", true, 1, yieldStress, e, slenderness);
        return (float) result[0];
    }

    /** Calculate k braced in double precision.
     * @param ga ga input in consistent units; see the user page
     * @param gb gb input in consistent units; see the user page
     * @return the k braced result
     * @throws StabilityException if the C library rejects the call
     */
    public static double kBraced(double ga, double gb) {
        double[] result = Native.call("k_braced", false, 1, ga, gb);
        return result[0];
    }

    /** Calculate k braced in float precision.
     * @param ga ga input in consistent units; see the user page
     * @param gb gb input in consistent units; see the user page
     * @return the k braced result
     * @throws StabilityException if the C library rejects the call
     */
    public static float kBraced(float ga, float gb) {
        double[] result = Native.call("k_braced", true, 1, ga, gb);
        return (float) result[0];
    }

    /** Calculate k sway in double precision.
     * @param ga ga input in consistent units; see the user page
     * @param gb gb input in consistent units; see the user page
     * @return the k sway result
     * @throws StabilityException if the C library rejects the call
     */
    public static double kSway(double ga, double gb) {
        double[] result = Native.call("k_sway", false, 1, ga, gb);
        return result[0];
    }

    /** Calculate k sway in float precision.
     * @param ga ga input in consistent units; see the user page
     * @param gb gb input in consistent units; see the user page
     * @return the k sway result
     * @throws StabilityException if the C library rejects the call
     */
    public static float kSway(float ga, float gb) {
        double[] result = Native.call("k_sway", true, 1, ga, gb);
        return (float) result[0];
    }

    /** Calculate torsional load in double precision.
     * @param e e input in consistent units; see the user page
     * @param g g input in consistent units; see the user page
     * @param j j input in consistent units; see the user page
     * @param cw cw input in consistent units; see the user page
     * @param lZ lZ input in consistent units; see the user page
     * @param r0 r0 input in consistent units; see the user page
     * @return the torsional load result
     * @throws StabilityException if the C library rejects the call
     */
    public static double torsionalLoad(double e, double g, double j, double cw, double lZ, double r0) {
        double[] result = Native.call("torsional_load", false, 1, e, g, j, cw, lZ, r0);
        return result[0];
    }

    /** Calculate torsional load in float precision.
     * @param e e input in consistent units; see the user page
     * @param g g input in consistent units; see the user page
     * @param j j input in consistent units; see the user page
     * @param cw cw input in consistent units; see the user page
     * @param lZ lZ input in consistent units; see the user page
     * @param r0 r0 input in consistent units; see the user page
     * @return the torsional load result
     * @throws StabilityException if the C library rejects the call
     */
    public static float torsionalLoad(float e, float g, float j, float cw, float lZ, float r0) {
        double[] result = Native.call("torsional_load", true, 1, e, g, j, cw, lZ, r0);
        return (float) result[0];
    }

    /** Calculate flexural torsional symmetric in double precision.
     * @param py py input in consistent units; see the user page
     * @param pz pz input in consistent units; see the user page
     * @param h h input in consistent units; see the user page
     * @return the flexural torsional symmetric result
     * @throws StabilityException if the C library rejects the call
     */
    public static double flexuralTorsionalSymmetric(double py, double pz, double h) {
        double[] result = Native.call("flexural_torsional_symmetric", false, 1, py, pz, h);
        return result[0];
    }

    /** Calculate flexural torsional symmetric in float precision.
     * @param py py input in consistent units; see the user page
     * @param pz pz input in consistent units; see the user page
     * @param h h input in consistent units; see the user page
     * @return the flexural torsional symmetric result
     * @throws StabilityException if the C library rejects the call
     */
    public static float flexuralTorsionalSymmetric(float py, float pz, float h) {
        double[] result = Native.call("flexural_torsional_symmetric", true, 1, py, pz, h);
        return (float) result[0];
    }

    /** Calculate flexural torsional load in double precision.
     * @param px px input in consistent units; see the user page
     * @param py py input in consistent units; see the user page
     * @param pz pz input in consistent units; see the user page
     * @param x0 x0 input in consistent units; see the user page
     * @param y0 y0 input in consistent units; see the user page
     * @param r0 r0 input in consistent units; see the user page
     * @return the flexural torsional load result
     * @throws StabilityException if the C library rejects the call
     */
    public static double flexuralTorsionalLoad(double px, double py, double pz, double x0, double y0, double r0) {
        double[] result = Native.call("flexural_torsional_load", false, 1, px, py, pz, x0, y0, r0);
        return result[0];
    }

    /** Calculate flexural torsional load in float precision.
     * @param px px input in consistent units; see the user page
     * @param py py input in consistent units; see the user page
     * @param pz pz input in consistent units; see the user page
     * @param x0 x0 input in consistent units; see the user page
     * @param y0 y0 input in consistent units; see the user page
     * @param r0 r0 input in consistent units; see the user page
     * @return the flexural torsional load result
     * @throws StabilityException if the C library rejects the call
     */
    public static float flexuralTorsionalLoad(float px, float py, float pz, float x0, float y0, float r0) {
        double[] result = Native.call("flexural_torsional_load", true, 1, px, py, pz, x0, y0, r0);
        return (float) result[0];
    }

    /** Calculate ltb moment in double precision.
     * @param e e input in consistent units; see the user page
     * @param g g input in consistent units; see the user page
     * @param iy iy input in consistent units; see the user page
     * @param j j input in consistent units; see the user page
     * @param cw cw input in consistent units; see the user page
     * @param l l input in consistent units; see the user page
     * @param k k input in consistent units; see the user page
     * @param kw kw input in consistent units; see the user page
     * @return the ltb moment result
     * @throws StabilityException if the C library rejects the call
     */
    public static double ltbMoment(double e, double g, double iy, double j, double cw, double l, double k, double kw) {
        double[] result = Native.call("ltb_moment", false, 1, e, g, iy, j, cw, l, k, kw);
        return result[0];
    }

    /** Calculate ltb moment in float precision.
     * @param e e input in consistent units; see the user page
     * @param g g input in consistent units; see the user page
     * @param iy iy input in consistent units; see the user page
     * @param j j input in consistent units; see the user page
     * @param cw cw input in consistent units; see the user page
     * @param l l input in consistent units; see the user page
     * @param k k input in consistent units; see the user page
     * @param kw kw input in consistent units; see the user page
     * @return the ltb moment result
     * @throws StabilityException if the C library rejects the call
     */
    public static float ltbMoment(float e, float g, float iy, float j, float cw, float l, float k, float kw) {
        double[] result = Native.call("ltb_moment", true, 1, e, g, iy, j, cw, l, k, kw);
        return (float) result[0];
    }

    /** Calculate ltb length in double precision.
     * @param e e input in consistent units; see the user page
     * @param g g input in consistent units; see the user page
     * @param iy iy input in consistent units; see the user page
     * @param j j input in consistent units; see the user page
     * @param cw cw input in consistent units; see the user page
     * @param m m input in consistent units; see the user page
     * @return the ltb length result
     * @throws StabilityException if the C library rejects the call
     */
    public static double ltbLength(double e, double g, double iy, double j, double cw, double m) {
        double[] result = Native.call("ltb_length", false, 1, e, g, iy, j, cw, m);
        return result[0];
    }

    /** Calculate ltb length in float precision.
     * @param e e input in consistent units; see the user page
     * @param g g input in consistent units; see the user page
     * @param iy iy input in consistent units; see the user page
     * @param j j input in consistent units; see the user page
     * @param cw cw input in consistent units; see the user page
     * @param m m input in consistent units; see the user page
     * @return the ltb length result
     * @throws StabilityException if the C library rejects the call
     */
    public static float ltbLength(float e, float g, float iy, float j, float cw, float m) {
        double[] result = Native.call("ltb_length", true, 1, e, g, iy, j, cw, m);
        return (float) result[0];
    }

    /** Calculate plate k compression in double precision.
     * @param alpha alpha input in consistent units; see the user page
     * @return the plate k compression result
     * @throws StabilityException if the C library rejects the call
     */
    public static PlateResult plateKCompression(double alpha) {
        double[] result = Native.call("plate_k_compression", false, 2, alpha);
        return new PlateResult(result[0], result[1]);
    }

    /** Calculate plate k compression in float precision.
     * @param alpha alpha input in consistent units; see the user page
     * @return the plate k compression result
     * @throws StabilityException if the C library rejects the call
     */
    public static PlateResultF32 plateKCompression(float alpha) {
        double[] result = Native.call("plate_k_compression", true, 2, alpha);
        return new PlateResultF32((float) result[0], (float) result[1]);
    }

    /** Calculate plate k biaxial in double precision.
     * @param alpha alpha input in consistent units; see the user page
     * @param phi phi input in consistent units; see the user page
     * @return the plate k biaxial result
     * @throws StabilityException if the C library rejects the call
     */
    public static PlateResult plateKBiaxial(double alpha, double phi) {
        double[] result = Native.call("plate_k_biaxial", false, 2, alpha, phi);
        return new PlateResult(result[0], result[1]);
    }

    /** Calculate plate k biaxial in float precision.
     * @param alpha alpha input in consistent units; see the user page
     * @param phi phi input in consistent units; see the user page
     * @return the plate k biaxial result
     * @throws StabilityException if the C library rejects the call
     */
    public static PlateResultF32 plateKBiaxial(float alpha, float phi) {
        double[] result = Native.call("plate_k_biaxial", true, 2, alpha, phi);
        return new PlateResultF32((float) result[0], (float) result[1]);
    }

    /** Calculate plate critical stress in double precision.
     * @param k k input in consistent units; see the user page
     * @param e e input in consistent units; see the user page
     * @param nu nu input in consistent units; see the user page
     * @param t t input in consistent units; see the user page
     * @param b b input in consistent units; see the user page
     * @return the plate critical stress result
     * @throws StabilityException if the C library rejects the call
     */
    public static double plateCriticalStress(double k, double e, double nu, double t, double b) {
        double[] result = Native.call("plate_critical_stress", false, 1, k, e, nu, t, b);
        return result[0];
    }

    /** Calculate plate critical stress in float precision.
     * @param k k input in consistent units; see the user page
     * @param e e input in consistent units; see the user page
     * @param nu nu input in consistent units; see the user page
     * @param t t input in consistent units; see the user page
     * @param b b input in consistent units; see the user page
     * @return the plate critical stress result
     * @throws StabilityException if the C library rejects the call
     */
    public static float plateCriticalStress(float k, float e, float nu, float t, float b) {
        double[] result = Native.call("plate_critical_stress", true, 1, k, e, nu, t, b);
        return (float) result[0];
    }

    /** Calculate amplification uniform load in double precision.
     * @param p p input in consistent units; see the user page
     * @return the amplification uniform load result
     * @throws StabilityException if the C library rejects the call
     */
    public static double amplificationUniformLoad(double p) {
        double[] result = Native.call("amplification_uniform_load", false, 1, p);
        return result[0];
    }

    /** Calculate amplification uniform load in float precision.
     * @param p p input in consistent units; see the user page
     * @return the amplification uniform load result
     * @throws StabilityException if the C library rejects the call
     */
    public static float amplificationUniformLoad(float p) {
        double[] result = Native.call("amplification_uniform_load", true, 1, p);
        return (float) result[0];
    }

    /** Calculate amplification point load in double precision.
     * @param p p input in consistent units; see the user page
     * @return the amplification point load result
     * @throws StabilityException if the C library rejects the call
     */
    public static double amplificationPointLoad(double p) {
        double[] result = Native.call("amplification_point_load", false, 1, p);
        return result[0];
    }

    /** Calculate amplification point load in float precision.
     * @param p p input in consistent units; see the user page
     * @return the amplification point load result
     * @throws StabilityException if the C library rejects the call
     */
    public static float amplificationPointLoad(float p) {
        double[] result = Native.call("amplification_point_load", true, 1, p);
        return (float) result[0];
    }

    /** Calculate amplification end moments in double precision.
     * @param p p input in consistent units; see the user page
     * @param beta beta input in consistent units; see the user page
     * @return the amplification end moments result
     * @throws StabilityException if the C library rejects the call
     */
    public static double amplificationEndMoments(double p, double beta) {
        double[] result = Native.call("amplification_end_moments", false, 1, p, beta);
        return result[0];
    }

    /** Calculate amplification end moments in float precision.
     * @param p p input in consistent units; see the user page
     * @param beta beta input in consistent units; see the user page
     * @return the amplification end moments result
     * @throws StabilityException if the C library rejects the call
     */
    public static float amplificationEndMoments(float p, float beta) {
        double[] result = Native.call("amplification_end_moments", true, 1, p, beta);
        return (float) result[0];
    }

    /** Calculate stepped column factor in double precision.
     * @param e e input in consistent units; see the user page
     * @param i1 i1 input in consistent units; see the user page
     * @param l1 l1 input in consistent units; see the user page
     * @param n1 n1 input in consistent units; see the user page
     * @param i2 i2 input in consistent units; see the user page
     * @param l2 l2 input in consistent units; see the user page
     * @param n2 n2 input in consistent units; see the user page
     * @return the stepped column factor result
     * @throws StabilityException if the C library rejects the call
     */
    public static double steppedColumnFactor(double e, double i1, double l1, double n1, double i2, double l2, double n2) {
        double[] result = Native.call("stepped_column_factor", false, 1, e, i1, l1, n1, i2, l2, n2);
        return result[0];
    }

    /** Calculate stepped column factor in float precision.
     * @param e e input in consistent units; see the user page
     * @param i1 i1 input in consistent units; see the user page
     * @param l1 l1 input in consistent units; see the user page
     * @param n1 n1 input in consistent units; see the user page
     * @param i2 i2 input in consistent units; see the user page
     * @param l2 l2 input in consistent units; see the user page
     * @param n2 n2 input in consistent units; see the user page
     * @return the stepped column factor result
     * @throws StabilityException if the C library rejects the call
     */
    public static float steppedColumnFactor(float e, float i1, float l1, float n1, float i2, float l2, float n2) {
        double[] result = Native.call("stepped_column_factor", true, 1, e, i1, l1, n1, i2, l2, n2);
        return (float) result[0];
    }

    /** Calculate euler load foundation in double precision.
     * @param e e input in consistent units; see the user page
     * @param i i input in consistent units; see the user page
     * @param l l input in consistent units; see the user page
     * @param kF kF input in consistent units; see the user page
     * @return the euler load foundation result
     * @throws StabilityException if the C library rejects the call
     */
    public static FoundationResult eulerLoadFoundation(double e, double i, double l, double kF) {
        double[] result = Native.call("euler_load_foundation", false, 2, e, i, l, kF);
        return new FoundationResult(result[0], result[1]);
    }

    /** Calculate euler load foundation in float precision.
     * @param e e input in consistent units; see the user page
     * @param i i input in consistent units; see the user page
     * @param l l input in consistent units; see the user page
     * @param kF kF input in consistent units; see the user page
     * @return the euler load foundation result
     * @throws StabilityException if the C library rejects the call
     */
    public static FoundationResultF32 eulerLoadFoundation(float e, float i, float l, float kF) {
        double[] result = Native.call("euler_load_foundation", true, 2, e, i, l, kF);
        return new FoundationResultF32((float) result[0], (float) result[1]);
    }

    /** Calculate secant max stress unequal in double precision.
     * @param sigma sigma input in consistent units; see the user page
     * @param e e input in consistent units; see the user page
     * @param slenderness slenderness input in consistent units; see the user page
     * @param eccA eccA input in consistent units; see the user page
     * @param eccB eccB input in consistent units; see the user page
     * @return the secant max stress unequal result
     * @throws StabilityException if the C library rejects the call
     */
    public static double secantMaxStressUnequal(double sigma, double e, double slenderness, double eccA, double eccB) {
        double[] result = Native.call("secant_max_stress_unequal", false, 1, sigma, e, slenderness, eccA, eccB);
        return result[0];
    }

    /** Calculate secant max stress unequal in float precision.
     * @param sigma sigma input in consistent units; see the user page
     * @param e e input in consistent units; see the user page
     * @param slenderness slenderness input in consistent units; see the user page
     * @param eccA eccA input in consistent units; see the user page
     * @param eccB eccB input in consistent units; see the user page
     * @return the secant max stress unequal result
     * @throws StabilityException if the C library rejects the call
     */
    public static float secantMaxStressUnequal(float sigma, float e, float slenderness, float eccA, float eccB) {
        double[] result = Native.call("secant_max_stress_unequal", true, 1, sigma, e, slenderness, eccA, eccB);
        return (float) result[0];
    }

    /** Calculate secant yield stress unequal in double precision.
     * @param yieldStress yieldStress input in consistent units; see the user page
     * @param e e input in consistent units; see the user page
     * @param slenderness slenderness input in consistent units; see the user page
     * @param eccA eccA input in consistent units; see the user page
     * @param eccB eccB input in consistent units; see the user page
     * @return the secant yield stress unequal result
     * @throws StabilityException if the C library rejects the call
     */
    public static double secantYieldStressUnequal(double yieldStress, double e, double slenderness, double eccA, double eccB) {
        double[] result = Native.call("secant_yield_stress_unequal", false, 1, yieldStress, e, slenderness, eccA, eccB);
        return result[0];
    }

    /** Calculate secant yield stress unequal in float precision.
     * @param yieldStress yieldStress input in consistent units; see the user page
     * @param e e input in consistent units; see the user page
     * @param slenderness slenderness input in consistent units; see the user page
     * @param eccA eccA input in consistent units; see the user page
     * @param eccB eccB input in consistent units; see the user page
     * @return the secant yield stress unequal result
     * @throws StabilityException if the C library rejects the call
     */
    public static float secantYieldStressUnequal(float yieldStress, float e, float slenderness, float eccA, float eccB) {
        double[] result = Native.call("secant_yield_stress_unequal", true, 1, yieldStress, e, slenderness, eccA, eccB);
        return (float) result[0];
    }

    /** Calculate g for k braced in double precision.
     * @param k k input in consistent units; see the user page
     * @param gb gb input in consistent units; see the user page
     * @return the g for k braced result
     * @throws StabilityException if the C library rejects the call
     */
    public static double gForKBraced(double k, double gb) {
        double[] result = Native.call("g_for_k_braced", false, 1, k, gb);
        return result[0];
    }

    /** Calculate g for k braced in float precision.
     * @param k k input in consistent units; see the user page
     * @param gb gb input in consistent units; see the user page
     * @return the g for k braced result
     * @throws StabilityException if the C library rejects the call
     */
    public static float gForKBraced(float k, float gb) {
        double[] result = Native.call("g_for_k_braced", true, 1, k, gb);
        return (float) result[0];
    }

    /** Calculate g for k sway in double precision.
     * @param k k input in consistent units; see the user page
     * @param gb gb input in consistent units; see the user page
     * @return the g for k sway result
     * @throws StabilityException if the C library rejects the call
     */
    public static double gForKSway(double k, double gb) {
        double[] result = Native.call("g_for_k_sway", false, 1, k, gb);
        return result[0];
    }

    /** Calculate g for k sway in float precision.
     * @param k k input in consistent units; see the user page
     * @param gb gb input in consistent units; see the user page
     * @return the g for k sway result
     * @throws StabilityException if the C library rejects the call
     */
    public static float gForKSway(float k, float gb) {
        double[] result = Native.call("g_for_k_sway", true, 1, k, gb);
        return (float) result[0];
    }

    /** Calculate stability functions in double precision.
     * @param p p input in consistent units; see the user page
     * @return the stability functions result
     * @throws StabilityException if the C library rejects the call
     */
    public static StabilityFunctions stabilityFunctions(double p) {
        double[] result = Native.call("stability_functions", false, 2, p);
        return new StabilityFunctions(result[0], result[1]);
    }

    /** Calculate stability functions in float precision.
     * @param p p input in consistent units; see the user page
     * @return the stability functions result
     * @throws StabilityException if the C library rejects the call
     */
    public static StabilityFunctionsF32 stabilityFunctions(float p) {
        double[] result = Native.call("stability_functions", true, 2, p);
        return new StabilityFunctionsF32((float) result[0], (float) result[1]);
    }

    /** Calculate amplification fixed uniform end in double precision.
     * @param p p input in consistent units; see the user page
     * @return the amplification fixed uniform end result
     * @throws StabilityException if the C library rejects the call
     */
    public static double amplificationFixedUniformEnd(double p) {
        double[] result = Native.call("amplification_fixed_uniform_end", false, 1, p);
        return result[0];
    }

    /** Calculate amplification fixed uniform end in float precision.
     * @param p p input in consistent units; see the user page
     * @return the amplification fixed uniform end result
     * @throws StabilityException if the C library rejects the call
     */
    public static float amplificationFixedUniformEnd(float p) {
        double[] result = Native.call("amplification_fixed_uniform_end", true, 1, p);
        return (float) result[0];
    }

    /** Calculate amplification fixed uniform mid in double precision.
     * @param p p input in consistent units; see the user page
     * @return the amplification fixed uniform mid result
     * @throws StabilityException if the C library rejects the call
     */
    public static double amplificationFixedUniformMid(double p) {
        double[] result = Native.call("amplification_fixed_uniform_mid", false, 1, p);
        return result[0];
    }

    /** Calculate amplification fixed uniform mid in float precision.
     * @param p p input in consistent units; see the user page
     * @return the amplification fixed uniform mid result
     * @throws StabilityException if the C library rejects the call
     */
    public static float amplificationFixedUniformMid(float p) {
        double[] result = Native.call("amplification_fixed_uniform_mid", true, 1, p);
        return (float) result[0];
    }

    /** Calculate amplification fixed point load in double precision.
     * @param p p input in consistent units; see the user page
     * @return the amplification fixed point load result
     * @throws StabilityException if the C library rejects the call
     */
    public static double amplificationFixedPointLoad(double p) {
        double[] result = Native.call("amplification_fixed_point_load", false, 1, p);
        return result[0];
    }

    /** Calculate amplification fixed point load in float precision.
     * @param p p input in consistent units; see the user page
     * @return the amplification fixed point load result
     * @throws StabilityException if the C library rejects the call
     */
    public static float amplificationFixedPointLoad(float p) {
        double[] result = Native.call("amplification_fixed_point_load", true, 1, p);
        return (float) result[0];
    }

    /** Calculate deflection amplification uniform load in double precision.
     * @param p p input in consistent units; see the user page
     * @return the deflection amplification uniform load result
     * @throws StabilityException if the C library rejects the call
     */
    public static double deflectionAmplificationUniformLoad(double p) {
        double[] result = Native.call("deflection_amplification_uniform_load", false, 1, p);
        return result[0];
    }

    /** Calculate deflection amplification uniform load in float precision.
     * @param p p input in consistent units; see the user page
     * @return the deflection amplification uniform load result
     * @throws StabilityException if the C library rejects the call
     */
    public static float deflectionAmplificationUniformLoad(float p) {
        double[] result = Native.call("deflection_amplification_uniform_load", true, 1, p);
        return (float) result[0];
    }

    /** Calculate deflection amplification point load in double precision.
     * @param p p input in consistent units; see the user page
     * @return the deflection amplification point load result
     * @throws StabilityException if the C library rejects the call
     */
    public static double deflectionAmplificationPointLoad(double p) {
        double[] result = Native.call("deflection_amplification_point_load", false, 1, p);
        return result[0];
    }

    /** Calculate deflection amplification point load in float precision.
     * @param p p input in consistent units; see the user page
     * @return the deflection amplification point load result
     * @throws StabilityException if the C library rejects the call
     */
    public static float deflectionAmplificationPointLoad(float p) {
        double[] result = Native.call("deflection_amplification_point_load", true, 1, p);
        return (float) result[0];
    }

    /** Calculate deflection amplification fixed uniform load in double precision.
     * @param p p input in consistent units; see the user page
     * @return the deflection amplification fixed uniform load result
     * @throws StabilityException if the C library rejects the call
     */
    public static double deflectionAmplificationFixedUniformLoad(double p) {
        double[] result = Native.call("deflection_amplification_fixed_uniform_load", false, 1, p);
        return result[0];
    }

    /** Calculate deflection amplification fixed uniform load in float precision.
     * @param p p input in consistent units; see the user page
     * @return the deflection amplification fixed uniform load result
     * @throws StabilityException if the C library rejects the call
     */
    public static float deflectionAmplificationFixedUniformLoad(float p) {
        double[] result = Native.call("deflection_amplification_fixed_uniform_load", true, 1, p);
        return (float) result[0];
    }

    /** Calculate deflection amplification fixed point load in double precision.
     * @param p p input in consistent units; see the user page
     * @return the deflection amplification fixed point load result
     * @throws StabilityException if the C library rejects the call
     */
    public static double deflectionAmplificationFixedPointLoad(double p) {
        double[] result = Native.call("deflection_amplification_fixed_point_load", false, 1, p);
        return result[0];
    }

    /** Calculate deflection amplification fixed point load in float precision.
     * @param p p input in consistent units; see the user page
     * @return the deflection amplification fixed point load result
     * @throws StabilityException if the C library rejects the call
     */
    public static float deflectionAmplificationFixedPointLoad(float p) {
        double[] result = Native.call("deflection_amplification_fixed_point_load", true, 1, p);
        return (float) result[0];
    }

    /** Calculate tangent modulus in double precision.
     * @param e e input in consistent units; see the user page
     * @param sigma02 sigma02 input in consistent units; see the user page
     * @param n n input in consistent units; see the user page
     * @param sigma sigma input in consistent units; see the user page
     * @return the tangent modulus result
     * @throws StabilityException if the C library rejects the call
     */
    public static double tangentModulus(double e, double sigma02, double n, double sigma) {
        double[] result = Native.call("tangent_modulus", false, 1, e, sigma02, n, sigma);
        return result[0];
    }

    /** Calculate tangent modulus in float precision.
     * @param e e input in consistent units; see the user page
     * @param sigma02 sigma02 input in consistent units; see the user page
     * @param n n input in consistent units; see the user page
     * @param sigma sigma input in consistent units; see the user page
     * @return the tangent modulus result
     * @throws StabilityException if the C library rejects the call
     */
    public static float tangentModulus(float e, float sigma02, float n, float sigma) {
        double[] result = Native.call("tangent_modulus", true, 1, e, sigma02, n, sigma);
        return (float) result[0];
    }

    /** Calculate tangent modulus stress in double precision.
     * @param e e input in consistent units; see the user page
     * @param sigma02 sigma02 input in consistent units; see the user page
     * @param n n input in consistent units; see the user page
     * @param slenderness slenderness input in consistent units; see the user page
     * @return the tangent modulus stress result
     * @throws StabilityException if the C library rejects the call
     */
    public static double tangentModulusStress(double e, double sigma02, double n, double slenderness) {
        double[] result = Native.call("tangent_modulus_stress", false, 1, e, sigma02, n, slenderness);
        return result[0];
    }

    /** Calculate tangent modulus stress in float precision.
     * @param e e input in consistent units; see the user page
     * @param sigma02 sigma02 input in consistent units; see the user page
     * @param n n input in consistent units; see the user page
     * @param slenderness slenderness input in consistent units; see the user page
     * @return the tangent modulus stress result
     * @throws StabilityException if the C library rejects the call
     */
    public static float tangentModulusStress(float e, float sigma02, float n, float slenderness) {
        double[] result = Native.call("tangent_modulus_stress", true, 1, e, sigma02, n, slenderness);
        return (float) result[0];
    }

    /** Calculate ltb moment monosymmetric in double precision.
     * @param e e input in consistent units; see the user page
     * @param g g input in consistent units; see the user page
     * @param iy iy input in consistent units; see the user page
     * @param j j input in consistent units; see the user page
     * @param cw cw input in consistent units; see the user page
     * @param betaX betaX input in consistent units; see the user page
     * @param l l input in consistent units; see the user page
     * @return the ltb moment monosymmetric result
     * @throws StabilityException if the C library rejects the call
     */
    public static double ltbMomentMonosymmetric(double e, double g, double iy, double j, double cw, double betaX, double l) {
        double[] result = Native.call("ltb_moment_monosymmetric", false, 1, e, g, iy, j, cw, betaX, l);
        return result[0];
    }

    /** Calculate ltb moment monosymmetric in float precision.
     * @param e e input in consistent units; see the user page
     * @param g g input in consistent units; see the user page
     * @param iy iy input in consistent units; see the user page
     * @param j j input in consistent units; see the user page
     * @param cw cw input in consistent units; see the user page
     * @param betaX betaX input in consistent units; see the user page
     * @param l l input in consistent units; see the user page
     * @return the ltb moment monosymmetric result
     * @throws StabilityException if the C library rejects the call
     */
    public static float ltbMomentMonosymmetric(float e, float g, float iy, float j, float cw, float betaX, float l) {
        double[] result = Native.call("ltb_moment_monosymmetric", true, 1, e, g, iy, j, cw, betaX, l);
        return (float) result[0];
    }

    /** Calculate plate k compression clamped in double precision.
     * @param alpha alpha input in consistent units; see the user page
     * @return the plate k compression clamped result
     * @throws StabilityException if the C library rejects the call
     */
    public static PlateResult plateKCompressionClamped(double alpha) {
        double[] result = Native.call("plate_k_compression_clamped", false, 2, alpha);
        return new PlateResult(result[0], result[1]);
    }

    /** Calculate plate k compression clamped in float precision.
     * @param alpha alpha input in consistent units; see the user page
     * @return the plate k compression clamped result
     * @throws StabilityException if the C library rejects the call
     */
    public static PlateResultF32 plateKCompressionClamped(float alpha) {
        double[] result = Native.call("plate_k_compression_clamped", true, 2, alpha);
        return new PlateResultF32((float) result[0], (float) result[1]);
    }

    /** Calculate plate k compression free edge in double precision.
     * @param alpha alpha input in consistent units; see the user page
     * @param nu nu input in consistent units; see the user page
     * @return the plate k compression free edge result
     * @throws StabilityException if the C library rejects the call
     */
    public static double plateKCompressionFreeEdge(double alpha, double nu) {
        double[] result = Native.call("plate_k_compression_free_edge", false, 1, alpha, nu);
        return result[0];
    }

    /** Calculate plate k compression free edge in float precision.
     * @param alpha alpha input in consistent units; see the user page
     * @param nu nu input in consistent units; see the user page
     * @return the plate k compression free edge result
     * @throws StabilityException if the C library rejects the call
     */
    public static float plateKCompressionFreeEdge(float alpha, float nu) {
        double[] result = Native.call("plate_k_compression_free_edge", true, 1, alpha, nu);
        return (float) result[0];
    }

    /** Decode a C status into a category.
     * @param code C status
     * @return the category
     */
    public static StabilityException.Kind errorKind(int code) {
        return StabilityException.decode((int) Native.utility("error_kind", true, code, false));
    }

    /** Read the C name for a status category.
     * @param code C status
     * @return the category name
     */
    public static String errorKindName(int code) {
        return (String) Native.utility("error_kind_name", true, code, true);
    }

    /** Read the native library version.
     * @return the version string
     */
    public static String version() {
        return (String) Native.utility("version", false, 0, true);
    }
}
