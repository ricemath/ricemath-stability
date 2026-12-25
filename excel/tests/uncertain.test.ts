import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/stability.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import * as uncertain from "../src/uncertain.ts";

type Plain = (...args: number[]) => number | number[][];
type Cells = (number | string | Error)[][];
type Uncertain = (...args: number[]) => Cells;
const plain: Readonly<Record<string, Plain>> = functions;
const flagged: Readonly<Record<string, Uncertain>> = uncertain;

const tsv = new URL("../../tests/data/uncertain_reference.tsv", import.meta.url);
const wasm = process.env.RICEMATH_STABILITY_WASM;
assert.ok(wasm, "RICEMATH_STABILITY_WASM is not set");
setEngine(await load(readFileSync(wasm)));

const rows = readFileSync(tsv, "utf8")
  .split("\n")
  .filter((line) => line !== "" && !line.startsWith("#"))
  .slice(1)
  .map((line) => line.split("\t"))
  .filter((c) => c[3] === "identity")
  .map(([name = "", v = "", d = "", , , s = ""]) => ({
    name,
    v: v.split(",").map(Number),
    d: d.split(",").map(Number),
    s: Number(s),
  }));

function near(a: number, b: number): boolean {
  return Math.abs(a - b) <= 1e-9 * Math.max(Math.abs(b), 1e-300) + 1e-300;
}

await test("every _U function agrees with the reference table for value and std_dev", (): void => {
  let used = 0;
  for (const row of rows) {
    const fn = flagged[`${row.name}_u`];
    assert.ok(fn, `missing ${row.name}_u`);
    const out = fn(...row.v, ...row.d);
    const first = out[0];
    assert.ok(first, row.name);
    const [value, dev, note] = first;
    assert.equal(typeof value, "number", row.name);
    assert.ok(near(Number(dev), row.s), `${row.name} std_dev ${String(dev)} vs ${String(row.s)}`);
    const base = plain[row.name]?.(...row.v);
    const want = Array.isArray(base) ? base.flat()[0] : base;
    assert.equal(Object.is(value, want), true, `${row.name} value bits`);
    assert.equal(typeof note, "string");
    used += 1;
  }
  assert.ok(used > 50);
});

await test("a two-output function gives two rows; zero or empty std_dev gives std_dev 0", (): void => {
  const two = uncertain.plate_k_compression_u(1.5, 0);
  assert.equal(two.length, 2);
  assert.equal(two[0]?.[1], 0);
  const empty = uncertain.euler_load_u(200e9, 8e-6, 3, 0, 0, undefined as unknown as number);
  assert.equal(empty[0]?.[1], 0);
});

await test("a bad std_dev or input is refused with a #NUM! error naming it", (): void => {
  assert.throws(() => uncertain.euler_load_u(200e9, 8e-6, 3, 0, -1, 0), /^Error: #NUM! .*std_dev/);
  assert.throws(() => uncertain.euler_load_u(200e9, -1, 3, 0, 0, 0), /^Error: #NUM! .*\bi\b/);
});

await test("a near-limit input gives the full result and a warning in the note cell", (): void => {
  const out = uncertain.euler_load_u(200e9, 8e-6, 3, 0, 8e-6 / 1.5, 0);
  assert.equal(typeof out[0]?.[0], "number");
  assert.match(String(out[0]?.[2]), /^near_limit: i/);
});
