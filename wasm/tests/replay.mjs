// Replay native call results without recomputing the mechanics in JavaScript.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { load, StabilityError } from '../js/stability.js';

const module = await WebAssembly.compile(readFileSync(process.argv[2]));
assert.deepEqual(WebAssembly.Module.imports(module), [], 'module imports');
const m = await load(module);
const view = new DataView(new ArrayBuffer(8));
function bits(value) {
  view.setFloat64(0, value, true);
  return view.getBigUint64(0, true).toString(16).padStart(16, '0');
}
function number(hex) {
  assert.match(hex, /^[0-9a-f]{16}$/);
  view.setBigUint64(0, BigInt(`0x${hex}`), true);
  return view.getFloat64(0, true);
}
const encode = (values) => values.map(bits).join(',') || '-';
const decode = (text) => text === '-' ? [] : text.split(',').map(number);
let count = 0;
let differences = 0;
let end;
const seen = new Set();
const samples = new Map();
for (const line of readFileSync(process.argv[3], 'utf8').trimEnd().split('\n')) {
  assert.equal(end, undefined, 'data after END');
  if (line.startsWith('END ')) {
    assert.match(line, /^END \d+$/);
    end = Number(line.slice(4));
    continue;
  }
  const columns = line.split('\t');
  assert.equal(columns.length, 8, 'R columns');
  const [tag, type, id, label, argumentsBits, resultsBits, statusText, field] = columns;
  assert.equal(tag, 'R');
  assert.ok(type === 'f64' || type === 'f32');
  assert.match(id, /^\d+$/);
  const name = m.functionNames[Number(id)];
  assert.ok(name, `unknown function ${id}`);
  const args = decode(argumentsBits);
  decode(resultsBits); // Validate the encoding even for an error row.
  const status = Number(statusText);
  assert.ok(Number.isInteger(status) && status >= 0 && status !== 100);
  let actual = '-';
  let actualStatus = 0;
  let actualField = '-';
  try {
    const result = m[type].call(name, args);
    actual = encode(Array.isArray(result) ? result : [result]);
  } catch (error) {
    if (!(error instanceof StabilityError)) throw error;
    actualStatus = error.status;
    actualField = error.input || '-';
  }
  if (actual !== resultsBits || actualStatus !== status || actualField !== field) {
    if (differences < 20) console.error(`${type} ${name} ${label}: expected ${resultsBits}/${status}/${field}, got ${actual}/${actualStatus}/${actualField}`);
    differences++;
  }
  seen.add(`${type}:${id}`);
  if (status === 0) samples.set(`${type}:${name}`, args);
  count++;
}
assert.equal(count, end, 'END count');
for (const type of ['f64', 'f32']) {
  m.functionNames.forEach((name, id) => assert.ok(seen.has(`${type}:${id}`), `no ${type} rows for ${name}`));
  for (const [member, name] of [['eulerLoad', 'euler_load'], ['plateKCompression', 'plate_k_compression'], ['gForKSway', 'g_for_k_sway']]) {
    const args = samples.get(`${type}:${name}`);
    assert.ok(args, `no successful sample for ${name}`);
    const array = (value) => Array.isArray(value) ? value : [value];
    assert.equal(encode(array(m[type][member](...args))), encode(array(m[type].call(name, args))), member);
  }
}
assert.equal(differences, 0, `${differences} fixture differences`);
console.log(`wasm replay: ${count} fixture rows with equal bits`);
