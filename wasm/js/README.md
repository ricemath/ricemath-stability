# @ricemath/stability

This package calculates elastic stability values of structural members. It calculates column buckling loads and
stresses, effective length factors, beam-column amplification, and beam and plate buckling values. The JavaScript
wrapper computes nothing. Every number comes from the packaged module `stability.wasm`.

## Install

```sh
npm install @ricemath/stability
```

Use Node 22 or later. The package is an ES module only.

## Example (Node)

Save this program as `example.mjs`. Run it with `node example.mjs`.

```js
import { load, StabilityError } from '@ricemath/stability';

const m = await load(); // No argument: load the packaged stability.wasm.
console.log(m.f64.eulerLoad(200000, 1e6, 3000)); // prints: 219324.54224643015
console.log(m.f64.kSway(1, 1)); // prints: 1.3172751026289122
const [k, halfWaves] = m.f64.plateKCompression(2.4);
console.log(`k=${k} m=${halfWaves}`); // prints: k=4.134444444444444 m=2
try {
  m.f64.eulerLoad(-1, 1e6, 3000);
} catch (e) {
  if (!(e instanceof StabilityError)) throw e;
  console.log(e.code, e.input); // prints: invalid_input e
}
```

## Example (browser)

With no argument, `load()` fetches the file `stability.wasm` from the folder of `stability.js`.
Keep the two files together on your server.

```js
import { load } from '@ricemath/stability';

const m = await load();
```

A bundler can move or rename the `.wasm` file. Then give `load()` the bytes of the file.
Set `wasmUrl` to the address that your bundler gives to `stability.wasm`.

```js
import { load } from '@ricemath/stability';

const bytes = await (await fetch(wasmUrl)).arrayBuffer();
const m = await load(bytes);
```

`load()` also accepts a compiled `WebAssembly.Module`:

```js
const compiled = await WebAssembly.compileStreaming(fetch(wasmUrl));
const m = await load(compiled);
```

## Functions

The package exports these items.

| Export | Description |
| --- | --- |
| `load(source)` | Loads the module. `source` is optional: an `ArrayBuffer`, a typed array or a `WebAssembly.Module`. |
| `STATUS` | The status codes. |
| `StabilityError` | The error that a failed call throws. |

`load()` returns a promise of an object with `version`, `exports`, `functionNames`, `f64` and `f32`.
Call each function below on `f64` or `f32`, for example `m.f64.kSway(1, 1)`.

| Function | Result |
| --- | --- |
| `call(name, args)` | Calls a function by its module name, for example `euler_load`. |
| `eulerLoad(e, i, l_eff)` | Euler critical load of an ideal elastic column. |
| `steppedColumnFactor(e, i1, l1, n1, i2, l2, n2)` | Smallest load factor of a two-segment fixed-free column. |
| `eulerLoadFoundation(e, i, l, k_f)` | Pair: critical load and half-wave number of a pinned column on a foundation. |
| `eulerStress(e, slenderness)` | Euler critical stress. |
| `eulerSlenderness(e, stress)` | Slenderness at which the Euler stress equals `stress`. |
| `secantMaxStress(sigma, e, slenderness, ecc)` | Largest compressive stress of an eccentric pinned column. |
| `secantYieldStress(yield_stress, e, slenderness, ecc)` | Average stress at first yield, from the secant formula. |
| `secantMaxStressUnequal(sigma, e, slenderness, ecc_a, ecc_b)` | Largest stress with unequal end eccentricities. |
| `secantYieldStressUnequal(yield_stress, e, slenderness, ecc_a, ecc_b)` | Average stress at first yield with unequal end eccentricities. |
| `kBraced(ga, gb)` | Effective length factor K of a braced column. |
| `kSway(ga, gb)` | Effective length factor K of a sway column. |
| `gForKBraced(k, gb)` | End restraint G of a braced column for a target K. |
| `gForKSway(k, gb)` | End restraint G of a sway column for a target K. |
| `stabilityFunctions(p)` | Pair: stability functions `s` and `s c` of a compressed member. |
| `amplificationUniformLoad(p)` | Moment amplification, pinned member, uniform load. |
| `amplificationPointLoad(p)` | Moment amplification, pinned member, mid-span point load. |
| `amplificationEndMoments(p, beta)` | Moment amplification, pinned member, end moments. |
| `amplificationFixedUniformEnd(p)` | End moment amplification, fixed member, uniform load. |
| `amplificationFixedUniformMid(p)` | Mid-span moment amplification, fixed member, uniform load. |
| `amplificationFixedPointLoad(p)` | Moment amplification, fixed member, point load. |
| `deflectionAmplificationUniformLoad(p)` | Deflection amplification, pinned member, uniform load. |
| `deflectionAmplificationPointLoad(p)` | Deflection amplification, pinned member, point load. |
| `deflectionAmplificationFixedUniformLoad(p)` | Deflection amplification, fixed member, uniform load. |
| `deflectionAmplificationFixedPointLoad(p)` | Deflection amplification, fixed member, point load. |
| `johnsonTransition(yield_stress, e)` | Slenderness where the Johnson parabola meets the Euler curve. |
| `johnsonStress(yield_stress, e, slenderness)` | Johnson compressive stress. |
| `rankineStress(yield_stress, e, slenderness)` | Rankine-Gordon compressive stress. |
| `tangentModulus(e, sigma_02, n, sigma)` | Tangent modulus of the Ramberg-Osgood curve. |
| `tangentModulusStress(e, sigma_02, n, slenderness)` | Tangent modulus column stress. |
| `ltbMoment(e, g, iy, j, cw, l, k, kw)` | Critical moment of a doubly symmetric beam under uniform moment. |
| `ltbLength(e, g, iy, j, cw, m)` | Span at which the critical moment equals `m`. |
| `ltbMomentMonosymmetric(e, g, iy, j, cw, beta_x, l)` | Critical moment of a monosymmetric beam. |
| `plateKCompression(alpha)` | Pair: coefficient k and half-wave number m of a simply supported plate. |
| `plateKBiaxial(alpha, phi)` | Pair: k and m of a simply supported plate in biaxial stress. |
| `plateCriticalStress(k, e, nu, t, b)` | Critical stress of a plate from the coefficient k. |
| `plateKCompressionClamped(alpha)` | Pair: k and m with clamped unloaded edges. |
| `plateKCompressionFreeEdge(alpha, nu)` | Coefficient k with one free unloaded edge. |
| `torsionalLoad(e, g, j, cw, l_z, r0)` | Pure torsional buckling load. |
| `flexuralTorsionalSymmetric(py, pz, h)` | Flexural-torsional load, one axis of symmetry. |
| `flexuralTorsionalLoad(px, py, pz, x0, y0, r0)` | Flexural-torsional load, no axis of symmetry. |

A function with the word "Pair" returns a frozen array of two numbers. Each other function returns a number.

## Errors

A failed call throws `StabilityError`, which extends `Error`. It has these members:

- `status`: the status of the call.
- `code`: the name of the status kind, for example `invalid_input` or `bad_call`.
- `input`: the name of the input in error, or an empty string.
- `reason`: the text of the reason.
- `detail`: `set`, `expected`, `found`, `index`, `expectedValue` and `foundValue`.

`STATUS` has these codes:

| Name | Value | Meaning |
| --- | --- | --- |
| `OK` | 0 | Success. |
| `INVALID_INPUT` | 1 | An input is not permitted. |
| `NOT_FINITE` | 2 | A value is not finite. |
| `NOT_CONVERGED` | 3 | The calculation did not converge. |
| `BAD_CALL` | 100 | Wrong argument count, unknown function or too many values. |

The `status` of a calculation error also holds the position of the input.
Compare `status & 255` with `INVALID_INPUT`, `NOT_FINITE` or `NOT_CONVERGED`.
A panic in the module appears as a `WebAssembly.RuntimeError`.

## Numbers and accuracy

- `f64` uses JavaScript numbers directly.
- `f32` rounds each input to f32 and calculates in f32. It returns each result as a JavaScript number.
- Use one consistent unit system. Give angles in radians.
- The results are elastic mechanics values. They are not design strengths.
- The project tests compare the module with the native Rust build on recorded cases. The results have the same bits.
- Use one module instance for each thread.

## Documentation

Read the ABI, the wrapper and the rules in
[docs/wasm.md](https://github.com/ricemath/ricemath-stability/blob/HEAD/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option. See the files `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE` in the package.
