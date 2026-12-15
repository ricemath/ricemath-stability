import { call, engine } from "./engine.ts";

/**
 * Euler critical load of an ideal elastic column.
 * @customfunction EULER_LOAD
 * @param e Modulus of elasticity, a stress, finite and positive.
 * @param i Second moment of area about the axis of bending, length to the fourth power, positive.
 * @param lEff Effective length K L, a length, positive.
 * @returns Critical force, a force.
 */
export function euler_load(e: number, i: number, lEff: number): number {
  return call(() => engine().f64.eulerLoad(e, i, lEff));
}

/**
 * Smallest positive load factor of a two-segment fixed-free elastic column.
 * @customfunction STEPPED_COLUMN_FACTOR
 * @param e Modulus of elasticity, a stress, positive.
 * @param i1 Second moment of area of segment 1 (fixed base), positive.
 * @param l1 Length of segment 1, positive.
 * @param n1 Reference compressive force in segment 1, positive.
 * @param i2 Second moment of area of segment 2 (free top), positive.
 * @param l2 Length of segment 2, positive.
 * @param n2 Reference compressive force in segment 2, positive.
 * @returns Load factor, dimensionless; it multiplies both reference forces.
 */
export function stepped_column_factor(
  e: number,
  i1: number,
  l1: number,
  n1: number,
  i2: number,
  l2: number,
  n2: number,
): number {
  return call(() => engine().f64.steppedColumnFactor(e, i1, l1, n1, i2, l2, n2));
}

/**
 * Critical load and half-wave number of a pinned column on a Winkler foundation.
 * @customfunction EULER_LOAD_FOUNDATION
 * @param e Modulus of elasticity, a stress, positive.
 * @param i Second moment of area, length to the fourth power, positive.
 * @param l Column length, positive.
 * @param kF Foundation force per length per deflection, zero or positive.
 * @returns One row with the fields P_cr (force) and m (number of half waves).
 */
export function euler_load_foundation(e: number, i: number, l: number, kF: number): number[][] {
  const [load, waves] = call(() => engine().f64.eulerLoadFoundation(e, i, l, kF));
  return [[load, waves]];
}

/**
 * Euler critical stress for the slenderness L_eff / r.
 * @customfunction EULER_STRESS
 * @param e Elastic modulus, a stress, finite and positive.
 * @param slenderness Slenderness L_eff / r, dimensionless, finite and positive.
 * @returns Critical stress, in the units of e.
 */
export function euler_stress(e: number, slenderness: number): number {
  return call(() => engine().f64.eulerStress(e, slenderness));
}

/** Slenderness at which the Euler stress equals the target stress.
 * @customfunction EULER_SLENDERNESS
 * @param e Elastic modulus, stress units, finite and positive.
 * @param stress Target stress, same units as e, finite and positive.
 * @returns Slenderness L_eff / r, dimensionless.
 */
export function euler_slenderness(e: number, stress: number): number {
  return call(() => engine().f64.eulerSlenderness(e, stress));
}
/** Largest compressive stress of an eccentrically loaded pinned column.
 * @customfunction SECANT_MAX_STRESS
 * @param sigma Average stress P / A, finite and nonnegative, below Euler stress.
 * @param e Elastic modulus, same stress units as sigma, finite and positive.
 * @param slenderness L_eff / r, dimensionless, finite and positive.
 * @param ecc Eccentricity ratio e_load c / r^2, dimensionless, finite and nonnegative.
 * @returns Maximum compressive stress, in the units of sigma.
 */
export function secant_max_stress(
  sigma: number,
  e: number,
  slenderness: number,
  ecc: number,
): number {
  return call(() => engine().f64.secantMaxStress(sigma, e, slenderness, ecc));
}
/** Average stress that first reaches the supplied yield stress.
 * @customfunction SECANT_YIELD_STRESS
 * @param yield_stress Yield stress, finite and positive.
 * @param e Elastic modulus, same stress units as yield_stress, finite and positive.
 * @param slenderness L_eff / r, dimensionless, finite and positive.
 * @param ecc Eccentricity ratio e_load c / r^2, dimensionless, finite and positive.
 * @returns Average stress, in the units of yield_stress.
 */
export function secant_yield_stress(
  yield_stress: number,
  e: number,
  slenderness: number,
  ecc: number,
): number {
  return call(() => engine().f64.secantYieldStress(yield_stress, e, slenderness, ecc));
}
/** Largest compressive stress with unequal signed end eccentricities.
 * @customfunction SECANT_MAX_STRESS_UNEQUAL
 * @param sigma Average stress P / A, finite and nonnegative, below Euler stress.
 * @param e Elastic modulus, same stress units as sigma, finite and positive.
 * @param slenderness L_eff / r, dimensionless, finite and positive.
 * @param ecc_a Signed end A eccentricity ratio e_a c / r^2, dimensionless, finite with |ecc_a| <= ecc_b.
 * @param ecc_b Signed end B eccentricity ratio e_b c / r^2, dimensionless, finite and nonnegative.
 * @returns Maximum compressive stress, in the units of sigma.
 */
export function secant_max_stress_unequal(
  sigma: number,
  e: number,
  slenderness: number,
  ecc_a: number,
  ecc_b: number,
): number {
  return call(() => engine().f64.secantMaxStressUnequal(sigma, e, slenderness, ecc_a, ecc_b));
}
/** Average stress at first yield with unequal signed end eccentricities.
 * @customfunction SECANT_YIELD_STRESS_UNEQUAL
 * @param yield_stress Yield stress, finite and positive.
 * @param e Elastic modulus, same stress units as yield_stress, finite and positive.
 * @param slenderness L_eff / r, dimensionless, finite and positive.
 * @param ecc_a Signed end A eccentricity ratio e_a c / r^2, dimensionless, finite with |ecc_a| <= ecc_b.
 * @param ecc_b Signed end B eccentricity ratio e_b c / r^2, dimensionless, finite and nonnegative.
 * @returns Average stress, in the units of yield_stress.
 */
export function secant_yield_stress_unequal(
  yield_stress: number,
  e: number,
  slenderness: number,
  ecc_a: number,
  ecc_b: number,
): number {
  return call(() =>
    engine().f64.secantYieldStressUnequal(yield_stress, e, slenderness, ecc_a, ecc_b),
  );
}
/** Effective length factor of a braced frame column.
 * @customfunction K_BRACED
 * @param ga End A column-to-beam sum(E I / L) ratio, dimensionless, finite and positive.
 * @param gb End B column-to-beam sum(E I / L) ratio, dimensionless, finite and positive.
 * @returns Effective length factor K in (1/2, 1), dimensionless.
 */
export function k_braced(ga: number, gb: number): number {
  return call(() => engine().f64.kBraced(ga, gb));
}
/** Effective length factor of a sway frame column.
 * @customfunction K_SWAY
 * @param ga End A column-to-beam sum(E I / L) ratio, dimensionless, finite and positive.
 * @param gb End B column-to-beam sum(E I / L) ratio, dimensionless, finite and positive.
 * @returns Effective length factor K greater than 1, dimensionless.
 */
export function k_sway(ga: number, gb: number): number {
  return call(() => engine().f64.kSway(ga, gb));
}
/** End restraint for a target braced effective length factor.
 * @customfunction G_FOR_K_BRACED
 * @param k Target effective length factor, dimensionless, finite in (1/2, 1), giving positive G.
 * @param gb Other end restraint ratio, dimensionless, finite and positive.
 * @returns End restraint G, dimensionless and positive.
 */
export function g_for_k_braced(k: number, gb: number): number {
  return call(() => engine().f64.gForKBraced(k, gb));
}
/** End restraint for a target sway effective length factor.
 * @customfunction G_FOR_K_SWAY
 * @param k Target effective length factor, dimensionless, finite above 1, giving positive G.
 * @param gb Other end restraint ratio, dimensionless, finite and positive.
 * @returns End restraint G, dimensionless and positive.
 */
export function g_for_k_sway(k: number, gb: number): number {
  return call(() => engine().f64.gForKSway(k, gb));
}
/** Stability coefficients of a compressed member.
 * @customfunction STABILITY_FUNCTIONS
 * @param p Load ratio P / P_e, dimensionless, finite in [0, 4).
 * @returns One row with dimensionless coefficients s and s*c, in that order.
 */
export function stability_functions(p: number): number[][] {
  const [s, sc] = call(() => engine().f64.stabilityFunctions(p));
  return [[s, sc]];
}
/** Moment amplification of a pinned member under uniform transverse load.
 * @customfunction AMPLIFICATION_UNIFORM_LOAD
 * @param p Load ratio P / P_e, dimensionless, finite in [0, 1).
 * @returns Moment amplification, dimensionless.
 */
export function amplification_uniform_load(p: number): number {
  return call(() => engine().f64.amplificationUniformLoad(p));
}
/** Moment amplification of a pinned member under a mid-span point load.
 * @customfunction AMPLIFICATION_POINT_LOAD
 * @param p Load ratio P / P_e, dimensionless, finite in [0, 1).
 * @returns Moment amplification, dimensionless.
 */
export function amplification_point_load(p: number): number {
  return call(() => engine().f64.amplificationPointLoad(p));
}
/** Moment amplification of a pinned member loaded by end moments.
 * @customfunction AMPLIFICATION_END_MOMENTS
 * @param p Load ratio P / P_e, dimensionless, finite in [0, 1).
 * @param beta End moment ratio M_A / M_B with larger absolute M_B, dimensionless, finite in [-1, 1].
 * @returns Moment amplification, dimensionless.
 */
export function amplification_end_moments(p: number, beta: number): number {
  return call(() => engine().f64.amplificationEndMoments(p, beta));
}
/** Fixed-end moment amplification under uniform transverse load.
 * @customfunction AMPLIFICATION_FIXED_UNIFORM_END
 * @param p Load ratio P / P_e using pinned Euler load, dimensionless, finite in [0, 4).
 * @returns End-moment amplification relative to q L^2 / 12, dimensionless.
 */
export function amplification_fixed_uniform_end(p: number): number {
  return call(() => engine().f64.amplificationFixedUniformEnd(p));
}
/** Fixed-end member mid-span moment amplification under uniform load.
 * @customfunction AMPLIFICATION_FIXED_UNIFORM_MID
 * @param p Load ratio P / P_e using pinned Euler load, dimensionless, finite in [0, 4).
 * @returns Mid-span moment amplification relative to q L^2 / 24, dimensionless.
 */
export function amplification_fixed_uniform_mid(p: number): number {
  return call(() => engine().f64.amplificationFixedUniformMid(p));
}
/** Fixed-end member moment amplification under a central point load.
 * @customfunction AMPLIFICATION_FIXED_POINT_LOAD
 * @param p Load ratio P / P_e using pinned Euler load, dimensionless, finite in [0, 4).
 * @returns End and mid-span moment amplification relative to F L / 8, dimensionless.
 */
export function amplification_fixed_point_load(p: number): number {
  return call(() => engine().f64.amplificationFixedPointLoad(p));
}
/** Pinned member mid-span deflection amplification under uniform load.
 * @customfunction DEFLECTION_AMPLIFICATION_UNIFORM_LOAD
 * @param p Load ratio P / P_e, dimensionless, finite in [0, 1).
 * @returns Deflection amplification relative to 5 q L^4 / (384 E I), dimensionless.
 */
export function deflection_amplification_uniform_load(p: number): number {
  return call(() => engine().f64.deflectionAmplificationUniformLoad(p));
}
/** Pinned member mid-span deflection amplification under a point load.
 * @customfunction DEFLECTION_AMPLIFICATION_POINT_LOAD
 * @param p Load ratio P / P_e, dimensionless, finite in [0, 1).
 * @returns Deflection amplification relative to Q L^3 / (48 E I), dimensionless.
 */
export function deflection_amplification_point_load(p: number): number {
  return call(() => engine().f64.deflectionAmplificationPointLoad(p));
}

/** Fixed-end member mid-span deflection amplification under uniform load.
 * @customfunction DEFLECTION_AMPLIFICATION_FIXED_UNIFORM_LOAD
 * @param p Load ratio P / P_e using pinned Euler load, dimensionless, finite in [0, 4).
 * @returns Deflection amplification relative to q L^4 / (384 E I), dimensionless.
 */
export function deflection_amplification_fixed_uniform_load(p: number): number {
  return call(() => engine().f64.deflectionAmplificationFixedUniformLoad(p));
}

/** Fixed-end member mid-span deflection amplification under point load.
 * @customfunction DEFLECTION_AMPLIFICATION_FIXED_POINT_LOAD
 * @param p Load ratio P / P_e using pinned Euler load, dimensionless, finite in [0, 4).
 * @returns Deflection amplification relative to Q L^3 / (192 E I), dimensionless.
 */
export function deflection_amplification_fixed_point_load(p: number): number {
  return call(() => engine().f64.deflectionAmplificationFixedPointLoad(p));
}

/** Slenderness where the Johnson parabola meets the Euler curve.
 * @customfunction JOHNSON_TRANSITION
 * @param yield_stress Yield stress, same stress units as e, finite and positive.
 * @param e Elastic modulus, stress units, finite and positive.
 * @returns Transition slenderness L_eff / r, dimensionless.
 */
export function johnson_transition(yield_stress: number, e: number): number {
  return call(() => engine().f64.johnsonTransition(yield_stress, e));
}

/** Johnson compressive stress with Euler continuation.
 * @customfunction JOHNSON_STRESS
 * @param yield_stress Yield stress, same stress units as e, finite and positive.
 * @param e Elastic modulus, stress units, finite and positive.
 * @param slenderness L_eff / r, dimensionless, finite and nonnegative.
 * @returns Compressive stress, in the units of e.
 */
export function johnson_stress(yield_stress: number, e: number, slenderness: number): number {
  return call(() => engine().f64.johnsonStress(yield_stress, e, slenderness));
}

/** Rankine-Gordon compressive stress.
 * @customfunction RANKINE_STRESS
 * @param yield_stress Yield stress, same stress units as e, finite and positive.
 * @param e Elastic modulus, stress units, finite and positive.
 * @param slenderness L_eff / r, dimensionless, finite and nonnegative.
 * @returns Compressive stress, in the units of e.
 */
export function rankine_stress(yield_stress: number, e: number, slenderness: number): number {
  return call(() => engine().f64.rankineStress(yield_stress, e, slenderness));
}

/** Tangent modulus of the supplied Ramberg-Osgood curve.
 * @customfunction TANGENT_MODULUS
 * @param e Elastic modulus, stress units, finite and positive.
 * @param sigma_02 Reference stress at 0.002 offset strain, same units as e, finite and positive.
 * @param n Ramberg-Osgood exponent, dimensionless, finite and greater than 1.
 * @param sigma Applied stress, same units as e, finite and nonnegative.
 * @returns Tangent modulus, in the units of e.
 */
export function tangent_modulus(e: number, sigma_02: number, n: number, sigma: number): number {
  return call(() => engine().f64.tangentModulus(e, sigma_02, n, sigma));
}

/** Tangent modulus buckling stress of a Ramberg-Osgood column.
 * @customfunction TANGENT_MODULUS_STRESS
 * @param e Elastic modulus, stress units, finite and positive.
 * @param sigma_02 Reference stress at 0.002 offset strain, same units as e, finite and positive.
 * @param n Ramberg-Osgood exponent, dimensionless, finite and greater than 1.
 * @param slenderness L_eff / r, dimensionless, finite and positive.
 * @returns Buckling stress, in the units of e.
 */
export function tangent_modulus_stress(
  e: number,
  sigma_02: number,
  n: number,
  slenderness: number,
): number {
  return call(() => engine().f64.tangentModulusStress(e, sigma_02, n, slenderness));
}

/** Elastic critical moment of a doubly symmetric beam under uniform moment.
 * @customfunction LTB_MOMENT
 * @param e Elastic modulus, stress units, finite and positive.
 * @param g Shear modulus, same stress units as e, finite and positive.
 * @param iy Lateral second moment of area, length^4, finite and positive.
 * @param j Torsion constant, length^4, finite and positive.
 * @param cw Warping constant, length^6, finite and nonnegative.
 * @param l Span between lateral supports, length units, finite and positive.
 * @param k Lateral bending effective length factor, dimensionless, finite and positive.
 * @param kw Warping effective length factor, dimensionless, finite and positive.
 * @returns Critical moment, force times length.
 */
export function ltb_moment(
  e: number,
  g: number,
  iy: number,
  j: number,
  cw: number,
  l: number,
  k: number,
  kw: number,
): number {
  return call(() => engine().f64.ltbMoment(e, g, iy, j, cw, l, k, kw));
}

/** Span giving the target uniform critical moment with k = kw = 1.
 * @customfunction LTB_LENGTH
 * @param e Elastic modulus, stress units, finite and positive.
 * @param g Shear modulus, same stress units as e, finite and positive.
 * @param iy Lateral second moment of area, length^4, finite and positive.
 * @param j Torsion constant, length^4, finite and positive.
 * @param cw Warping constant, length^6, finite and nonnegative.
 * @param m Target moment, force times length, finite and positive.
 * @returns Span, length units.
 */
export function ltb_length(
  e: number,
  g: number,
  iy: number,
  j: number,
  cw: number,
  m: number,
): number {
  return call(() => engine().f64.ltbLength(e, g, iy, j, cw, m));
}

/** Elastic critical moment of a monosymmetric beam under uniform moment.
 * @customfunction LTB_MOMENT_MONOSYMMETRIC
 * @param e Elastic modulus, stress units, finite and positive.
 * @param g Shear modulus, same stress units as e, finite and positive.
 * @param iy Lateral second moment of area, length^4, finite and positive.
 * @param j Torsion constant, length^4, finite and positive.
 * @param cw Warping constant, length^6, finite and nonnegative.
 * @param beta_x Signed monosymmetry parameter, length units, finite.
 * @param l Span between lateral supports, length units, finite and positive.
 * @returns Critical moment, force times length.
 */
export function ltb_moment_monosymmetric(
  e: number,
  g: number,
  iy: number,
  j: number,
  cw: number,
  beta_x: number,
  l: number,
): number {
  return call(() => engine().f64.ltbMomentMonosymmetric(e, g, iy, j, cw, beta_x, l));
}

/** Simply supported plate coefficient under longitudinal compression.
 * @customfunction PLATE_K_COMPRESSION
 * @param alpha Length-to-width ratio a / b, dimensionless, finite and positive.
 * @returns One row with k (dimensionless coefficient) and m (half-wave count), in that order.
 */
export function plate_k_compression(alpha: number): number[][] {
  const [k, m] = call(() => engine().f64.plateKCompression(alpha));
  return [[k, m]];
}

/** Simply supported plate coefficient under biaxial stress.
 * @customfunction PLATE_K_BIAXIAL
 * @param alpha Length-to-width ratio a / b, dimensionless, finite and positive.
 * @param phi Transverse-to-longitudinal stress ratio, dimensionless, finite and at most 2.
 * @returns One row with k (dimensionless coefficient) and m (half-wave count), in that order.
 */
export function plate_k_biaxial(alpha: number, phi: number): number[][] {
  const [k, m] = call(() => engine().f64.plateKBiaxial(alpha, phi));
  return [[k, m]];
}

/** Critical stress of a plate for a supplied buckling coefficient.
 * @customfunction PLATE_CRITICAL_STRESS
 * @param k Buckling coefficient, dimensionless, finite and positive.
 * @param e Elastic modulus, stress units, finite and positive.
 * @param nu Poisson ratio, dimensionless, finite in (-1, 1/2].
 * @param t Plate thickness, length units, finite and positive.
 * @param b Plate width, same length units as t, finite and positive.
 * @returns Critical stress, in the units of e.
 */
export function plate_critical_stress(
  k: number,
  e: number,
  nu: number,
  t: number,
  b: number,
): number {
  return call(() => engine().f64.plateCriticalStress(k, e, nu, t, b));
}

/** Plate coefficient with simply supported loaded and clamped unloaded edges.
 * @customfunction PLATE_K_COMPRESSION_CLAMPED
 * @param alpha Length-to-width ratio a / b, dimensionless, finite and positive.
 * @returns One row with k (dimensionless coefficient) and m (half-wave count), in that order.
 */
export function plate_k_compression_clamped(alpha: number): number[][] {
  const [k, m] = call(() => engine().f64.plateKCompressionClamped(alpha));
  return [[k, m]];
}

/** Outstand plate coefficient with one free unloaded edge.
 * @customfunction PLATE_K_COMPRESSION_FREE_EDGE
 * @param alpha Length-to-width ratio a / b, dimensionless, finite and positive.
 * @param nu Poisson ratio, dimensionless, finite in [0, 1/2]; lowest root must be supported.
 * @returns Buckling coefficient k, dimensionless.
 */
export function plate_k_compression_free_edge(alpha: number, nu: number): number {
  return call(() => engine().f64.plateKCompressionFreeEdge(alpha, nu));
}

/** Pure torsional buckling load.
 * @customfunction TORSIONAL_LOAD
 * @param e Elastic modulus, stress units, finite and positive.
 * @param g Shear modulus, same stress units as e, finite and positive.
 * @param j Torsion constant, length^4, finite and positive.
 * @param cw Warping constant, length^6, finite and nonnegative.
 * @param l_z Effective torsional length, length units, finite and positive.
 * @param r0 Polar radius about the shear centre, length units, finite and positive.
 * @returns Critical load, force units.
 */
export function torsional_load(
  e: number,
  g: number,
  j: number,
  cw: number,
  l_z: number,
  r0: number,
): number {
  return call(() => engine().f64.torsionalLoad(e, g, j, cw, l_z, r0));
}

/** Smaller coupled buckling load of a section with one symmetry axis.
 * @customfunction FLEXURAL_TORSIONAL_SYMMETRIC
 * @param py Euler flexural load, force units, finite and positive.
 * @param pz Pure torsional load, same force units as py, finite and positive.
 * @param h Coupling ratio 1 - y0^2 / r0^2, dimensionless, finite in (0, 1].
 * @returns Critical load, in the units of py.
 */
export function flexural_torsional_symmetric(py: number, pz: number, h: number): number {
  return call(() => engine().f64.flexuralTorsionalSymmetric(py, pz, h));
}

/** Smallest coupled buckling load of a section without symmetry.
 * @customfunction FLEXURAL_TORSIONAL_LOAD
 * @param px Principal-axis Euler load, force units, finite and positive.
 * @param py Other principal-axis Euler load, same force units as px, finite and positive.
 * @param pz Pure torsional load, same force units as px, finite and positive.
 * @param x0 Signed shear centre offset, length units, finite.
 * @param y0 Signed shear centre offset, same length units as x0, finite.
 * @param r0 Polar radius about shear centre, same length units, finite and positive with r0^2 > x0^2 + y0^2.
 * @returns Critical load, in the units of px.
 */
export function flexural_torsional_load(
  px: number,
  py: number,
  pz: number,
  x0: number,
  y0: number,
  r0: number,
): number {
  return call(() => engine().f64.flexuralTorsionalLoad(px, py, pz, x0, y0, r0));
}
