// Declarations of stability.js (written by hand).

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

/** The members of a precision object, one per function of the module. */
export interface Functions {
  eulerLoad(e: number, i: number, l_eff: number): number;
  steppedColumnFactor(e: number, i1: number, l1: number, n1: number, i2: number, l2: number, n2: number): number;
  eulerLoadFoundation(e: number, i: number, l: number, k_f: number): Pair;
  eulerStress(e: number, slenderness: number): number;
  eulerSlenderness(e: number, stress: number): number;
  secantMaxStress(sigma: number, e: number, slenderness: number, ecc: number): number;
  secantYieldStress(yield_stress: number, e: number, slenderness: number, ecc: number): number;
  secantMaxStressUnequal(sigma: number, e: number, slenderness: number, ecc_a: number, ecc_b: number): number;
  secantYieldStressUnequal(yield_stress: number, e: number, slenderness: number, ecc_a: number, ecc_b: number): number;
  kBraced(ga: number, gb: number): number;
  kSway(ga: number, gb: number): number;
  gForKBraced(k: number, gb: number): number;
  gForKSway(k: number, gb: number): number;
  stabilityFunctions(p: number): Pair;
  amplificationUniformLoad(p: number): number;
  amplificationPointLoad(p: number): number;
  amplificationEndMoments(p: number, beta: number): number;
  amplificationFixedUniformEnd(p: number): number;
  amplificationFixedUniformMid(p: number): number;
  amplificationFixedPointLoad(p: number): number;
  deflectionAmplificationUniformLoad(p: number): number;
  deflectionAmplificationPointLoad(p: number): number;
  deflectionAmplificationFixedUniformLoad(p: number): number;
  deflectionAmplificationFixedPointLoad(p: number): number;
  johnsonTransition(yield_stress: number, e: number): number;
  johnsonStress(yield_stress: number, e: number, slenderness: number): number;
  rankineStress(yield_stress: number, e: number, slenderness: number): number;
  tangentModulus(e: number, sigma_02: number, n: number, sigma: number): number;
  tangentModulusStress(e: number, sigma_02: number, n: number, slenderness: number): number;
  ltbMoment(e: number, g: number, iy: number, j: number, cw: number, l: number, k: number, kw: number): number;
  ltbLength(e: number, g: number, iy: number, j: number, cw: number, m: number): number;
  ltbMomentMonosymmetric(e: number, g: number, iy: number, j: number, cw: number, beta_x: number, l: number): number;
  plateKCompression(alpha: number): Pair;
  plateKBiaxial(alpha: number, phi: number): Pair;
  plateCriticalStress(k: number, e: number, nu: number, t: number, b: number): number;
  plateKCompressionClamped(alpha: number): Pair;
  plateKCompressionFreeEdge(alpha: number, nu: number): number;
  torsionalLoad(e: number, g: number, j: number, cw: number, l_z: number, r0: number): number;
  flexuralTorsionalSymmetric(py: number, pz: number, h: number): number;
  flexuralTorsionalLoad(px: number, py: number, pz: number, x0: number, y0: number, r0: number): number;
}

/** A precision object: `call` by function name, and the members of `Functions`. */
export interface Precision extends Functions {
  /** Call a function by its name in the module; status 100 for an unknown name. */
  call(name: string, args: readonly number[]): number | Pair;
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
