// JavaScript wrapper of the ricemath-stability WebAssembly module (see docs/wasm.md).
// It computes nothing: every number comes from the module. `load()` with no argument reads
// the packaged file stability.wasm next to this file (Node: node:fs/promises, browser: fetch).

import { installNumberForms } from './number-forms-runtime.js';

/**
 * Status codes: the kinds of the C library and the status of a wrong call.
 * A core error has the status `kind + 256 * (k + 1)`; compare `status & 255` with these.
 */
export const STATUS = Object.freeze({
  OK: 0,
  INVALID_INPUT: 1,
  NOT_FINITE: 2,
  NOT_CONVERGED: 3,
  BAD_CALL: 100,
});

/** An error of a call: a core error or a wrong call. */
export class StabilityError extends Error {
  /**
   * @param {number} status Status of the call.
   * @param {string} code Name of the status kind.
   * @param {{input: string, reason: string, set?: number, expected?: number, found?: number,
   *   index?: number, expectedValue?: number, foundValue?: number}} detail Detail of the call.
   */
  constructor(status, code, detail) {
    super(detail.reason === '' ? code : `${code}: ${detail.reason}`);
    this.name = 'StabilityError';
    /** @type {number} */
    this.status = status;
    /** @type {string} */
    this.code = code;
    /** @type {string} The name of the input in error, or an empty string. */
    this.input = detail.input;
    /** @type {string} */
    this.reason = detail.reason;
    /** @type {{set: number | undefined, expected: number | undefined, found: number | undefined,
     *   index: number | undefined, expectedValue: number | undefined, foundValue: number | undefined}} */
    this.detail = Object.freeze({
      set: detail.set,
      expected: detail.expected,
      found: detail.found,
      index: detail.index,
      expectedValue: detail.expectedValue,
      foundValue: detail.foundValue,
    });
  }
}

/**
 * The members of a precision object: member, function name of the module, argument names.
 * A name ending in `*` gives a pair of two numbers; the other functions give one number.
 * @type {ReadonlyArray<readonly [string, string, string]>}
 */
const MEMBERS = [
  ['eulerLoad', 'euler_load', 'e i l_eff'],
  ['steppedColumnFactor', 'stepped_column_factor', 'e i1 l1 n1 i2 l2 n2'],
  ['eulerLoadFoundation', 'euler_load_foundation*', 'e i l k_f'],
  ['eulerStress', 'euler_stress', 'e slenderness'],
  ['eulerSlenderness', 'euler_slenderness', 'e stress'],
  ['secantMaxStress', 'secant_max_stress', 'sigma e slenderness ecc'],
  ['secantYieldStress', 'secant_yield_stress', 'yield_stress e slenderness ecc'],
  ['secantMaxStressUnequal', 'secant_max_stress_unequal', 'sigma e slenderness ecc_a ecc_b'],
  ['secantYieldStressUnequal', 'secant_yield_stress_unequal', 'yield_stress e slenderness ecc_a ecc_b'],
  ['kBraced', 'k_braced', 'ga gb'],
  ['kSway', 'k_sway', 'ga gb'],
  ['gForKBraced', 'g_for_k_braced', 'k gb'],
  ['gForKSway', 'g_for_k_sway', 'k gb'],
  ['stabilityFunctions', 'stability_functions*', 'p'],
  ['amplificationUniformLoad', 'amplification_uniform_load', 'p'],
  ['amplificationPointLoad', 'amplification_point_load', 'p'],
  ['amplificationEndMoments', 'amplification_end_moments', 'p beta'],
  ['amplificationFixedUniformEnd', 'amplification_fixed_uniform_end', 'p'],
  ['amplificationFixedUniformMid', 'amplification_fixed_uniform_mid', 'p'],
  ['amplificationFixedPointLoad', 'amplification_fixed_point_load', 'p'],
  ['deflectionAmplificationUniformLoad', 'deflection_amplification_uniform_load', 'p'],
  ['deflectionAmplificationPointLoad', 'deflection_amplification_point_load', 'p'],
  ['deflectionAmplificationFixedUniformLoad', 'deflection_amplification_fixed_uniform_load', 'p'],
  ['deflectionAmplificationFixedPointLoad', 'deflection_amplification_fixed_point_load', 'p'],
  ['johnsonTransition', 'johnson_transition', 'yield_stress e'],
  ['johnsonStress', 'johnson_stress', 'yield_stress e slenderness'],
  ['rankineStress', 'rankine_stress', 'yield_stress e slenderness'],
  ['tangentModulus', 'tangent_modulus', 'e sigma_02 n sigma'],
  ['tangentModulusStress', 'tangent_modulus_stress', 'e sigma_02 n slenderness'],
  ['ltbMoment', 'ltb_moment', 'e g iy j cw l k kw'],
  ['ltbLength', 'ltb_length', 'e g iy j cw m'],
  ['ltbMomentMonosymmetric', 'ltb_moment_monosymmetric', 'e g iy j cw beta_x l'],
  ['plateKCompression', 'plate_k_compression*', 'alpha'],
  ['plateKBiaxial', 'plate_k_biaxial*', 'alpha phi'],
  ['plateCriticalStress', 'plate_critical_stress', 'k e nu t b'],
  ['plateKCompressionClamped', 'plate_k_compression_clamped*', 'alpha'],
  ['plateKCompressionFreeEdge', 'plate_k_compression_free_edge', 'alpha nu'],
  ['torsionalLoad', 'torsional_load', 'e g j cw l_z r0'],
  ['flexuralTorsionalSymmetric', 'flexural_torsional_symmetric', 'py pz h'],
  ['flexuralTorsionalLoad', 'flexural_torsional_load', 'px py pz x0 y0 r0'],
];

/** Reason of an output that lost its uncertainty at a jump. */
const LOST_REASON = 'jump across a formula seam within two standard deviations';

/**
 * @param {any} r An object argument.
 * @returns {boolean} True for a RiceMath Uncertain object (it carries correlations).
 */
function isUncertainObject(r) {
  return r.constructor?.name === 'Uncertain' || 'correlation' in r || 'covariance' in r;
}

/**
 * @param {DataView} view
 * @param {number} address
 * @param {number} max
 * @returns {string} The zero-ended UTF-8 text at `address`.
 */
function readText(view, address, max) {
  const bytes = new Uint8Array(view.buffer, view.byteOffset + address, max);
  const end = bytes.indexOf(0);
  return new TextDecoder().decode(bytes.subarray(0, end < 0 ? max : end));
}

/**
 * @param {WebAssembly.Instance} instance
 * @param {string} exportName Name of the call export.
 * @param {readonly string[]} names Function names of the module.
 * @param {number} bad Status of a wrong call.
 * @returns {{call: (name: string, args: readonly unknown[]) => unknown} & Record<string, any>}
 */
function precision(instance, exportName, names, bad) {
  /** @type {any} */
  const x = instance.exports;
  const memory = /** @type {WebAssembly.Memory} */ (x.memory);
  const view = () => new DataView(memory.buffer);
  const text = (/** @type {number} */ address, /** @type {number} */ max) =>
    readText(view(), address, max);
  const fail = (/** @type {number} */ status) => {
    const d = view();
    const e = x.rm_stability_wasm_error_ptr();
    const kind = status === bad ? bad : status & 255;
    const code = text(x.rm_stability_wasm_status_name(kind), 64);
    return new StabilityError(status, code, {
      input: text(e + 48, 32),
      reason: text(e + 80, 128),
      set: d.getUint32(e + 4, true),
      expected: Number(d.getBigUint64(e + 8, true)),
      found: Number(d.getBigUint64(e + 16, true)),
      index: Number(d.getBigUint64(e + 24, true)),
      expectedValue: d.getFloat64(e + 32, true),
      foundValue: d.getFloat64(e + 40, true),
    });
  };
  /** @type {Record<string, boolean>} */
  const pairs = {};
  /** @type {Record<string, number>} */
  const numbers = {};
  names.forEach((n, i) => {
    numbers[n] = i;
  });
  for (const [, full] of MEMBERS) {
    pairs[full.replace('*', '')] = full.endsWith('*');
  }
  const run = (/** @type {number} */ number, /** @type {readonly number[]} */ args, call = exportName) => {
    const address = x.rm_stability_wasm_args(args.length);
    if (address === 0 && args.length > 0) {
      throw new StabilityError(bad, 'bad_call', { input: '', reason: 'too many values' });
    }
    new Float64Array(memory.buffer, address, args.length).set(args);
    return x[call](number);
  };
  /** @type {Record<string, string[]>} */
  const inputs = {};
  for (const [, full, argNames] of MEMBERS) {
    inputs[full.replace('*', '')] = argNames.split(' ');
  }
  /**
   * The uncertain call: values then deviations (inputs independent), one exported propagate call.
   * @param {string} name
   * @param {readonly unknown[]} args
   */
  const propagate = (name, args) => {
    if (exportName !== 'rm_stability_wasm_call') {
      throw new StabilityError(bad, 'bad_call', { input: '', reason: 'uncertain calls need the f64 object' });
    }
    const names = inputs[name];
    /** @type {number[]} */
    const values = [];
    /** @type {number[]} */
    const devs = [];
    args.forEach((a, k) => {
      if (typeof a === 'number') {
        values.push(a);
        devs.push(0);
        return;
      }
      const input = names[k] ?? '';
      /** @type {any} */
      const r = a;
      if (r !== null && typeof r === 'object' && isUncertainObject(r)) {
        throw new StabilityError(bad, 'bad_call', {
          input,
          reason: 'a RiceMath Uncertain object is not accepted: conversion would lose correlations; pass { value, stdDev } records',
        });
      }
      if (r === null || typeof r !== 'object' || typeof r.value !== 'number' || typeof r.stdDev !== 'number') {
        throw new StabilityError(bad, 'bad_call', {
          input,
          reason: 'an argument is a number or a { value, stdDev } record of numbers',
        });
      }
      values.push(r.value);
      devs.push(r.stdDev);
    });
    const status = run(numbers[name], [...values, ...devs], 'rm_stability_wasm_propagate');
    if (status !== 0) {
      const e = fail(status);
      const at = status >> 8;
      if (e.input === '' && status !== bad && at > 0 && at <= names.length) {
        e.input = names[at - 1];
      }
      throw e;
    }
    const n = names.length;
    const list = Array.from(new Float64Array(memory.buffer, x.rm_stability_wasm_result_ptr(), x.rm_stability_wasm_result_len()));
    const outputs = [];
    /** @type {{ type: string, input: string }[]} */
    const warnings = [];
    const unavailable = [];
    for (let j = 0; j * (n + 3) < list.length; j++) {
      const row = list.slice(j * (n + 3), (j + 1) * (n + 3));
      const note = row[2];
      if ((note & 255) === 2) {
        unavailable.push({ output: j, reason: LOST_REASON });
        outputs.push(null);
        continue;
      }
      if ((note & 255) === 1) {
        const w = Object.freeze({ type: 'near_limit', input: names[(note >> 8) - 1] ?? '' });
        if (!warnings.some((o) => o.input === w.input)) {
          warnings.push(w);
        }
      }
      outputs.push(Object.freeze({ value: row[0], stdDev: row[1], gradient: Object.freeze(row.slice(3)) }));
    }
    for (const w of warnings) {
      console.warn(`near_limit: ${w.input} is within two standard deviations of its range limit`);
    }
    const single = !pairs[name];
    const result = single ? { ...outputs[0] } : [...outputs];
    Object.defineProperty(result, 'warnings', { value: Object.freeze(warnings), enumerable: single });
    Object.defineProperty(result, 'unavailable', { value: Object.freeze(unavailable), enumerable: single });
    return Object.freeze(result);
  };
  const out = {
    /**
     * @param {string} name Function name of the module.
     * @param {readonly unknown[]} args Numbers; after a non-number is found, records are checked.
     */
    call(name, args) {
      if (!Object.hasOwn(numbers, name)) {
        throw new StabilityError(bad, 'bad_call', { input: '', reason: 'unknown function' });
      }
      if (!args.every((a) => typeof a === 'number')) {
        return propagate(name, args);
      }
      const status = run(numbers[name], /** @type {readonly number[]} */ (args));
      if (status !== 0) {
        throw fail(status);
      }
      const n = x.rm_stability_wasm_result_len();
      const values = Array.from(new Float64Array(memory.buffer, x.rm_stability_wasm_result_ptr(), n));
      return pairs[name] ? Object.freeze(values) : values[0];
    },
  };
  for (const [member, full, argNames] of MEMBERS) {
    const name = full.replace('*', '');
    const count = argNames.split(' ').length;
    Object.defineProperty(out, member, {
      enumerable: true,
      value: Object.defineProperty(
        (/** @type {number[]} */ ...args) => out.call(name, args),
        'length',
        { value: count },
      ),
    });
  }
  return out;
}

/** File name of the packaged module, next to this file. */
const WASM_FILE = 'stability.wasm';

/**
 * Read the packaged module: in Node with node:fs/promises, in a browser with fetch.
 * @returns {Promise<ArrayBuffer | ArrayBufferView>}
 */
async function packaged() {
  const url = new URL(WASM_FILE, import.meta.url);
  /** @type {any} */
  const g = globalThis;
  if (url.protocol === 'file:' && g.process?.versions?.node) {
    // Non-literal specifiers keep browser bundlers and the type check free of Node types.
    const fsName = 'node:fs/promises';
    const urlName = 'node:url';
    const fs = await import(fsName);
    const nodeUrl = await import(urlName);
    return fs.readFile(nodeUrl.fileURLToPath(url));
  }
  const response = await fetch(url);
  if (!response.ok) {
    throw new Error(`cannot fetch ${url.href}: ${response.status}`);
  }
  return response.arrayBuffer();
}

/**
 * Load the module.
 * @param {ArrayBuffer | ArrayBufferView | WebAssembly.Module} [source] The module or its bytes; with no
 *   argument, the file stability.wasm packaged next to this file.
 * @returns {Promise<{version: string, exports: WebAssembly.Exports, functionNames: readonly string[],
 *   f64: any, f32: any}>}
 */
export async function load(source) {
  const bytes = source === undefined ? await packaged() : source;
  const module =
    bytes instanceof WebAssembly.Module ? bytes : await WebAssembly.compile(/** @type {any} */ (bytes));
  const instance = await WebAssembly.instantiate(module, {});
  /** @type {any} */
  const x = instance.exports;
  const view = () => new DataView(x.memory.buffer);
  const count = x.rm_stability_wasm_function_count();
  const functionNames = Object.freeze(
    Array.from({ length: count }, (_, i) => readText(view(), x.rm_stability_wasm_function_name(i), 128)),
  );
  const version = readText(view(), x.rm_stability_wasm_version(), 64);
  const bad = STATUS.BAD_CALL;
  const f64 = precision(instance, 'rm_stability_wasm_call', functionNames, bad);
  const f32 = precision(instance, 'rm_stability_wasm_call_f32', functionNames, bad);
  installNumberForms(f64, f32, (input, reason) =>
    new StabilityError(bad, 'bad_call', { input, reason }));
  return { version, exports: instance.exports, functionNames, f64, f32 };
}
