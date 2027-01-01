// Registry coverage and number-form examples; each test runs in under one minute.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { load, StabilityError } from '../js/stability.js';

const read = (path) => readFileSync(new URL(path, import.meta.url), 'utf8');
const lines = read('../../docs/number-forms.tsv').trimEnd().split('\n').map((s) => s.split('\t'));
const columns = lines.shift();
const rows = lines.map((cells) => Object.fromEntries(columns.map((c, i) => [c, cells[i]])));
const bytes = readFileSync(process.env.STABILITY_WASM ?? 'target/wasm32-unknown-unknown/release/ricemath_stability_wasm.wasm');
const m = await load(bytes);
const camel = (s) => s.replace(/_([a-z])/g, (_, c) => c.toUpperCase());
const page = read('../js/README.md');

test('registry coverage includes every available form or a documented omission', () => {
  for (const row of rows) {
    for (const [key, suffix] of [['f32', 'F32'], ['ratio', 'Ratio']]) {
      const name = camel(row.function) + suffix;
      if (row[key] === '-') {
        assert.equal(m.f64[name], undefined, name);
      } else if (m.functionNames.includes(row.function)) {
        assert.equal(typeof m.f64[name], 'function', name);
        assert.equal(typeof m.f32[name], 'function', name);
      } else {
        assert.ok(page.includes(`\`${row.function}\``), `missing omission: ${row.function}`);
      }
    }
  }
});

test('every form uses its registry example and preserves plain calls', () => {
  for (const row of rows.filter((r) => m.functionNames.includes(r.function))) {
    const name = camel(row.function);
    // Registry examples use scalar decimal literals, products and Rust suffixes.
    const args = row.example.split(',').map((s) => s.split('*')
      .map((v) => Number(v.trim().replace(/_/g, '').replace(/f64$/, '')))
      .reduce((a, b) => a * b, 1));
    assert.ok(args.every(Number.isFinite), row.function);
    for (const p of [m.f64, m.f32]) {
      if (row.f32 !== '-') {
        assert.deepEqual(p[name + 'F32'](...args), m.f32[name](...args.map(Math.fround)), name);
      }
      if (row.ratio !== '-') {
        const ratios = args.map((v, i) => {
          const [mantissa, exponent = '0'] = String(v).split('e');
          const digits = (mantissa.split('.')[1] ?? '').length - Number(exponent);
          const scale = 10n ** BigInt(Math.max(0, digits));
          const num = BigInt(mantissa.replace('.', '')) * 10n ** BigInt(Math.max(0, -digits));
          return i % 2 === 0 && scale === 1n ? num : { num, den: scale };
        });
        assert.deepEqual(p[name + 'Ratio'](...ratios), m.f64[name](...args), name);
        const bad = [...ratios];
        for (const value of [9007199254740993n, { num: 9007199254740993n, den: 1n },
          { num: 1n, den: 0n }, 1n << 63n, { num: 1n, den: 1n << 63n }, 1, null]) {
          bad[0] = value;
          assert.throws(() => p[name + 'Ratio'](...bad), StabilityError, name);
        }
      }
    }
  }
});

test('single precision overflow and bigint conversion boundaries', () => {
  assert.throws(() => m.f64.eulerLoadF32(1e40, 1, 1), StabilityError);
  assert.throws(() => m.f64.eulerLoadF32(3e38, 3e38, 1), StabilityError);
  assert.equal(m.f64.eulerStressRatio(1n << 53n, 1n << 53n), m.f64.eulerStress(2 ** 53, 2 ** 53));
  assert.equal(m.f64.eulerStressRatio({ num: 9007199254740993n, den: 3n }, 1n),
    m.f64.eulerStress(3002399751580331, 1));
  assert.equal(m.f64.eulerStressRatio({ num: -1n, den: -3n }, 1n), m.f64.eulerStress(1 / 3, 1));
  assert.equal(m.f64.eulerStressRatio({ num: 1n, den: 9223372036854775807n }, 1n),
    m.f64.eulerStress(1 / 2 ** 63, 1));
});
