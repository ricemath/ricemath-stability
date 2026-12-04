// Run from the repository root; pass the built WebAssembly module path.
import { readFile } from 'node:fs/promises';
import { load, StabilityError } from './stability.js';

const m = await load(await readFile(process.argv[2]));
console.log(`eulerLoad: ${m.f64.eulerLoad(200000, 1e6, 3000)}`);
console.log(`secantYieldStress: ${m.f64.secantYieldStress(250, 200000, 100, 0.2)}`);
console.log(`kSway: ${m.f64.kSway(1, 1)}`);
const [k, halfWaves] = m.f64.plateKCompression(2.4);
console.log(`plateKCompression: k=${k} m=${halfWaves}`);
console.log(`amplificationUniformLoad (f32): ${m.f32.amplificationUniformLoad(0.4)}`);
try {
  m.f64.eulerLoad(-1, 1e6, 3000);
  throw new Error('expected an invalid-input error');
} catch (e) {
  if (!(e instanceof StabilityError)) throw e;
  console.log(`error: status=${e.status} code=${e.code} input=${e.input} reason=${e.reason}`);
}
