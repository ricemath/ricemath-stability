// Shared adapters for the registry-generated number forms.
import { NUMBER_FORMS } from './number-forms.js';

/**
 * @param {unknown} value
 * @param {string} input
 * @param {(input: string, reason: string) => Error} fail
 * @returns {number} A ratio rounded once, or an exactly representable integer.
 */
function rounded(value, input, fail) {
  const whole = typeof value === 'bigint';
  const r = /** @type {{num?: unknown, den?: unknown} | null} */ (value);
  const num = whole ? value : r?.num;
  const den = whole ? 1n : r?.den;
  if (typeof num !== 'bigint' || typeof den !== 'bigint') {
    throw fail(input, 'expected a bigint or a { num, den } record of bigints');
  }
  const limit = 1n << 63n;
  if (num < -limit || num >= limit || den < -limit || den >= limit) {
    throw fail(input, 'integer outside signed 64-bit range');
  }
  if (den === 0n) {
    throw fail(input, 'denominator must not be zero');
  }
  // Integral ratios obey the same loss check as bigint inputs.
  if (num % den === 0n) {
    const integer = num / den;
    const result = Number(integer);
    if (BigInt(result) !== integer) {
      throw fail(input, 'integer cannot be represented exactly as a number');
    }
    return result;
  }
  const negative = (num < 0n) !== (den < 0n);
  const n = num < 0n ? -num : num;
  const d = den < 0n ? -den : den;
  // Normalize using integer shifts. The ratio of two int64 values is a normal f64.
  let exponent = n.toString(2).length - d.toString(2).length;
  if (exponent >= 0 ? n < (d << BigInt(exponent)) : (n << BigInt(-exponent)) < d) {
    exponent--;
  }
  const shift = 52 - exponent;
  const numerator = shift >= 0 ? n << BigInt(shift) : n;
  const denominator = shift >= 0 ? d : d << BigInt(-shift);
  let significand = numerator / denominator;
  const remainder = numerator % denominator;
  if (2n * remainder > denominator || (2n * remainder === denominator && significand % 2n !== 0n)) {
    significand++;
  }
  const result = Number(significand) * 2 ** (exponent - 52);
  return negative ? -result : result;
}

/**
 * Install the generated forms on both precision objects. Ratio results use f64.
 * @param {Record<string, any>} f64
 * @param {Record<string, any>} f32
 * @param {(input: string, reason: string) => Error} fail
 */
export function installNumberForms(f64, f32, fail) {
  for (const [member, names, single, ratio] of NUMBER_FORMS) {
    for (const target of [f64, f32]) {
      for (const [enabled, suffix] of [[single, 'F32'], [ratio, 'Ratio']]) {
        if (!enabled) continue;
        Object.defineProperty(target, member + suffix, {
          enumerable: true,
          value: Object.defineProperty((/** @type {unknown[]} */ ...args) => {
            if (args.length !== names.length) throw fail('', 'wrong argument count');
            if (suffix === 'Ratio') {
              return f64[member](...args.map((a, i) => rounded(a, names[i] ?? '', fail)));
            }
            const values = args.map((a, i) => {
              if (typeof a !== 'number') throw fail(names[i] ?? '', 'expected a number');
              return Math.fround(a);
            });
            const result = f32[member](...values);
            return Array.isArray(result) ? Object.freeze(result.map(Math.fround)) : Math.fround(result);
          }, 'length', { value: names.length }),
        });
      }
    }
  }
}
