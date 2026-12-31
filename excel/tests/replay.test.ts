import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load, STATUS } from "../../wasm/js/stability.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { bits, fixtures, numbers, results } from "./lib/fixtures.ts";

function decimal(value: string): number {
  return Number(value.replace("inf", "Infinity"));
}

const bound: Readonly<Record<string, (...args: number[]) => number | number[][]>> = functions;
const doc = readFileSync(new URL("../src/functions.ts", import.meta.url), "utf8");

function requireBinding(member: string, available: typeof bound, documentation = doc): void {
  const name = member.replace(/[A-Z]/g, (letter): string => `_${letter.toLowerCase()}`);
  assert.equal(typeof available[name], "function", `missing custom function for f64.${member}`);
  assert.equal(
    documentation.split(`@customfunction ${name.toUpperCase()}\n`).length - 1,
    1,
    `expected one custom function ID for f64.${member}`,
  );
}

function requirePlainBindings(members: readonly string[], available: typeof bound): void {
  // Excel exposes the plain functions; wasm number forms have their own registry coverage.
  for (const member of members.filter(
    (name) => name !== "call" && !name.endsWith("F32") && !name.endsWith("Ratio"),
  )) {
    requireBinding(member, available);
  }
}

await test("number forms do not require Excel bindings, but each plain member does", (): void => {
  const members = ["call", "johnsonTransition", "johnsonTransitionF32", "johnsonTransitionRatio"];
  requirePlainBindings(members, bound);
  assert.throws(() => {
    requirePlainBindings(members, {});
  }, /f64\.johnsonTransition/);
  assert.throws(() => {
    requirePlainBindings([...members, "newPlainFunction"], bound);
  }, /f64\.newPlainFunction/);
});

await test("a missing custom function fails and names the wrapper member", (): void => {
  assert.throws(() => {
    requireBinding("johnsonTransition", {});
  }, /f64\.johnsonTransition/);
});

await test("a missing or duplicate custom function ID fails and names the member", (): void => {
  for (const documentation of ["", "@customfunction JOHNSON_TRANSITION\n".repeat(2)]) {
    assert.throws(() => {
      requireBinding("johnsonTransition", bound, documentation);
    }, /f64\.johnsonTransition/);
  }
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
  requirePlainBindings(Object.keys(module.f64), bound);
  const source = fixtures();
  const rows = results(path);
  assert.equal(rows.length, [...source.keys()].filter((key) => !key.includes("_f32.tsv:")).length);
  const seen = new Set<string>();
  const replayed = new Set<string>();
  for (const row of rows) {
    const name = module.functionNames[row.id];
    const fixture = source.get(row.label);
    assert.ok(name && fixture && !row.label.includes("_f32.tsv:"), row.label);
    assert.equal(fixture[0], name, row.label);
    assert.equal(seen.has(row.label), false, row.label);
    seen.add(row.label);
    assert.deepEqual(row.args.map(bits), fixture[3]?.split(",").map(decimal).map(bits), row.label);
    const fn = bound[name];
    assert.ok(fn, `missing custom function for ${name}`);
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
  t.diagnostic(`Excel replay: ${String(rows.length)} f64 rows with equal bits or mapped errors`);
});
