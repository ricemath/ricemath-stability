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
