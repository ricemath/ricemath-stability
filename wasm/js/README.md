# @ricemath/stability

JavaScript wrapper of the ricemath-stability WebAssembly module: elastic stability values of pure mechanics
(Euler loads, secant formula, effective length factors, beam-column amplification, plate and lateral-torsional
buckling). The wrapper computes nothing; every number comes from the packaged module `stability.wasm`.

## Install

```sh
npm install @ricemath/stability
```

Node 22 or later, ES modules only.

## Example (Node)

```js
import { load, StabilityError } from '@ricemath/stability';

const m = await load(); // no argument: loads the packaged stability.wasm
console.log(m.version);
console.log(m.f64.eulerLoad(200e9, 8e-6, 3.0));
try {
  m.f64.eulerLoad(-1, 8e-6, 3.0);
} catch (e) {
  if (e instanceof StabilityError) console.log(e.code, e.input);
}
```

`load(bytes)` with the module bytes or a compiled `WebAssembly.Module` also works. In a browser, `load()` fetches
`stability.wasm` next to `stability.js`.

## Documentation

All functions, the status codes and the rules:
[docs/wasm.md](https://github.com/ricemath/ricemath-stability-rust/blob/HEAD/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option. See `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.
