import { readFileSync } from 'node:fs';
import { load, StabilityError } from './stability.js';
const m = await load(readFileSync(process.argv[2]));
console.log(m.version, m.functionNames.length, Object.keys(m.f64).length);
console.log(m.f64.eulerLoad(200e9, 8e-6, 3.0), m.f32.eulerLoad(200e9, 8e-6, 3.0), m.f64.plateKCompression(1.5));
for (const f of [() => m.f64.eulerLoad(-1, 8e-6, 3), () => m.f64.call('nope', []), () => m.f64.call('euler_load', [1])]) {
  try { f(); } catch (e) { console.log(e instanceof StabilityError, e.status, e.code, JSON.stringify(e.input), e.reason); }
}
const d = readFileSync(new URL('./stability.d.ts', import.meta.url), 'utf8');
const body = d.split('export interface Functions {')[1].split('\n}')[0];
const names = [...body.matchAll(/^\s+(\w+)\(/gm)].map((x) => x[1]);
console.log(JSON.stringify(names) === JSON.stringify(Object.keys(m.f64).filter((k) => k !== 'call')));
