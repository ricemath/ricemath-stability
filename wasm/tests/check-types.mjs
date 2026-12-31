// Check the hand-written declarations against the loaded JavaScript value exports.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import * as js from '../js/stability.js';

const read = (name) => readFileSync(new URL(`../js/${name}`, import.meta.url), 'utf8');
const source = read('stability.js');
const declarations = read('stability.d.ts');
const names = (text, pattern) => [...text.matchAll(pattern)].map((m) => m[1]).sort();
assert.doesNotMatch(source, /export\s*(?:\{|default\b)/);
const values = names(source, /^export\s+(?:async\s+)?(?:const|let|var|class|function)\s+(\w+)/gm);
const declared = names(declarations, /^export\s+(?:const|let|var|class|function)\s+(\w+)/gm);
assert.deepEqual(values, Object.keys(js).sort(), 'JavaScript value exports');
assert.deepEqual(declared, values, 'declared value exports');
const m = await js.load(readFileSync(process.argv[2]));
const body = declarations.match(/export interface Functions extends NumberForms\s*\{([^}]+)\}/)[1];
const forms = read('number-forms.d.ts');
const members = [...new Set(names(body + forms, /^\s+(\w+)\(/gm))].sort();
for (const precision of [m.f64, m.f32]) {
  assert.deepEqual(members, Object.keys(precision).filter((n) => n !== 'call').sort(), 'Functions');
  assert.equal(typeof precision.call, 'function');
}
assert.match(declarations, /export interface Precision extends Functions extends NumberForms\s*\{[^}]*\bcall\(/);
const pkg = JSON.parse(read('package.json'));
assert.equal(Object.hasOwn(pkg, 'private'), false, 'the npm package is publishable');
for (const key of ['dependencies', 'devDependencies', 'peerDependencies', 'optionalDependencies']) {
  assert.equal(Object.keys(pkg[key] ?? {}).length, 0, key);
}
console.log(`types check: ${values.length} value exports and ${members.length} Functions members`);
