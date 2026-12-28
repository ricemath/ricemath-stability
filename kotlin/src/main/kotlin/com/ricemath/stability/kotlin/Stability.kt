// DO NOT EDIT: this file is written by tools/gen_kotlin.py from the Java package.
package com.ricemath.stability.kotlin

import com.ricemath.stability.Stability as J
/** The error of a rejected call. */
typealias StabilityException = com.ricemath.stability.StabilityException

/** One output of an uncertain call. */
typealias UncertainResult = com.ricemath.stability.UncertainResult

/** A paired result with named fields. */
typealias PlateResult = J.PlateResult

/** A paired result with named fields. */
typealias PlateResultF32 = J.PlateResultF32

/** A paired result with named fields. */
typealias FoundationResult = J.FoundationResult

/** A paired result with named fields. */
typealias FoundationResultF32 = J.FoundationResultF32

/** A paired result with named fields. */
typealias StabilityFunctions = J.StabilityFunctions

/** A paired result with named fields. */
typealias StabilityFunctionsF32 = J.StabilityFunctionsF32

/**
 * Calculate euler load in double precision.
 * @param e e input in consistent units; see the user page
 * @param i i input in consistent units; see the user page
 * @param lEff lEff input in consistent units; see the user page
 * @return the euler load result
 * @throws StabilityException if the C library rejects the call
 */
fun eulerLoad(e: Double, i: Double, lEff: Double): Double =
    J.eulerLoad(e, i, lEff)

/**
 * Calculate euler load in float precision.
 * @param e e input in consistent units; see the user page
 * @param i i input in consistent units; see the user page
 * @param lEff lEff input in consistent units; see the user page
 * @return the euler load result
 * @throws StabilityException if the C library rejects the call
 */
fun eulerLoad(e: Float, i: Float, lEff: Float): Float =
    J.eulerLoad(e, i, lEff)

/**
 * Calculate euler stress in double precision.
 * @param e e input in consistent units; see the user page
 * @param slenderness slenderness input in consistent units; see the user page
 * @return the euler stress result
 * @throws StabilityException if the C library rejects the call
 */
fun eulerStress(e: Double, slenderness: Double): Double =
    J.eulerStress(e, slenderness)

/**
 * Calculate euler stress in float precision.
 * @param e e input in consistent units; see the user page
 * @param slenderness slenderness input in consistent units; see the user page
 * @return the euler stress result
 * @throws StabilityException if the C library rejects the call
 */
fun eulerStress(e: Float, slenderness: Float): Float =
    J.eulerStress(e, slenderness)

/**
 * Calculate euler slenderness in double precision.
 * @param e e input in consistent units; see the user page
 * @param stress stress input in consistent units; see the user page
 * @return the euler slenderness result
 * @throws StabilityException if the C library rejects the call
 */
fun eulerSlenderness(e: Double, stress: Double): Double =
    J.eulerSlenderness(e, stress)

/**
 * Calculate euler slenderness in float precision.
 * @param e e input in consistent units; see the user page
 * @param stress stress input in consistent units; see the user page
 * @return the euler slenderness result
 * @throws StabilityException if the C library rejects the call
 */
fun eulerSlenderness(e: Float, stress: Float): Float =
    J.eulerSlenderness(e, stress)

/**
 * Calculate secant max stress in double precision.
 * @param sigma sigma input in consistent units; see the user page
 * @param e e input in consistent units; see the user page
 * @param slenderness slenderness input in consistent units; see the user page
 * @param ecc ecc input in consistent units; see the user page
 * @return the secant max stress result
 * @throws StabilityException if the C library rejects the call
 */
fun secantMaxStress(sigma: Double, e: Double, slenderness: Double, ecc: Double): Double =
    J.secantMaxStress(sigma, e, slenderness, ecc)

/**
 * Calculate secant max stress in float precision.
 * @param sigma sigma input in consistent units; see the user page
 * @param e e input in consistent units; see the user page
 * @param slenderness slenderness input in consistent units; see the user page
 * @param ecc ecc input in consistent units; see the user page
 * @return the secant max stress result
 * @throws StabilityException if the C library rejects the call
 */
fun secantMaxStress(sigma: Float, e: Float, slenderness: Float, ecc: Float): Float =
    J.secantMaxStress(sigma, e, slenderness, ecc)

/**
 * Calculate secant yield stress in double precision.
 * @param yieldStress yieldStress input in consistent units; see the user page
 * @param e e input in consistent units; see the user page
 * @param slenderness slenderness input in consistent units; see the user page
 * @param ecc ecc input in consistent units; see the user page
 * @return the secant yield stress result
 * @throws StabilityException if the C library rejects the call
 */
fun secantYieldStress(yieldStress: Double, e: Double, slenderness: Double, ecc: Double): Double =
    J.secantYieldStress(yieldStress, e, slenderness, ecc)

/**
 * Calculate secant yield stress in float precision.
 * @param yieldStress yieldStress input in consistent units; see the user page
 * @param e e input in consistent units; see the user page
 * @param slenderness slenderness input in consistent units; see the user page
 * @param ecc ecc input in consistent units; see the user page
 * @return the secant yield stress result
 * @throws StabilityException if the C library rejects the call
 */
fun secantYieldStress(yieldStress: Float, e: Float, slenderness: Float, ecc: Float): Float =
    J.secantYieldStress(yieldStress, e, slenderness, ecc)

/**
 * Calculate johnson transition in double precision.
 * @param yieldStress yieldStress input in consistent units; see the user page
 * @param e e input in consistent units; see the user page
 * @return the johnson transition result
 * @throws StabilityException if the C library rejects the call
 */
fun johnsonTransition(yieldStress: Double, e: Double): Double =
    J.johnsonTransition(yieldStress, e)

/**
 * Calculate johnson transition in float precision.
 * @param yieldStress yieldStress input in consistent units; see the user page
 * @param e e input in consistent units; see the user page
 * @return the johnson transition result
 * @throws StabilityException if the C library rejects the call
 */
fun johnsonTransition(yieldStress: Float, e: Float): Float =
    J.johnsonTransition(yieldStress, e)

/**
 * Calculate johnson stress in double precision.
 * @param yieldStress yieldStress input in consistent units; see the user page
 * @param e e input in consistent units; see the user page
 * @param slenderness slenderness input in consistent units; see the user page
 * @return the johnson stress result
 * @throws StabilityException if the C library rejects the call
 */
fun johnsonStress(yieldStress: Double, e: Double, slenderness: Double): Double =
    J.johnsonStress(yieldStress, e, slenderness)

/**
 * Calculate johnson stress in float precision.
 * @param yieldStress yieldStress input in consistent units; see the user page
 * @param e e input in consistent units; see the user page
 * @param slenderness slenderness input in consistent units; see the user page
 * @return the johnson stress result
 * @throws StabilityException if the C library rejects the call
 */
fun johnsonStress(yieldStress: Float, e: Float, slenderness: Float): Float =
    J.johnsonStress(yieldStress, e, slenderness)

/**
 * Calculate rankine stress in double precision.
 * @param yieldStress yieldStress input in consistent units; see the user page
 * @param e e input in consistent units; see the user page
 * @param slenderness slenderness input in consistent units; see the user page
 * @return the rankine stress result
 * @throws StabilityException if the C library rejects the call
 */
fun rankineStress(yieldStress: Double, e: Double, slenderness: Double): Double =
    J.rankineStress(yieldStress, e, slenderness)

/**
 * Calculate rankine stress in float precision.
 * @param yieldStress yieldStress input in consistent units; see the user page
 * @param e e input in consistent units; see the user page
 * @param slenderness slenderness input in consistent units; see the user page
 * @return the rankine stress result
 * @throws StabilityException if the C library rejects the call
 */
fun rankineStress(yieldStress: Float, e: Float, slenderness: Float): Float =
    J.rankineStress(yieldStress, e, slenderness)

/**
 * Calculate k braced in double precision.
 * @param ga ga input in consistent units; see the user page
 * @param gb gb input in consistent units; see the user page
 * @return the k braced result
 * @throws StabilityException if the C library rejects the call
 */
fun kBraced(ga: Double, gb: Double): Double =
    J.kBraced(ga, gb)

/**
 * Calculate k braced in float precision.
 * @param ga ga input in consistent units; see the user page
 * @param gb gb input in consistent units; see the user page
 * @return the k braced result
 * @throws StabilityException if the C library rejects the call
 */
fun kBraced(ga: Float, gb: Float): Float =
    J.kBraced(ga, gb)

/**
 * Calculate k sway in double precision.
 * @param ga ga input in consistent units; see the user page
 * @param gb gb input in consistent units; see the user page
 * @return the k sway result
 * @throws StabilityException if the C library rejects the call
 */
fun kSway(ga: Double, gb: Double): Double =
    J.kSway(ga, gb)

/**
 * Calculate k sway in float precision.
 * @param ga ga input in consistent units; see the user page
 * @param gb gb input in consistent units; see the user page
 * @return the k sway result
 * @throws StabilityException if the C library rejects the call
 */
fun kSway(ga: Float, gb: Float): Float =
    J.kSway(ga, gb)

/**
 * Calculate torsional load in double precision.
 * @param e e input in consistent units; see the user page
 * @param g g input in consistent units; see the user page
 * @param j j input in consistent units; see the user page
 * @param cw cw input in consistent units; see the user page
 * @param lZ lZ input in consistent units; see the user page
 * @param r0 r0 input in consistent units; see the user page
 * @return the torsional load result
 * @throws StabilityException if the C library rejects the call
 */
fun torsionalLoad(e: Double, g: Double, j: Double, cw: Double, lZ: Double, r0: Double): Double =
    J.torsionalLoad(e, g, j, cw, lZ, r0)

/**
 * Calculate torsional load in float precision.
 * @param e e input in consistent units; see the user page
 * @param g g input in consistent units; see the user page
 * @param j j input in consistent units; see the user page
 * @param cw cw input in consistent units; see the user page
 * @param lZ lZ input in consistent units; see the user page
 * @param r0 r0 input in consistent units; see the user page
 * @return the torsional load result
 * @throws StabilityException if the C library rejects the call
 */
fun torsionalLoad(e: Float, g: Float, j: Float, cw: Float, lZ: Float, r0: Float): Float =
    J.torsionalLoad(e, g, j, cw, lZ, r0)

/**
 * Calculate flexural torsional symmetric in double precision.
 * @param py py input in consistent units; see the user page
 * @param pz pz input in consistent units; see the user page
 * @param h h input in consistent units; see the user page
 * @return the flexural torsional symmetric result
 * @throws StabilityException if the C library rejects the call
 */
fun flexuralTorsionalSymmetric(py: Double, pz: Double, h: Double): Double =
    J.flexuralTorsionalSymmetric(py, pz, h)

/**
 * Calculate flexural torsional symmetric in float precision.
 * @param py py input in consistent units; see the user page
 * @param pz pz input in consistent units; see the user page
 * @param h h input in consistent units; see the user page
 * @return the flexural torsional symmetric result
 * @throws StabilityException if the C library rejects the call
 */
fun flexuralTorsionalSymmetric(py: Float, pz: Float, h: Float): Float =
    J.flexuralTorsionalSymmetric(py, pz, h)

/**
 * Calculate flexural torsional load in double precision.
 * @param px px input in consistent units; see the user page
 * @param py py input in consistent units; see the user page
 * @param pz pz input in consistent units; see the user page
 * @param x0 x0 input in consistent units; see the user page
 * @param y0 y0 input in consistent units; see the user page
 * @param r0 r0 input in consistent units; see the user page
 * @return the flexural torsional load result
 * @throws StabilityException if the C library rejects the call
 */
fun flexuralTorsionalLoad(px: Double, py: Double, pz: Double, x0: Double, y0: Double, r0: Double): Double =
    J.flexuralTorsionalLoad(px, py, pz, x0, y0, r0)

/**
 * Calculate flexural torsional load in float precision.
 * @param px px input in consistent units; see the user page
 * @param py py input in consistent units; see the user page
 * @param pz pz input in consistent units; see the user page
 * @param x0 x0 input in consistent units; see the user page
 * @param y0 y0 input in consistent units; see the user page
 * @param r0 r0 input in consistent units; see the user page
 * @return the flexural torsional load result
 * @throws StabilityException if the C library rejects the call
 */
fun flexuralTorsionalLoad(px: Float, py: Float, pz: Float, x0: Float, y0: Float, r0: Float): Float =
    J.flexuralTorsionalLoad(px, py, pz, x0, y0, r0)

/**
 * Calculate ltb moment in double precision.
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
fun ltbMoment(e: Double, g: Double, iy: Double, j: Double, cw: Double, l: Double, k: Double, kw: Double): Double =
    J.ltbMoment(e, g, iy, j, cw, l, k, kw)

/**
 * Calculate ltb moment in float precision.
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
fun ltbMoment(e: Float, g: Float, iy: Float, j: Float, cw: Float, l: Float, k: Float, kw: Float): Float =
    J.ltbMoment(e, g, iy, j, cw, l, k, kw)

/**
 * Calculate ltb length in double precision.
 * @param e e input in consistent units; see the user page
 * @param g g input in consistent units; see the user page
 * @param iy iy input in consistent units; see the user page
 * @param j j input in consistent units; see the user page
 * @param cw cw input in consistent units; see the user page
 * @param m m input in consistent units; see the user page
 * @return the ltb length result
 * @throws StabilityException if the C library rejects the call
 */
fun ltbLength(e: Double, g: Double, iy: Double, j: Double, cw: Double, m: Double): Double =
    J.ltbLength(e, g, iy, j, cw, m)

/**
 * Calculate ltb length in float precision.
 * @param e e input in consistent units; see the user page
 * @param g g input in consistent units; see the user page
 * @param iy iy input in consistent units; see the user page
 * @param j j input in consistent units; see the user page
 * @param cw cw input in consistent units; see the user page
 * @param m m input in consistent units; see the user page
 * @return the ltb length result
 * @throws StabilityException if the C library rejects the call
 */
fun ltbLength(e: Float, g: Float, iy: Float, j: Float, cw: Float, m: Float): Float =
    J.ltbLength(e, g, iy, j, cw, m)

/**
 * Calculate plate k compression in double precision.
 * @param alpha alpha input in consistent units; see the user page
 * @return the plate k compression result
 * @throws StabilityException if the C library rejects the call
 */
fun plateKCompression(alpha: Double): PlateResult =
    J.plateKCompression(alpha)

/**
 * Calculate plate k compression in float precision.
 * @param alpha alpha input in consistent units; see the user page
 * @return the plate k compression result
 * @throws StabilityException if the C library rejects the call
 */
fun plateKCompression(alpha: Float): PlateResultF32 =
    J.plateKCompression(alpha)

/**
 * Calculate plate k biaxial in double precision.
 * @param alpha alpha input in consistent units; see the user page
 * @param phi phi input in consistent units; see the user page
 * @return the plate k biaxial result
 * @throws StabilityException if the C library rejects the call
 */
fun plateKBiaxial(alpha: Double, phi: Double): PlateResult =
    J.plateKBiaxial(alpha, phi)

/**
 * Calculate plate k biaxial in float precision.
 * @param alpha alpha input in consistent units; see the user page
 * @param phi phi input in consistent units; see the user page
 * @return the plate k biaxial result
 * @throws StabilityException if the C library rejects the call
 */
fun plateKBiaxial(alpha: Float, phi: Float): PlateResultF32 =
    J.plateKBiaxial(alpha, phi)

/**
 * Calculate plate critical stress in double precision.
 * @param k k input in consistent units; see the user page
 * @param e e input in consistent units; see the user page
 * @param nu nu input in consistent units; see the user page
 * @param t t input in consistent units; see the user page
 * @param b b input in consistent units; see the user page
 * @return the plate critical stress result
 * @throws StabilityException if the C library rejects the call
 */
fun plateCriticalStress(k: Double, e: Double, nu: Double, t: Double, b: Double): Double =
    J.plateCriticalStress(k, e, nu, t, b)

/**
 * Calculate plate critical stress in float precision.
 * @param k k input in consistent units; see the user page
 * @param e e input in consistent units; see the user page
 * @param nu nu input in consistent units; see the user page
 * @param t t input in consistent units; see the user page
 * @param b b input in consistent units; see the user page
 * @return the plate critical stress result
 * @throws StabilityException if the C library rejects the call
 */
fun plateCriticalStress(k: Float, e: Float, nu: Float, t: Float, b: Float): Float =
    J.plateCriticalStress(k, e, nu, t, b)

/**
 * Calculate amplification uniform load in double precision.
 * @param p p input in consistent units; see the user page
 * @return the amplification uniform load result
 * @throws StabilityException if the C library rejects the call
 */
fun amplificationUniformLoad(p: Double): Double =
    J.amplificationUniformLoad(p)

/**
 * Calculate amplification uniform load in float precision.
 * @param p p input in consistent units; see the user page
 * @return the amplification uniform load result
 * @throws StabilityException if the C library rejects the call
 */
fun amplificationUniformLoad(p: Float): Float =
    J.amplificationUniformLoad(p)

/**
 * Calculate amplification point load in double precision.
 * @param p p input in consistent units; see the user page
 * @return the amplification point load result
 * @throws StabilityException if the C library rejects the call
 */
fun amplificationPointLoad(p: Double): Double =
    J.amplificationPointLoad(p)

/**
 * Calculate amplification point load in float precision.
 * @param p p input in consistent units; see the user page
 * @return the amplification point load result
 * @throws StabilityException if the C library rejects the call
 */
fun amplificationPointLoad(p: Float): Float =
    J.amplificationPointLoad(p)

/**
 * Calculate amplification end moments in double precision.
 * @param p p input in consistent units; see the user page
 * @param beta beta input in consistent units; see the user page
 * @return the amplification end moments result
 * @throws StabilityException if the C library rejects the call
 */
fun amplificationEndMoments(p: Double, beta: Double): Double =
    J.amplificationEndMoments(p, beta)

/**
 * Calculate amplification end moments in float precision.
 * @param p p input in consistent units; see the user page
 * @param beta beta input in consistent units; see the user page
 * @return the amplification end moments result
 * @throws StabilityException if the C library rejects the call
 */
fun amplificationEndMoments(p: Float, beta: Float): Float =
    J.amplificationEndMoments(p, beta)

/**
 * Calculate stepped column factor in double precision.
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
fun steppedColumnFactor(e: Double, i1: Double, l1: Double, n1: Double, i2: Double, l2: Double, n2: Double): Double =
    J.steppedColumnFactor(e, i1, l1, n1, i2, l2, n2)

/**
 * Calculate stepped column factor in float precision.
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
fun steppedColumnFactor(e: Float, i1: Float, l1: Float, n1: Float, i2: Float, l2: Float, n2: Float): Float =
    J.steppedColumnFactor(e, i1, l1, n1, i2, l2, n2)

/**
 * Calculate euler load foundation in double precision.
 * @param e e input in consistent units; see the user page
 * @param i i input in consistent units; see the user page
 * @param l l input in consistent units; see the user page
 * @param kF kF input in consistent units; see the user page
 * @return the euler load foundation result
 * @throws StabilityException if the C library rejects the call
 */
fun eulerLoadFoundation(e: Double, i: Double, l: Double, kF: Double): FoundationResult =
    J.eulerLoadFoundation(e, i, l, kF)

/**
 * Calculate euler load foundation in float precision.
 * @param e e input in consistent units; see the user page
 * @param i i input in consistent units; see the user page
 * @param l l input in consistent units; see the user page
 * @param kF kF input in consistent units; see the user page
 * @return the euler load foundation result
 * @throws StabilityException if the C library rejects the call
 */
fun eulerLoadFoundation(e: Float, i: Float, l: Float, kF: Float): FoundationResultF32 =
    J.eulerLoadFoundation(e, i, l, kF)

/**
 * Calculate secant max stress unequal in double precision.
 * @param sigma sigma input in consistent units; see the user page
 * @param e e input in consistent units; see the user page
 * @param slenderness slenderness input in consistent units; see the user page
 * @param eccA eccA input in consistent units; see the user page
 * @param eccB eccB input in consistent units; see the user page
 * @return the secant max stress unequal result
 * @throws StabilityException if the C library rejects the call
 */
fun secantMaxStressUnequal(sigma: Double, e: Double, slenderness: Double, eccA: Double, eccB: Double): Double =
    J.secantMaxStressUnequal(sigma, e, slenderness, eccA, eccB)

/**
 * Calculate secant max stress unequal in float precision.
 * @param sigma sigma input in consistent units; see the user page
 * @param e e input in consistent units; see the user page
 * @param slenderness slenderness input in consistent units; see the user page
 * @param eccA eccA input in consistent units; see the user page
 * @param eccB eccB input in consistent units; see the user page
 * @return the secant max stress unequal result
 * @throws StabilityException if the C library rejects the call
 */
fun secantMaxStressUnequal(sigma: Float, e: Float, slenderness: Float, eccA: Float, eccB: Float): Float =
    J.secantMaxStressUnequal(sigma, e, slenderness, eccA, eccB)

/**
 * Calculate secant yield stress unequal in double precision.
 * @param yieldStress yieldStress input in consistent units; see the user page
 * @param e e input in consistent units; see the user page
 * @param slenderness slenderness input in consistent units; see the user page
 * @param eccA eccA input in consistent units; see the user page
 * @param eccB eccB input in consistent units; see the user page
 * @return the secant yield stress unequal result
 * @throws StabilityException if the C library rejects the call
 */
fun secantYieldStressUnequal(yieldStress: Double, e: Double, slenderness: Double, eccA: Double, eccB: Double): Double =
    J.secantYieldStressUnequal(yieldStress, e, slenderness, eccA, eccB)

/**
 * Calculate secant yield stress unequal in float precision.
 * @param yieldStress yieldStress input in consistent units; see the user page
 * @param e e input in consistent units; see the user page
 * @param slenderness slenderness input in consistent units; see the user page
 * @param eccA eccA input in consistent units; see the user page
 * @param eccB eccB input in consistent units; see the user page
 * @return the secant yield stress unequal result
 * @throws StabilityException if the C library rejects the call
 */
fun secantYieldStressUnequal(yieldStress: Float, e: Float, slenderness: Float, eccA: Float, eccB: Float): Float =
    J.secantYieldStressUnequal(yieldStress, e, slenderness, eccA, eccB)

/**
 * Calculate g for k braced in double precision.
 * @param k k input in consistent units; see the user page
 * @param gb gb input in consistent units; see the user page
 * @return the g for k braced result
 * @throws StabilityException if the C library rejects the call
 */
fun gForKBraced(k: Double, gb: Double): Double =
    J.gForKBraced(k, gb)

/**
 * Calculate g for k braced in float precision.
 * @param k k input in consistent units; see the user page
 * @param gb gb input in consistent units; see the user page
 * @return the g for k braced result
 * @throws StabilityException if the C library rejects the call
 */
fun gForKBraced(k: Float, gb: Float): Float =
    J.gForKBraced(k, gb)

/**
 * Calculate g for k sway in double precision.
 * @param k k input in consistent units; see the user page
 * @param gb gb input in consistent units; see the user page
 * @return the g for k sway result
 * @throws StabilityException if the C library rejects the call
 */
fun gForKSway(k: Double, gb: Double): Double =
    J.gForKSway(k, gb)

/**
 * Calculate g for k sway in float precision.
 * @param k k input in consistent units; see the user page
 * @param gb gb input in consistent units; see the user page
 * @return the g for k sway result
 * @throws StabilityException if the C library rejects the call
 */
fun gForKSway(k: Float, gb: Float): Float =
    J.gForKSway(k, gb)

/**
 * Calculate stability functions in double precision.
 * @param p p input in consistent units; see the user page
 * @return the stability functions result
 * @throws StabilityException if the C library rejects the call
 */
fun stabilityFunctions(p: Double): StabilityFunctions =
    J.stabilityFunctions(p)

/**
 * Calculate stability functions in float precision.
 * @param p p input in consistent units; see the user page
 * @return the stability functions result
 * @throws StabilityException if the C library rejects the call
 */
fun stabilityFunctions(p: Float): StabilityFunctionsF32 =
    J.stabilityFunctions(p)

/**
 * Calculate amplification fixed uniform end in double precision.
 * @param p p input in consistent units; see the user page
 * @return the amplification fixed uniform end result
 * @throws StabilityException if the C library rejects the call
 */
fun amplificationFixedUniformEnd(p: Double): Double =
    J.amplificationFixedUniformEnd(p)

/**
 * Calculate amplification fixed uniform end in float precision.
 * @param p p input in consistent units; see the user page
 * @return the amplification fixed uniform end result
 * @throws StabilityException if the C library rejects the call
 */
fun amplificationFixedUniformEnd(p: Float): Float =
    J.amplificationFixedUniformEnd(p)

/**
 * Calculate amplification fixed uniform mid in double precision.
 * @param p p input in consistent units; see the user page
 * @return the amplification fixed uniform mid result
 * @throws StabilityException if the C library rejects the call
 */
fun amplificationFixedUniformMid(p: Double): Double =
    J.amplificationFixedUniformMid(p)

/**
 * Calculate amplification fixed uniform mid in float precision.
 * @param p p input in consistent units; see the user page
 * @return the amplification fixed uniform mid result
 * @throws StabilityException if the C library rejects the call
 */
fun amplificationFixedUniformMid(p: Float): Float =
    J.amplificationFixedUniformMid(p)

/**
 * Calculate amplification fixed point load in double precision.
 * @param p p input in consistent units; see the user page
 * @return the amplification fixed point load result
 * @throws StabilityException if the C library rejects the call
 */
fun amplificationFixedPointLoad(p: Double): Double =
    J.amplificationFixedPointLoad(p)

/**
 * Calculate amplification fixed point load in float precision.
 * @param p p input in consistent units; see the user page
 * @return the amplification fixed point load result
 * @throws StabilityException if the C library rejects the call
 */
fun amplificationFixedPointLoad(p: Float): Float =
    J.amplificationFixedPointLoad(p)

/**
 * Calculate deflection amplification uniform load in double precision.
 * @param p p input in consistent units; see the user page
 * @return the deflection amplification uniform load result
 * @throws StabilityException if the C library rejects the call
 */
fun deflectionAmplificationUniformLoad(p: Double): Double =
    J.deflectionAmplificationUniformLoad(p)

/**
 * Calculate deflection amplification uniform load in float precision.
 * @param p p input in consistent units; see the user page
 * @return the deflection amplification uniform load result
 * @throws StabilityException if the C library rejects the call
 */
fun deflectionAmplificationUniformLoad(p: Float): Float =
    J.deflectionAmplificationUniformLoad(p)

/**
 * Calculate deflection amplification point load in double precision.
 * @param p p input in consistent units; see the user page
 * @return the deflection amplification point load result
 * @throws StabilityException if the C library rejects the call
 */
fun deflectionAmplificationPointLoad(p: Double): Double =
    J.deflectionAmplificationPointLoad(p)

/**
 * Calculate deflection amplification point load in float precision.
 * @param p p input in consistent units; see the user page
 * @return the deflection amplification point load result
 * @throws StabilityException if the C library rejects the call
 */
fun deflectionAmplificationPointLoad(p: Float): Float =
    J.deflectionAmplificationPointLoad(p)

/**
 * Calculate deflection amplification fixed uniform load in double precision.
 * @param p p input in consistent units; see the user page
 * @return the deflection amplification fixed uniform load result
 * @throws StabilityException if the C library rejects the call
 */
fun deflectionAmplificationFixedUniformLoad(p: Double): Double =
    J.deflectionAmplificationFixedUniformLoad(p)

/**
 * Calculate deflection amplification fixed uniform load in float precision.
 * @param p p input in consistent units; see the user page
 * @return the deflection amplification fixed uniform load result
 * @throws StabilityException if the C library rejects the call
 */
fun deflectionAmplificationFixedUniformLoad(p: Float): Float =
    J.deflectionAmplificationFixedUniformLoad(p)

/**
 * Calculate deflection amplification fixed point load in double precision.
 * @param p p input in consistent units; see the user page
 * @return the deflection amplification fixed point load result
 * @throws StabilityException if the C library rejects the call
 */
fun deflectionAmplificationFixedPointLoad(p: Double): Double =
    J.deflectionAmplificationFixedPointLoad(p)

/**
 * Calculate deflection amplification fixed point load in float precision.
 * @param p p input in consistent units; see the user page
 * @return the deflection amplification fixed point load result
 * @throws StabilityException if the C library rejects the call
 */
fun deflectionAmplificationFixedPointLoad(p: Float): Float =
    J.deflectionAmplificationFixedPointLoad(p)

/**
 * Calculate tangent modulus in double precision.
 * @param e e input in consistent units; see the user page
 * @param sigma02 sigma02 input in consistent units; see the user page
 * @param n n input in consistent units; see the user page
 * @param sigma sigma input in consistent units; see the user page
 * @return the tangent modulus result
 * @throws StabilityException if the C library rejects the call
 */
fun tangentModulus(e: Double, sigma02: Double, n: Double, sigma: Double): Double =
    J.tangentModulus(e, sigma02, n, sigma)

/**
 * Calculate tangent modulus in float precision.
 * @param e e input in consistent units; see the user page
 * @param sigma02 sigma02 input in consistent units; see the user page
 * @param n n input in consistent units; see the user page
 * @param sigma sigma input in consistent units; see the user page
 * @return the tangent modulus result
 * @throws StabilityException if the C library rejects the call
 */
fun tangentModulus(e: Float, sigma02: Float, n: Float, sigma: Float): Float =
    J.tangentModulus(e, sigma02, n, sigma)

/**
 * Calculate tangent modulus stress in double precision.
 * @param e e input in consistent units; see the user page
 * @param sigma02 sigma02 input in consistent units; see the user page
 * @param n n input in consistent units; see the user page
 * @param slenderness slenderness input in consistent units; see the user page
 * @return the tangent modulus stress result
 * @throws StabilityException if the C library rejects the call
 */
fun tangentModulusStress(e: Double, sigma02: Double, n: Double, slenderness: Double): Double =
    J.tangentModulusStress(e, sigma02, n, slenderness)

/**
 * Calculate tangent modulus stress in float precision.
 * @param e e input in consistent units; see the user page
 * @param sigma02 sigma02 input in consistent units; see the user page
 * @param n n input in consistent units; see the user page
 * @param slenderness slenderness input in consistent units; see the user page
 * @return the tangent modulus stress result
 * @throws StabilityException if the C library rejects the call
 */
fun tangentModulusStress(e: Float, sigma02: Float, n: Float, slenderness: Float): Float =
    J.tangentModulusStress(e, sigma02, n, slenderness)

/**
 * Calculate ltb moment monosymmetric in double precision.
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
fun ltbMomentMonosymmetric(e: Double, g: Double, iy: Double, j: Double, cw: Double, betaX: Double, l: Double): Double =
    J.ltbMomentMonosymmetric(e, g, iy, j, cw, betaX, l)

/**
 * Calculate ltb moment monosymmetric in float precision.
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
fun ltbMomentMonosymmetric(e: Float, g: Float, iy: Float, j: Float, cw: Float, betaX: Float, l: Float): Float =
    J.ltbMomentMonosymmetric(e, g, iy, j, cw, betaX, l)

/**
 * Calculate plate k compression clamped in double precision.
 * @param alpha alpha input in consistent units; see the user page
 * @return the plate k compression clamped result
 * @throws StabilityException if the C library rejects the call
 */
fun plateKCompressionClamped(alpha: Double): PlateResult =
    J.plateKCompressionClamped(alpha)

/**
 * Calculate plate k compression clamped in float precision.
 * @param alpha alpha input in consistent units; see the user page
 * @return the plate k compression clamped result
 * @throws StabilityException if the C library rejects the call
 */
fun plateKCompressionClamped(alpha: Float): PlateResultF32 =
    J.plateKCompressionClamped(alpha)

/**
 * Calculate plate k compression free edge in double precision.
 * @param alpha alpha input in consistent units; see the user page
 * @param nu nu input in consistent units; see the user page
 * @return the plate k compression free edge result
 * @throws StabilityException if the C library rejects the call
 */
fun plateKCompressionFreeEdge(alpha: Double, nu: Double): Double =
    J.plateKCompressionFreeEdge(alpha, nu)

/**
 * Calculate plate k compression free edge in float precision.
 * @param alpha alpha input in consistent units; see the user page
 * @param nu nu input in consistent units; see the user page
 * @return the plate k compression free edge result
 * @throws StabilityException if the C library rejects the call
 */
fun plateKCompressionFreeEdge(alpha: Float, nu: Float): Float =
    J.plateKCompressionFreeEdge(alpha, nu)

/**
 * Calculate euler load with uncertainty.
 * @param e measured e input, in the plain order
 * @param i measured i input, in the plain order
 * @param lEff measured lEff input, in the plain order
 * @return the result; the near_limit warning names the input
 * @throws StabilityException if the C library rejects the call, or no output is available
 */
fun eulerLoad(e: Measured, i: Measured, lEff: Measured): UncertainResult =
    J.eulerLoad(e.toJava(), i.toJava(), lEff.toJava())

/**
 * Calculate euler stress with uncertainty.
 * @param e measured e input, in the plain order
 * @param slenderness measured slenderness input, in the plain order
 * @return the result; the near_limit warning names the input
 * @throws StabilityException if the C library rejects the call, or no output is available
 */
fun eulerStress(e: Measured, slenderness: Measured): UncertainResult =
    J.eulerStress(e.toJava(), slenderness.toJava())

/**
 * Calculate euler slenderness with uncertainty.
 * @param e measured e input, in the plain order
 * @param stress measured stress input, in the plain order
 * @return the result; the near_limit warning names the input
 * @throws StabilityException if the C library rejects the call, or no output is available
 */
fun eulerSlenderness(e: Measured, stress: Measured): UncertainResult =
    J.eulerSlenderness(e.toJava(), stress.toJava())

/**
 * Calculate secant max stress with uncertainty.
 * @param sigma measured sigma input, in the plain order
 * @param e measured e input, in the plain order
 * @param slenderness measured slenderness input, in the plain order
 * @param ecc measured ecc input, in the plain order
 * @return the result; the near_limit warning names the input
 * @throws StabilityException if the C library rejects the call, or no output is available
 */
fun secantMaxStress(sigma: Measured, e: Measured, slenderness: Measured, ecc: Measured): UncertainResult =
    J.secantMaxStress(sigma.toJava(), e.toJava(), slenderness.toJava(), ecc.toJava())

/**
 * Calculate secant yield stress with uncertainty.
 * @param yieldStress measured yieldStress input, in the plain order
 * @param e measured e input, in the plain order
 * @param slenderness measured slenderness input, in the plain order
 * @param ecc measured ecc input, in the plain order
 * @return the result; the near_limit warning names the input
 * @throws StabilityException if the C library rejects the call, or no output is available
 */
fun secantYieldStress(yieldStress: Measured, e: Measured, slenderness: Measured, ecc: Measured): UncertainResult =
    J.secantYieldStress(yieldStress.toJava(), e.toJava(), slenderness.toJava(), ecc.toJava())

/**
 * Calculate johnson transition with uncertainty.
 * @param yieldStress measured yieldStress input, in the plain order
 * @param e measured e input, in the plain order
 * @return the result; the near_limit warning names the input
 * @throws StabilityException if the C library rejects the call, or no output is available
 */
fun johnsonTransition(yieldStress: Measured, e: Measured): UncertainResult =
    J.johnsonTransition(yieldStress.toJava(), e.toJava())

/**
 * Calculate johnson stress with uncertainty.
 * @param yieldStress measured yieldStress input, in the plain order
 * @param e measured e input, in the plain order
 * @param slenderness measured slenderness input, in the plain order
 * @return the result; the near_limit warning names the input
 * @throws StabilityException if the C library rejects the call, or no output is available
 */
fun johnsonStress(yieldStress: Measured, e: Measured, slenderness: Measured): UncertainResult =
    J.johnsonStress(yieldStress.toJava(), e.toJava(), slenderness.toJava())

/**
 * Calculate rankine stress with uncertainty.
 * @param yieldStress measured yieldStress input, in the plain order
 * @param e measured e input, in the plain order
 * @param slenderness measured slenderness input, in the plain order
 * @return the result; the near_limit warning names the input
 * @throws StabilityException if the C library rejects the call, or no output is available
 */
fun rankineStress(yieldStress: Measured, e: Measured, slenderness: Measured): UncertainResult =
    J.rankineStress(yieldStress.toJava(), e.toJava(), slenderness.toJava())

/**
 * Calculate k braced with uncertainty.
 * @param ga measured ga input, in the plain order
 * @param gb measured gb input, in the plain order
 * @return the result; the near_limit warning names the input
 * @throws StabilityException if the C library rejects the call, or no output is available
 */
fun kBraced(ga: Measured, gb: Measured): UncertainResult =
    J.kBraced(ga.toJava(), gb.toJava())

/**
 * Calculate k sway with uncertainty.
 * @param ga measured ga input, in the plain order
 * @param gb measured gb input, in the plain order
 * @return the result; the near_limit warning names the input
 * @throws StabilityException if the C library rejects the call, or no output is available
 */
fun kSway(ga: Measured, gb: Measured): UncertainResult =
    J.kSway(ga.toJava(), gb.toJava())

/**
 * Calculate torsional load with uncertainty.
 * @param e measured e input, in the plain order
 * @param g measured g input, in the plain order
 * @param j measured j input, in the plain order
 * @param cw measured cw input, in the plain order
 * @param lZ measured lZ input, in the plain order
 * @param r0 measured r0 input, in the plain order
 * @return the result; the near_limit warning names the input
 * @throws StabilityException if the C library rejects the call, or no output is available
 */
fun torsionalLoad(e: Measured, g: Measured, j: Measured, cw: Measured, lZ: Measured, r0: Measured): UncertainResult =
    J.torsionalLoad(e.toJava(), g.toJava(), j.toJava(), cw.toJava(), lZ.toJava(), r0.toJava())

/**
 * Calculate flexural torsional symmetric with uncertainty.
 * @param py measured py input, in the plain order
 * @param pz measured pz input, in the plain order
 * @param h measured h input, in the plain order
 * @return the result; the near_limit warning names the input
 * @throws StabilityException if the C library rejects the call, or no output is available
 */
fun flexuralTorsionalSymmetric(py: Measured, pz: Measured, h: Measured): UncertainResult =
    J.flexuralTorsionalSymmetric(py.toJava(), pz.toJava(), h.toJava())

/**
 * Calculate flexural torsional load with uncertainty.
 * @param px measured px input, in the plain order
 * @param py measured py input, in the plain order
 * @param pz measured pz input, in the plain order
 * @param x0 measured x0 input, in the plain order
 * @param y0 measured y0 input, in the plain order
 * @param r0 measured r0 input, in the plain order
 * @return the result; the near_limit warning names the input
 * @throws StabilityException if the C library rejects the call, or no output is available
 */
fun flexuralTorsionalLoad(px: Measured, py: Measured, pz: Measured, x0: Measured, y0: Measured, r0: Measured): UncertainResult =
    J.flexuralTorsionalLoad(px.toJava(), py.toJava(), pz.toJava(), x0.toJava(), y0.toJava(), r0.toJava())

/**
 * Calculate ltb moment with uncertainty.
 * @param e measured e input, in the plain order
 * @param g measured g input, in the plain order
 * @param iy measured iy input, in the plain order
 * @param j measured j input, in the plain order
 * @param cw measured cw input, in the plain order
 * @param l measured l input, in the plain order
 * @param k measured k input, in the plain order
 * @param kw measured kw input, in the plain order
 * @return the result; the near_limit warning names the input
 * @throws StabilityException if the C library rejects the call, or no output is available
 */
fun ltbMoment(e: Measured, g: Measured, iy: Measured, j: Measured, cw: Measured, l: Measured, k: Measured, kw: Measured): UncertainResult =
    J.ltbMoment(e.toJava(), g.toJava(), iy.toJava(), j.toJava(), cw.toJava(), l.toJava(), k.toJava(), kw.toJava())

/**
 * Calculate ltb length with uncertainty.
 * @param e measured e input, in the plain order
 * @param g measured g input, in the plain order
 * @param iy measured iy input, in the plain order
 * @param j measured j input, in the plain order
 * @param cw measured cw input, in the plain order
 * @param m measured m input, in the plain order
 * @return the result; the near_limit warning names the input
 * @throws StabilityException if the C library rejects the call, or no output is available
 */
fun ltbLength(e: Measured, g: Measured, iy: Measured, j: Measured, cw: Measured, m: Measured): UncertainResult =
    J.ltbLength(e.toJava(), g.toJava(), iy.toJava(), j.toJava(), cw.toJava(), m.toJava())

/**
 * Calculate plate k compression with uncertainty.
 * @param alpha measured alpha input, in the plain order
 * @return the results, one per output; the near_limit warning names the input
 * @throws StabilityException if the C library rejects the call, or no output is available
 */
fun plateKCompression(alpha: Measured): Array<UncertainResult> =
    J.plateKCompression(alpha.toJava())

/**
 * Calculate plate k biaxial with uncertainty.
 * @param alpha measured alpha input, in the plain order
 * @param phi measured phi input, in the plain order
 * @return the results, one per output; the near_limit warning names the input
 * @throws StabilityException if the C library rejects the call, or no output is available
 */
fun plateKBiaxial(alpha: Measured, phi: Measured): Array<UncertainResult> =
    J.plateKBiaxial(alpha.toJava(), phi.toJava())

/**
 * Calculate plate critical stress with uncertainty.
 * @param k measured k input, in the plain order
 * @param e measured e input, in the plain order
 * @param nu measured nu input, in the plain order
 * @param t measured t input, in the plain order
 * @param b measured b input, in the plain order
 * @return the result; the near_limit warning names the input
 * @throws StabilityException if the C library rejects the call, or no output is available
 */
fun plateCriticalStress(k: Measured, e: Measured, nu: Measured, t: Measured, b: Measured): UncertainResult =
    J.plateCriticalStress(k.toJava(), e.toJava(), nu.toJava(), t.toJava(), b.toJava())

/**
 * Calculate amplification uniform load with uncertainty.
 * @param p measured p input, in the plain order
 * @return the result; the near_limit warning names the input
 * @throws StabilityException if the C library rejects the call, or no output is available
 */
fun amplificationUniformLoad(p: Measured): UncertainResult =
    J.amplificationUniformLoad(p.toJava())

/**
 * Calculate amplification point load with uncertainty.
 * @param p measured p input, in the plain order
 * @return the result; the near_limit warning names the input
 * @throws StabilityException if the C library rejects the call, or no output is available
 */
fun amplificationPointLoad(p: Measured): UncertainResult =
    J.amplificationPointLoad(p.toJava())

/**
 * Calculate amplification end moments with uncertainty.
 * @param p measured p input, in the plain order
 * @param beta measured beta input, in the plain order
 * @return the result; the near_limit warning names the input
 * @throws StabilityException if the C library rejects the call, or no output is available
 */
fun amplificationEndMoments(p: Measured, beta: Measured): UncertainResult =
    J.amplificationEndMoments(p.toJava(), beta.toJava())

/**
 * Calculate stepped column factor with uncertainty.
 * @param e measured e input, in the plain order
 * @param i1 measured i1 input, in the plain order
 * @param l1 measured l1 input, in the plain order
 * @param n1 measured n1 input, in the plain order
 * @param i2 measured i2 input, in the plain order
 * @param l2 measured l2 input, in the plain order
 * @param n2 measured n2 input, in the plain order
 * @return the result; the near_limit warning names the input
 * @throws StabilityException if the C library rejects the call, or no output is available
 */
fun steppedColumnFactor(e: Measured, i1: Measured, l1: Measured, n1: Measured, i2: Measured, l2: Measured, n2: Measured): UncertainResult =
    J.steppedColumnFactor(e.toJava(), i1.toJava(), l1.toJava(), n1.toJava(), i2.toJava(), l2.toJava(), n2.toJava())

/**
 * Calculate euler load foundation with uncertainty.
 * @param e measured e input, in the plain order
 * @param i measured i input, in the plain order
 * @param l measured l input, in the plain order
 * @param kF measured kF input, in the plain order
 * @return the results, one per output; the near_limit warning names the input
 * @throws StabilityException if the C library rejects the call, or no output is available
 */
fun eulerLoadFoundation(e: Measured, i: Measured, l: Measured, kF: Measured): Array<UncertainResult> =
    J.eulerLoadFoundation(e.toJava(), i.toJava(), l.toJava(), kF.toJava())

/**
 * Calculate secant max stress unequal with uncertainty.
 * @param sigma measured sigma input, in the plain order
 * @param e measured e input, in the plain order
 * @param slenderness measured slenderness input, in the plain order
 * @param eccA measured eccA input, in the plain order
 * @param eccB measured eccB input, in the plain order
 * @return the result; the near_limit warning names the input
 * @throws StabilityException if the C library rejects the call, or no output is available
 */
fun secantMaxStressUnequal(sigma: Measured, e: Measured, slenderness: Measured, eccA: Measured, eccB: Measured): UncertainResult =
    J.secantMaxStressUnequal(sigma.toJava(), e.toJava(), slenderness.toJava(), eccA.toJava(), eccB.toJava())

/**
 * Calculate secant yield stress unequal with uncertainty.
 * @param yieldStress measured yieldStress input, in the plain order
 * @param e measured e input, in the plain order
 * @param slenderness measured slenderness input, in the plain order
 * @param eccA measured eccA input, in the plain order
 * @param eccB measured eccB input, in the plain order
 * @return the result; the near_limit warning names the input
 * @throws StabilityException if the C library rejects the call, or no output is available
 */
fun secantYieldStressUnequal(yieldStress: Measured, e: Measured, slenderness: Measured, eccA: Measured, eccB: Measured): UncertainResult =
    J.secantYieldStressUnequal(yieldStress.toJava(), e.toJava(), slenderness.toJava(), eccA.toJava(), eccB.toJava())

/**
 * Calculate g for k braced with uncertainty.
 * @param k measured k input, in the plain order
 * @param gb measured gb input, in the plain order
 * @return the result; the near_limit warning names the input
 * @throws StabilityException if the C library rejects the call, or no output is available
 */
fun gForKBraced(k: Measured, gb: Measured): UncertainResult =
    J.gForKBraced(k.toJava(), gb.toJava())

/**
 * Calculate g for k sway with uncertainty.
 * @param k measured k input, in the plain order
 * @param gb measured gb input, in the plain order
 * @return the result; the near_limit warning names the input
 * @throws StabilityException if the C library rejects the call, or no output is available
 */
fun gForKSway(k: Measured, gb: Measured): UncertainResult =
    J.gForKSway(k.toJava(), gb.toJava())

/**
 * Calculate stability functions with uncertainty.
 * @param p measured p input, in the plain order
 * @return the results, one per output; the near_limit warning names the input
 * @throws StabilityException if the C library rejects the call, or no output is available
 */
fun stabilityFunctions(p: Measured): Array<UncertainResult> =
    J.stabilityFunctions(p.toJava())

/**
 * Calculate amplification fixed uniform end with uncertainty.
 * @param p measured p input, in the plain order
 * @return the result; the near_limit warning names the input
 * @throws StabilityException if the C library rejects the call, or no output is available
 */
fun amplificationFixedUniformEnd(p: Measured): UncertainResult =
    J.amplificationFixedUniformEnd(p.toJava())

/**
 * Calculate amplification fixed uniform mid with uncertainty.
 * @param p measured p input, in the plain order
 * @return the result; the near_limit warning names the input
 * @throws StabilityException if the C library rejects the call, or no output is available
 */
fun amplificationFixedUniformMid(p: Measured): UncertainResult =
    J.amplificationFixedUniformMid(p.toJava())

/**
 * Calculate amplification fixed point load with uncertainty.
 * @param p measured p input, in the plain order
 * @return the result; the near_limit warning names the input
 * @throws StabilityException if the C library rejects the call, or no output is available
 */
fun amplificationFixedPointLoad(p: Measured): UncertainResult =
    J.amplificationFixedPointLoad(p.toJava())

/**
 * Calculate deflection amplification uniform load with uncertainty.
 * @param p measured p input, in the plain order
 * @return the result; the near_limit warning names the input
 * @throws StabilityException if the C library rejects the call, or no output is available
 */
fun deflectionAmplificationUniformLoad(p: Measured): UncertainResult =
    J.deflectionAmplificationUniformLoad(p.toJava())

/**
 * Calculate deflection amplification point load with uncertainty.
 * @param p measured p input, in the plain order
 * @return the result; the near_limit warning names the input
 * @throws StabilityException if the C library rejects the call, or no output is available
 */
fun deflectionAmplificationPointLoad(p: Measured): UncertainResult =
    J.deflectionAmplificationPointLoad(p.toJava())

/**
 * Calculate deflection amplification fixed uniform load with uncertainty.
 * @param p measured p input, in the plain order
 * @return the result; the near_limit warning names the input
 * @throws StabilityException if the C library rejects the call, or no output is available
 */
fun deflectionAmplificationFixedUniformLoad(p: Measured): UncertainResult =
    J.deflectionAmplificationFixedUniformLoad(p.toJava())

/**
 * Calculate deflection amplification fixed point load with uncertainty.
 * @param p measured p input, in the plain order
 * @return the result; the near_limit warning names the input
 * @throws StabilityException if the C library rejects the call, or no output is available
 */
fun deflectionAmplificationFixedPointLoad(p: Measured): UncertainResult =
    J.deflectionAmplificationFixedPointLoad(p.toJava())

/**
 * Calculate tangent modulus with uncertainty.
 * @param e measured e input, in the plain order
 * @param sigma02 measured sigma02 input, in the plain order
 * @param n measured n input, in the plain order
 * @param sigma measured sigma input, in the plain order
 * @return the result; the near_limit warning names the input
 * @throws StabilityException if the C library rejects the call, or no output is available
 */
fun tangentModulus(e: Measured, sigma02: Measured, n: Measured, sigma: Measured): UncertainResult =
    J.tangentModulus(e.toJava(), sigma02.toJava(), n.toJava(), sigma.toJava())

/**
 * Calculate tangent modulus stress with uncertainty.
 * @param e measured e input, in the plain order
 * @param sigma02 measured sigma02 input, in the plain order
 * @param n measured n input, in the plain order
 * @param slenderness measured slenderness input, in the plain order
 * @return the result; the near_limit warning names the input
 * @throws StabilityException if the C library rejects the call, or no output is available
 */
fun tangentModulusStress(e: Measured, sigma02: Measured, n: Measured, slenderness: Measured): UncertainResult =
    J.tangentModulusStress(e.toJava(), sigma02.toJava(), n.toJava(), slenderness.toJava())

/**
 * Calculate ltb moment monosymmetric with uncertainty.
 * @param e measured e input, in the plain order
 * @param g measured g input, in the plain order
 * @param iy measured iy input, in the plain order
 * @param j measured j input, in the plain order
 * @param cw measured cw input, in the plain order
 * @param betaX measured betaX input, in the plain order
 * @param l measured l input, in the plain order
 * @return the result; the near_limit warning names the input
 * @throws StabilityException if the C library rejects the call, or no output is available
 */
fun ltbMomentMonosymmetric(e: Measured, g: Measured, iy: Measured, j: Measured, cw: Measured, betaX: Measured, l: Measured): UncertainResult =
    J.ltbMomentMonosymmetric(e.toJava(), g.toJava(), iy.toJava(), j.toJava(), cw.toJava(), betaX.toJava(), l.toJava())

/**
 * Calculate plate k compression clamped with uncertainty.
 * @param alpha measured alpha input, in the plain order
 * @return the results, one per output; the near_limit warning names the input
 * @throws StabilityException if the C library rejects the call, or no output is available
 */
fun plateKCompressionClamped(alpha: Measured): Array<UncertainResult> =
    J.plateKCompressionClamped(alpha.toJava())

/**
 * Calculate plate k compression free edge with uncertainty.
 * @param alpha measured alpha input, in the plain order
 * @param nu measured nu input, in the plain order
 * @return the result; the near_limit warning names the input
 * @throws StabilityException if the C library rejects the call, or no output is available
 */
fun plateKCompressionFreeEdge(alpha: Measured, nu: Measured): UncertainResult =
    J.plateKCompressionFreeEdge(alpha.toJava(), nu.toJava())

/**
 * Decode a C status into a category.
 * @param code C status
 * @return the category
 */
fun errorKind(code: Int): com.ricemath.stability.StabilityException.Kind =
    J.errorKind(code)

/**
 * Read the C name for a status category.
 * @param code C status
 * @return the category name
 */
fun errorKindName(code: Int): String =
    J.errorKindName(code)

/**
 * Read the native library version.
 * @return the version string
 */
fun version(): String =
    J.version()
