import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/stability.js";
import { engine, setEngine } from "../src/engine.ts";
import {
  euler_load,
  euler_load_foundation,
  euler_stress,
  stepped_column_factor,
} from "../src/functions.ts";

const wasmPath = process.env.RICEMATH_STABILITY_WASM;

function bits(x: number): bigint {
  return new DataView(new Float64Array([x]).buffer).getBigUint64(0);
}

function same(actual: number, expected: number): void {
  assert.equal(bits(actual), bits(expected));
}

await test("engine() before setEngine throws", (): void => {
  assert.throws(() => engine(), /setEngine/);
});

await test("functions equal the f64 members bit for bit", async (): Promise<void> => {
  assert.ok(wasmPath !== undefined && wasmPath !== "", "RICEMATH_STABILITY_WASM is not set");
  const module = await load(readFileSync(wasmPath));
  setEngine(module);
  const f = module.f64;
  same(euler_load(200e9, 8e-6, 4), f.eulerLoad(200e9, 8e-6, 4));
  same(
    stepped_column_factor(200e9, 3e-6, 1, 1e3, 3e-6, 2, 1e3),
    f.steppedColumnFactor(200e9, 3e-6, 1, 1e3, 3e-6, 2, 1e3),
  );
  const pair = f.eulerLoadFoundation(200e9, 8e-6, 4, 1e6);
  const row = euler_load_foundation(200e9, 8e-6, 4, 1e6);
  assert.equal(row.length, 1);
  same(row[0]?.[0] ?? Number.NaN, pair[0]);
  same(row[0]?.[1] ?? Number.NaN, pair[1]);
  same(euler_stress(200e9, 100), f.eulerStress(200e9, 100));
});

await test("an invalid input throws #NUM! naming the input", (): void => {
  assert.throws(() => euler_load(200e9, -1, 4), /^Error: #NUM! .*\bi\b/);
});
