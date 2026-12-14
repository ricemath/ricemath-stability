import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load, STATUS } from "../../wasm/js/stability.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { bits, fixtures, numbers, results } from "./lib/fixtures.ts";

const bound: Readonly<Record<string, (...args: number[]) => number | number[][]>> = functions;

await test("all Euler, secant, alignment and requested beamcolumn functions are bound", (): void => {
  const names = [
    "euler_slenderness",
    "secant_max_stress",
    "secant_yield_stress",
    "secant_max_stress_unequal",
    "secant_yield_stress_unequal",
    "k_braced",
    "k_sway",
    "g_for_k_braced",
    "g_for_k_sway",
    "stability_functions",
    "amplification_uniform_load",
    "amplification_point_load",
    "amplification_end_moments",
    "amplification_fixed_uniform_end",
    "amplification_fixed_uniform_mid",
    "amplification_fixed_point_load",
    "deflection_amplification_uniform_load",
    "deflection_amplification_point_load",
  ];
  for (const name of names) assert.equal(typeof bound[name], "function", name);
});

await test("bit decoding preserves signed zero and treats dash as no values", (): void => {
  assert.deepEqual(numbers("-"), []);
  for (const value of [0, -0, Number.MIN_VALUE, Number.MAX_VALUE, Infinity, -Infinity]) {
    assert.deepEqual(numbers(bits(value)), [value]);
  }
  assert.throws(() => numbers("0x-"));
});

await test("every bound f64 fixture result has equal bits or the mapped Excel error", async (t): Promise<void> => {
  const path = process.env.RICEMATH_STABILITY_RESULTS;
  assert.ok(path, "RICEMATH_STABILITY_RESULTS is not set");
  const wasm = process.env.RICEMATH_STABILITY_WASM;
  assert.ok(wasm, "RICEMATH_STABILITY_WASM is not set");
  const module = await load(readFileSync(wasm));
  setEngine(module);
  const source = fixtures();
  const rows = results(path);
  assert.equal(rows.length, [...source.keys()].filter((key) => !key.includes("_f32.tsv:")).length);
  const seen = new Set<string>();
  const replayed = new Set<string>();
  const unbound = new Map<string, number>();
  for (const row of rows) {
    const name = module.functionNames[row.id];
    const fixture = source.get(row.label);
    assert.ok(name && fixture && !row.label.includes("_f32.tsv:"), row.label);
    assert.equal(fixture[0], name, row.label);
    assert.equal(seen.has(row.label), false, row.label);
    seen.add(row.label);
    assert.deepEqual(
      row.args.map(bits),
      fixture[3]
        ?.split(",")
        .map((value) => Number(value.replace("inf", "Infinity")))
        .map(bits),
      row.label,
    );
    const fn = bound[name];
    if (fn === undefined) {
      unbound.set(name, (unbound.get(name) ?? 0) + 1);
      continue;
    }
    replayed.add(name);
    if (row.status === STATUS.OK) {
      assert.equal(fixture[5], "-", row.label);
      const actual = fn(...row.args);
      if (Array.isArray(actual)) assert.equal(actual.length, 1, row.label);
      const values = Array.isArray(actual) ? actual.flat() : [actual];
      assert.equal(values.map(bits).join(","), row.expected, row.label);
    } else {
      assert.notEqual(fixture[5], "-", row.label);
      assert.equal(row.expected, "-", row.label);
      const numeric = [STATUS.INVALID_INPUT, STATUS.NOT_FINITE, STATUS.NOT_CONVERGED].some(
        (kind) => kind === (row.status & 255),
      );
      assert.throws(
        () => fn(...row.args),
        (error: unknown): boolean =>
          error instanceof Error &&
          error.message.startsWith(numeric ? "#NUM! " : "#VALUE! ") &&
          (row.field === "-" || error.message.includes(`input ${row.field}:`)),
        row.label,
      );
    }
  }
  assert.deepEqual([...replayed].sort(), Object.keys(bound).sort());
  const pending = [...unbound.values()].reduce((sum, count) => sum + count, 0);
  t.diagnostic(
    `Excel replay: ${String(rows.length - pending)} f64 rows with equal bits or mapped errors`,
  );
  t.diagnostic(`Unbound: ${String(pending)} rows; ${JSON.stringify(Object.fromEntries(unbound))}`);
});
