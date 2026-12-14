import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/stability.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { bits } from "./lib/fixtures.ts";

const cases: readonly [string, string, number[][]][] = [
  ["deflection_amplification_fixed_uniform_load", "deflectionAmplificationFixedUniformLoad", [[0], [3.99]]],
  ["deflection_amplification_fixed_point_load", "deflectionAmplificationFixedPointLoad", [[0], [3.99]]],
  ["johnson_transition", "johnsonTransition", [[250, 200000], [350, 210000]]],
  ["johnson_stress", "johnsonStress", [[250, 200000, 0], [250, 200000, 200]]],
  ["rankine_stress", "rankineStress", [[250, 200000, 0], [250, 200000, 100]]],
  ["tangent_modulus", "tangentModulus", [[200000, 250, 5, 0], [200000, 250, 5, 200]]],
  ["tangent_modulus_stress", "tangentModulusStress", [[200000, 250, 5, 50], [200000, 250, 5, 150]]],
  ["ltb_moment", "ltbMoment", [[200e9, 80e9, 1e-6, 1e-8, 0, 4, 1, 1], [200e9, 80e9, 1e-6, 1e-8, 1e-9, 4, 0.8, 1.2]]],
  ["ltb_length", "ltbLength", [[200e9, 80e9, 1e-6, 1e-8, 0, 10000], [200e9, 80e9, 1e-6, 1e-8, 1e-9, 20000]]],
  ["ltb_moment_monosymmetric", "ltbMomentMonosymmetric", [[200e9, 80e9, 1e-6, 1e-8, 0, 0, 4], [200e9, 80e9, 1e-6, 1e-8, 1e-9, -0.1, 4]]],
  ["plate_k_compression", "plateKCompression", [[1], [2.5]]],
  ["plate_k_biaxial", "plateKBiaxial", [[1, 0], [2.5, 0.5]]],
  ["plate_critical_stress", "plateCriticalStress", [[4, 200000, 0.3, 1, 100], [6, 200000, -0.2, 2, 150]]],
  ["plate_k_compression_clamped", "plateKCompressionClamped", [[1], [2.5]]],
  ["plate_k_compression_free_edge", "plateKCompressionFreeEdge", [[1, 0.3], [2.5, 0]]],
  ["torsional_load", "torsionalLoad", [[200e9, 80e9, 1e-8, 0, 4, 0.1], [200e9, 80e9, 1e-8, 1e-9, 4, 0.1]]],
  ["flexural_torsional_symmetric", "flexuralTorsionalSymmetric", [[100, 100, 1], [100, 200, 0.5]]],
  ["flexural_torsional_load", "flexuralTorsionalLoad", [[300, 100, 200, 0, 0, 0.1], [300, 100, 200, 0.02, -0.05, 0.1]]],
];
const bound: Readonly<Record<string, (...args: number[]) => number | number[][]>> = functions;

await test("part 3 exposes all 18 custom functions", (): void => {
  for (const [name] of cases) assert.equal(typeof bound[name], "function", name);
});

const wasm = process.env.RICEMATH_STABILITY_WASM;
assert.ok(wasm, "RICEMATH_STABILITY_WASM is not set");
const module = await load(readFileSync(wasm));
setEngine(module);
for (const [name, member, inputs] of cases) {
  await test(`${name} equals ${member} bit for bit for two valid inputs`, (): void => {
    const wrapper = Reflect.get(module.f64, member) as (...args: number[]) => number | readonly number[];
    const fn = bound[name];
    assert.ok(fn, name);
    for (const args of inputs) {
      const expected = wrapper(...args);
      const actual = fn(...args);
      if (Array.isArray(expected)) assert.equal(Array.isArray(actual) && actual.length, 1);
      const values = Array.isArray(actual) ? actual.flat() : [actual];
      assert.deepEqual(values.map(bits), (typeof expected === "number" ? [expected] : expected).map(bits));
    }
  });
}
for (const [name, args, field] of [
  ["deflection_amplification_fixed_point_load", [4], "p"],
  ["tangent_modulus", [200000, 250, 1, 200], "n"],
  ["ltb_moment", [200e9, 80e9, 1e-6, 1e-8, -1, 4, 1, 1], "cw"],
  ["plate_critical_stress", [4, 200000, 0.6, 1, 100], "nu"],
  ["flexural_torsional_symmetric", [100, 200, 0], "h"],
] as const) {
  await test(`${name} maps invalid ${field} to Excel #NUM!`, (): void => {
    const fn = bound[name];
    assert.ok(fn, name);
    assert.throws(() => fn(...args), new RegExp(`^Error: #NUM! .*input ${field}:`));
  });
}
