// Test of the uncertain calls of stability.js (node --test wasm/tests/uncertain.mjs <module.wasm>, under 1 minute).
// Reference rows come from tests/data/uncertain_reference.tsv (made by its generator, never typed here).
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { load } from '../js/stability.js';

const wasmPath = process.env.STABILITY_WASM ?? process.argv.find((a) => a.endsWith('.wasm'));
const module = await load(readFileSync(wasmPath));
const f64 = module.f64;
const tsv = fileURLToPath(new URL('../../tests/data/uncertain_reference.tsv', import.meta.url));
const rows = readFileSync(tsv, 'utf8')
  .split('\n')
  .filter((l) => l !== '' && !l.startsWith('#'))
  .slice(1)
  .map((l) => l.split('\t'))
  .filter((c) => c[3] === 'identity')
  .map(([name, v, d, , g, s]) => ({
    name,
    v: v.split(',').map(Number),
    d: d.split(',').map(Number),
    g: g.split(',').map(Number),
    s: Number(s),
  }));
const near = (a, b) => Math.abs(a - b) <= 1e-9 * Math.max(Math.abs(b), 1e-300) + 1e-300;

test('JavaScript reference results', () => {
  let used = 0;
  for (const r of rows) {
    if (!f64.call || r.g.length !== r.v.length) continue;
    let got;
    try {
      const mixed = r.v.map((x, i) => (r.d[i] === 0 ? x : { value: x, stdDev: r.d[i] }));
      if (mixed.every((a) => typeof a === 'number')) continue;
      got = f64.call(r.name, mixed);
    } catch (e) {
      assert.fail(`${r.name}: ${e.message}`);
    }
    if (Array.isArray(got)) continue;
    used += 1;
    assert.equal(got.value, f64.call(r.name, r.v), r.name);
    assert.ok(near(got.stdDev, r.s), `${r.name} stdDev ${got.stdDev} ${r.s}`);
    r.g.forEach((g, i) => assert.ok(near(got.gradient[i], g), `${r.name} gradient ${i}`));
  }
  assert.ok(used > 10);
  const exact = f64.eulerLoad({ value: 200e9, stdDev: 0 }, 8e-6, 3);
  assert.equal(exact.stdDev, 0);
  assert.equal(exact.value, f64.eulerLoad(200e9, 8e-6, 3));
});

test('JavaScript plain compatibility', () => {
  assert.equal(typeof f64.eulerLoad(200e9, 8e-6, 3), 'number');
  assert.ok(Object.isFrozen(f64.plateKCompression(1.5)));
  assert.throws(() => f64.eulerLoad(-1, 8e-6, 3), { code: 'invalid_input', input: 'e' });
});

test('JavaScript input errors', () => {
  for (const bad of [-1, Infinity, NaN]) {
    assert.throws(() => f64.eulerLoad(200e9, { value: 8e-6, stdDev: bad }, 3), { input: 'std_dev' });
  }
  assert.throws(() => f64.eulerLoad(200e9, { constructor: { name: 'Uncertain' } }, 3), /correlations/);
  assert.throws(() => f64.eulerLoad(-1, { value: 8e-6, stdDev: 1e-7 }, 3), { code: 'invalid_input', input: 'e' });
  assert.throws(() => f64.eulerLoad(200e9, 'x', 3), { code: 'bad_call' });
});

test('JavaScript limit warnings', () => {
  const seen = [];
  const warn = console.warn;
  console.warn = (t) => seen.push(t);
  try {
    const r = f64.kBraced({ value: 1, stdDev: 0.5 }, 2);
    assert.deepEqual(r.warnings, [{ type: 'near_limit', input: 'ga' }]);
    assert.ok(Number.isFinite(r.value) && r.gradient.length === 2);
  } finally {
    console.warn = warn;
  }
  assert.equal(seen.length, 1);
  assert.match(seen[0], /near_limit.*ga/);
});

test('JavaScript jump handling', () => {
  // A seam with a step larger than 0.01 u gives a lost output or an error; both must be explicit.
  try {
    const r = f64.plateKCompression({ value: 1.4142135623730951, stdDev: 0.2 });
    for (const u of r.unavailable) {
      assert.equal(r[u.output], null);
      assert.ok(u.reason.length > 0);
    }
  } catch (e) {
    assert.ok(e.status !== undefined);
  }
});
