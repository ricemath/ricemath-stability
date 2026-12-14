import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/stability.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { bits, fixtures } from "./lib/fixtures.ts";

const names = [
  "deflection_amplification_fixed_uniform_load",
  "deflection_amplification_fixed_point_load",
  "johnson_transition",
  "johnson_stress",
  "rankine_stress",
  "tangent_modulus",
  "tangent_modulus_stress",
  "ltb_moment",
  "ltb_length",
  "ltb_moment_monosymmetric",
  "plate_k_compression",
  "plate_k_biaxial",
  "plate_critical_stress",
  "plate_k_compression_clamped",
  "plate_k_compression_free_edge",
  "torsional_load",
  "flexural_torsional_symmetric",
  "flexural_torsional_load",
];
const bound: Readonly<Record<string, (...args: number[]) => number | number[][]>> = functions;

await test("part 3 exposes all 18 custom functions", (): void => {
  for (const name of names) assert.equal(typeof bound[name], "function", name);
});

const wasm = process.env.RICEMATH_STABILITY_WASM;
assert.ok(wasm, "RICEMATH_STABILITY_WASM is not set");
const module = await load(readFileSync(wasm));
setEngine(module);
const source = [...fixtures().entries()].filter(([label]) => !label.includes("_f32.tsv:"));
for (const name of names) {
  const member = name.replace(/_([a-z])/g, (_, letter: string): string => letter.toUpperCase());
  await test(`${name} equals ${member} bit for bit for two valid inputs`, (): void => {
    const wrapper = Reflect.get(module.f64, member) as (
      ...args: number[]
    ) => number | readonly number[];
    const fn = bound[name];
    assert.ok(fn, name);
    const inputs = new Set(
      source.filter(([, row]) => row[0] === name && row[5] === "-").map(([, row]) => row[3]),
    );
    assert.ok(inputs.size >= 2, name);
    for (const input of [...inputs].slice(0, 2)) {
      assert.ok(input);
      const args = input.split(",").map(Number);
      const expected = wrapper(...args);
      const actual = fn(...args);
      if (Array.isArray(expected)) assert.equal(Array.isArray(actual) && actual.length, 1);
      const values: number[] = Array.isArray(actual) ? actual.flat() : [actual];
      assert.deepEqual(
        values.map(bits),
        (typeof expected === "number" ? [expected] : expected).map(bits),
      );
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
