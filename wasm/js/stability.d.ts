// Declarations of stability.js; number forms are generated.
import type { NumberForms } from './number-forms.js';
export type { Ratio, RatioInput } from './number-forms.js';

/** Status codes: the kinds of the C library and the status of a wrong call. */
export const STATUS: Readonly<{
  OK: 0;
  INVALID_INPUT: 1;
  NOT_FINITE: 2;
  NOT_CONVERGED: 3;
  BAD_CALL: 100;
}>;

/** Detail of a failed call. */
export interface ErrorDetail {
  readonly set?: number;
  readonly expected?: number;
  readonly found?: number;
  readonly index?: number;
  readonly expectedValue?: number;
  readonly foundValue?: number;
}

/** An error of a call: a core error or a wrong call. */
export class StabilityError extends Error {
  constructor(status: number, code: string, detail: ErrorDetail & { input: string; reason: string });
  /** The status of the call: a C code, or 100. */
  status: number;
  /** The name of the status kind, for example `invalid_input` or `bad_call`. */
  code: string;
  /** The name of the input in error, or an empty string. */
  input: string;
  reason: string;
  detail: Readonly<ErrorDetail>;
}

/** A result of two numbers, frozen. */
export type Pair = readonly [number, number];

/** An input with a standard deviation; inputs are treated as independent. */
export interface Measured {
  readonly value: number;
  readonly stdDev: number;
}

/** A near-limit warning: the nominal input is valid, but its two-standard-deviation interval leaves its range. */
export interface UncertainWarning {
  readonly type: 'near_limit';
  readonly input: string;
}

/** An output that lost its uncertainty at a jump across a formula seam. */
export interface UnavailableOutput {
  readonly output: number;
  readonly reason: string;
}

/** The nominal value, the standard deviation and the gradient (one entry per input, in argument order). */
export interface UncertainOutput {
  readonly value: number;
  readonly stdDev: number;
  readonly gradient: readonly number[];
}

/** The result of a call with a measured input. */
export interface Uncertain extends UncertainOutput {
  readonly warnings: readonly UncertainWarning[];
  readonly unavailable: readonly UnavailableOutput[];
}

/** The result of a two-output function: `null` for an output that is not available. */
export type UncertainPair = readonly [UncertainOutput | null, UncertainOutput | null] & {
  readonly warnings: readonly UncertainWarning[];
  readonly unavailable: readonly UnavailableOutput[];
};

/** The members of a precision object, one per function of the module. */
export interface Functions extends NumberForms {
  eulerLoad(e: number, i: number, l_eff: number): number;
  eulerLoad(e: number | Measured, i: number | Measured, l_eff: number | Measured): Uncertain;
  steppedColumnFactor(e: number, i1: number, l1: number, n1: number, i2: number, l2: number, n2: number): number;
  steppedColumnFactor(e: number | Measured, i1: number | Measured, l1: number | Measured, n1: number | Measured, i2: number | Measured, l2: number | Measured, n2: number | Measured): Uncertain;
  eulerLoadFoundation(e: number, i: number, l: number, k_f: number): Pair;
  eulerLoadFoundation(e: number | Measured, i: number | Measured, l: number | Measured, k_f: number | Measured): UncertainPair;
  eulerStress(e: number, slenderness: number): number;
  eulerStress(e: number | Measured, slenderness: number | Measured): Uncertain;
  eulerSlenderness(e: number, stress: number): number;
  eulerSlenderness(e: number | Measured, stress: number | Measured): Uncertain;
  secantMaxStress(sigma: number, e: number, slenderness: number, ecc: number): number;
  secantMaxStress(sigma: number | Measured, e: number | Measured, slenderness: number | Measured, ecc: number | Measured): Uncertain;
  secantYieldStress(yield_stress: number, e: number, slenderness: number, ecc: number): number;
  secantYieldStress(yield_stress: number | Measured, e: number | Measured, slenderness: number | Measured, ecc: number | Measured): Uncertain;
  secantMaxStressUnequal(sigma: number, e: number, slenderness: number, ecc_a: number, ecc_b: number): number;
  secantMaxStressUnequal(sigma: number | Measured, e: number | Measured, slenderness: number | Measured, ecc_a: number | Measured, ecc_b: number | Measured): Uncertain;
  secantYieldStressUnequal(yield_stress: number, e: number, slenderness: number, ecc_a: number, ecc_b: number): number;
  secantYieldStressUnequal(yield_stress: number | Measured, e: number | Measured, slenderness: number | Measured, ecc_a: number | Measured, ecc_b: number | Measured): Uncertain;
  kBraced(ga: number, gb: number): number;
  kBraced(ga: number | Measured, gb: number | Measured): Uncertain;
  kSway(ga: number, gb: number): number;
  kSway(ga: number | Measured, gb: number | Measured): Uncertain;
  gForKBraced(k: number, gb: number): number;
  gForKBraced(k: number | Measured, gb: number | Measured): Uncertain;
  gForKSway(k: number, gb: number): number;
  gForKSway(k: number | Measured, gb: number | Measured): Uncertain;
  stabilityFunctions(p: number): Pair;
  stabilityFunctions(p: number | Measured): UncertainPair;
  amplificationUniformLoad(p: number): number;
  amplificationUniformLoad(p: number | Measured): Uncertain;
  amplificationPointLoad(p: number): number;
  amplificationPointLoad(p: number | Measured): Uncertain;
  amplificationEndMoments(p: number, beta: number): number;
  amplificationEndMoments(p: number | Measured, beta: number | Measured): Uncertain;
  amplificationFixedUniformEnd(p: number): number;
  amplificationFixedUniformEnd(p: number | Measured): Uncertain;
  amplificationFixedUniformMid(p: number): number;
  amplificationFixedUniformMid(p: number | Measured): Uncertain;
  amplificationFixedPointLoad(p: number): number;
  amplificationFixedPointLoad(p: number | Measured): Uncertain;
  deflectionAmplificationUniformLoad(p: number): number;
  deflectionAmplificationUniformLoad(p: number | Measured): Uncertain;
  deflectionAmplificationPointLoad(p: number): number;
  deflectionAmplificationPointLoad(p: number | Measured): Uncertain;
  deflectionAmplificationFixedUniformLoad(p: number): number;
  deflectionAmplificationFixedUniformLoad(p: number | Measured): Uncertain;
  deflectionAmplificationFixedPointLoad(p: number): number;
  deflectionAmplificationFixedPointLoad(p: number | Measured): Uncertain;
  johnsonTransition(yield_stress: number, e: number): number;
  johnsonTransition(yield_stress: number | Measured, e: number | Measured): Uncertain;
  johnsonStress(yield_stress: number, e: number, slenderness: number): number;
  johnsonStress(yield_stress: number | Measured, e: number | Measured, slenderness: number | Measured): Uncertain;
  rankineStress(yield_stress: number, e: number, slenderness: number): number;
  rankineStress(yield_stress: number | Measured, e: number | Measured, slenderness: number | Measured): Uncertain;
  tangentModulus(e: number, sigma_02: number, n: number, sigma: number): number;
  tangentModulus(e: number | Measured, sigma_02: number | Measured, n: number | Measured, sigma: number | Measured): Uncertain;
  tangentModulusStress(e: number, sigma_02: number, n: number, slenderness: number): number;
  tangentModulusStress(e: number | Measured, sigma_02: number | Measured, n: number | Measured, slenderness: number | Measured): Uncertain;
  ltbMoment(e: number, g: number, iy: number, j: number, cw: number, l: number, k: number, kw: number): number;
  ltbMoment(e: number | Measured, g: number | Measured, iy: number | Measured, j: number | Measured, cw: number | Measured, l: number | Measured, k: number | Measured, kw: number | Measured): Uncertain;
  ltbLength(e: number, g: number, iy: number, j: number, cw: number, m: number): number;
  ltbLength(e: number | Measured, g: number | Measured, iy: number | Measured, j: number | Measured, cw: number | Measured, m: number | Measured): Uncertain;
  ltbMomentMonosymmetric(e: number, g: number, iy: number, j: number, cw: number, beta_x: number, l: number): number;
  ltbMomentMonosymmetric(e: number | Measured, g: number | Measured, iy: number | Measured, j: number | Measured, cw: number | Measured, beta_x: number | Measured, l: number | Measured): Uncertain;
  plateKCompression(alpha: number): Pair;
  plateKCompression(alpha: number | Measured): UncertainPair;
  plateKBiaxial(alpha: number, phi: number): Pair;
  plateKBiaxial(alpha: number | Measured, phi: number | Measured): UncertainPair;
  plateCriticalStress(k: number, e: number, nu: number, t: number, b: number): number;
  plateCriticalStress(k: number | Measured, e: number | Measured, nu: number | Measured, t: number | Measured, b: number | Measured): Uncertain;
  plateKCompressionClamped(alpha: number): Pair;
  plateKCompressionClamped(alpha: number | Measured): UncertainPair;
  plateKCompressionFreeEdge(alpha: number, nu: number): number;
  plateKCompressionFreeEdge(alpha: number | Measured, nu: number | Measured): Uncertain;
  torsionalLoad(e: number, g: number, j: number, cw: number, l_z: number, r0: number): number;
  torsionalLoad(e: number | Measured, g: number | Measured, j: number | Measured, cw: number | Measured, l_z: number | Measured, r0: number | Measured): Uncertain;
  flexuralTorsionalSymmetric(py: number, pz: number, h: number): number;
  flexuralTorsionalSymmetric(py: number | Measured, pz: number | Measured, h: number | Measured): Uncertain;
  flexuralTorsionalLoad(px: number, py: number, pz: number, x0: number, y0: number, r0: number): number;
  flexuralTorsionalLoad(px: number | Measured, py: number | Measured, pz: number | Measured, x0: number | Measured, y0: number | Measured, r0: number | Measured): Uncertain;
}

/** A precision object: `call` by function name, and the members of `Functions`. */
export interface Precision extends Functions {
  /** Call a function by its name in the module; status 100 for an unknown name. */
  call(name: string, args: readonly number[]): number | Pair;
  call(name: string, args: readonly (number | Measured)[]): number | Pair | Uncertain | UncertainPair;
}

/** The loaded module. */
export interface Stability {
  readonly version: string;
  readonly exports: WebAssembly.Exports;
  readonly functionNames: readonly string[];
  /** Calls in f64. */
  readonly f64: Precision;
  /** Calls with the arguments rounded to f32. */
  readonly f32: Precision;
}

/**
 * Compile and start the module; it has no import. With no argument, load the file stability.wasm
 * packaged next to stability.js (Node: read from disk; browser: fetch).
 */
export function load(source?: ArrayBuffer | ArrayBufferView | WebAssembly.Module): Promise<Stability>;
