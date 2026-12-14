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
