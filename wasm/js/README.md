# @ricemath/stability, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-stability/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-stability/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-stability/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-stability/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-stability/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-stability/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-stability/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-stability/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-stability/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-stability/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-stability/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-stability/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-stability/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-stability/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-stability/blob/main/docs/excel-xll.md) | [PHP](https://github.com/ricemath/ricemath-stability/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-stability/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-stability/blob/main/vb/README.md)

ricemath-stability is a library of small calculations for slim parts that can bend, twist or buckle. Buckling means that a part under push suddenly bends away, even when the material is still strong. A thin ruler that you push on its ends does this. Engineers who design columns, beams, steel frames and thin plates need these numbers. So do students and people who write tools for them. You give the library sizes, material values and loads, and it gives back a force, a stress or a length. For example, you give the stiffness of a steel column and its length, and `euler_load` tells you the force at which the column starts to bend sideways. The library has no design rules and no safety factors: it gives the pure physical values.

## Install

```sh
npm install @ricemath/stability
```

- Use Node 22 or later, or a browser that supports WebAssembly.
- The package works on every platform that runs Node 22 or a current browser. It has no native code.
- The package is an ES module only. It has type declarations for TypeScript (`stability.d.ts`).
- Import the items that you need:

```js
import { load, STATUS, StabilityError } from '@ricemath/stability';
```

## Quick start

Save this program as `example.mjs`. Run it with `node example.mjs`.

```js
import { load } from '@ricemath/stability';

const m = await load(); // No argument: load the packaged stability.wasm.
console.log(m.f64.eulerLoad(200000, 1e6, 3000));
console.log(m.f64.kSway(1, 1));
const [k, halfWaves] = m.f64.plateKCompression(2.4);
console.log(`k=${k} m=${halfWaves}`);
```

Prints:

```text
219324.54224643015
1.3172751026289122
k=4.134444444444444 m=2
```

This program gives an error. The input `e` is below 0, so the call throws `StabilityError`.

```js
import { load, StabilityError } from '@ricemath/stability';

const m = await load();
try {
  m.f64.eulerLoad(-1, 1e6, 3000);
} catch (e) {
  if (!(e instanceof StabilityError)) throw e;
  console.log(e.code, e.input);
}
```

Prints:

```text
invalid_input e
```

In a browser, `load()` fetches the file `stability.wasm` from the folder of `stability.js`.
Keep the two files together on your server.

```js
import { load } from '@ricemath/stability';

const m = await load();
```

A bundler can move or rename the `.wasm` file. Then give `load()` the bytes of the file.
Set `wasmUrl` to the address that your bundler gives to `stability.wasm`.

```js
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
| `load(source)` | Loads the module. `source` is optional: an `ArrayBuffer`, a typed array or a `WebAssembly.Module`. It returns a promise. |
| `STATUS` | The status codes. |
| `StabilityError` | The error that a failed call throws. |

`load()` returns a promise of an object with `version`, `exports`, `functionNames`, `f64` and `f32`.
Call each function below on `f64` or `f32`, for example `m.f64.kSway(1, 1)`.
`call(name, args)` calls a function by its module name, for example `euler_load`.
A function with the word "Pair" returns a frozen array of two numbers. Each other function returns a number.
Each example below uses `m`, the module from `const m = await load();`.

| Function | Result |
| --- | --- |
| [`eulerLoad`](#eulerload) | The critical force, in the force unit that fits `e` and the lengths |
| [`eulerStress`](#eulerstress) | The critical stress, in the unit of `e` |
| [`eulerSlenderness`](#eulerslenderness) | The slenderness (no unit) |
| [`secantMaxStress`](#secantmaxstress) | The largest stress, in the unit of `sigma` |
| [`secantYieldStress`](#secantyieldstress) | The average stress at first yield, in the unit of `yield_stress` |
| [`johnsonTransition`](#johnsontransition) | The transition slenderness (no unit) |
| [`johnsonStress`](#johnsonstress) | The stress, in the unit of `yield_stress` |
| [`rankineStress`](#rankinestress) | The stress, in the unit of `yield_stress` |
| [`kBraced`](#kbraced) | The effective length factor K (no unit) |
| [`kSway`](#ksway) | The effective length factor K (no unit), above 1 |
| [`torsionalLoad`](#torsionalload) | The force at which twisting starts |
| [`flexuralTorsionalSymmetric`](#flexuraltorsionalsymmetric) | The smaller force at which bending and twisting buckle together |
| [`flexuralTorsionalLoad`](#flexuraltorsionalload) | The smallest force at which bending and twisting buckle together |
| [`ltbMoment`](#ltbmoment) | The critical moment (force times length) |
| [`ltbLength`](#ltblength) | The span (length) |
| [`plateKCompression`](#platekcompression) | Two numbers: the coefficient `k` (no unit), and the number of half waves `m` of the buckled shape (as a float) |
| [`plateKBiaxial`](#platekbiaxial) | Two numbers: the coefficient `k`, and the number of half waves `m` (as a float) |
| [`plateCriticalStress`](#platecriticalstress) | The critical stress, in the unit of `e` |
| [`amplificationUniformLoad`](#amplificationuniformload) | The factor by which the bending grows (no unit) |
| [`amplificationPointLoad`](#amplificationpointload) | The factor by which the bending grows (no unit) |
| [`amplificationEndMoments`](#amplificationendmoments) | The factor by which the bending grows (no unit) |

These functions are also in the module. Their types are in `stability.d.ts`.
Each takes `number` inputs and returns a `number`, or a pair when the description says so.

| Function | Result |
| --- | --- |
| `steppedColumnFactor(e, i1, l1, n1, i2, l2, n2)` | Smallest load factor of a two-segment fixed-free column. |
| `eulerLoadFoundation(e, i, l, k_f)` | Pair: critical load and half-wave number of a pinned column on a foundation. |
| `secantMaxStressUnequal(sigma, e, slenderness, ecc_a, ecc_b)` | Largest stress with unequal end eccentricities. |
| `secantYieldStressUnequal(yield_stress, e, slenderness, ecc_a, ecc_b)` | Average stress at first yield with unequal end eccentricities. |
| `gForKBraced(k, gb)` | End restraint G of a braced column for a target K. |
| `gForKSway(k, gb)` | End restraint G of a sway column for a target K. |
| `stabilityFunctions(p)` | Pair: stability functions `s` and `s c` of a compressed member. |
| `amplificationFixedUniformEnd(p)` | End moment amplification, fixed member, uniform load. |
| `amplificationFixedUniformMid(p)` | Mid-span moment amplification, fixed member, uniform load. |
| `amplificationFixedPointLoad(p)` | Moment amplification, fixed member, point load. |
| `deflectionAmplificationUniformLoad(p)` | Deflection amplification, pinned member, uniform load. |
| `deflectionAmplificationPointLoad(p)` | Deflection amplification, pinned member, point load. |
| `deflectionAmplificationFixedUniformLoad(p)` | Deflection amplification, fixed member, uniform load. |
| `deflectionAmplificationFixedPointLoad(p)` | Deflection amplification, fixed member, point load. |
| `tangentModulus(e, sigma_02, n, sigma)` | Tangent modulus of the Ramberg-Osgood curve. |
| `tangentModulusStress(e, sigma_02, n, slenderness)` | Tangent modulus column stress. |
| `ltbMomentMonosymmetric(e, g, iy, j, cw, beta_x, l)` | Critical moment of a monosymmetric beam. |
| `plateKCompressionClamped(alpha)` | Pair: k and m with clamped unloaded edges. |
| `plateKCompressionFreeEdge(alpha, nu)` | Coefficient k with one free unloaded edge. |

### `eulerLoad`

- **In plain words:** Tells you the force at which a long, thin, straight column starts to bend sideways. You need it when you check that a column is not too slim for its load.
- **Call:** `m.f64.eulerLoad(e, i, l_eff)`. It returns a `number`. `m.f32.eulerLoad` takes the same inputs. It rounds them to `f32` and calculates in `f32`.
- **Inputs:** all are JavaScript `number` values.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `e` | `number` | for example Pa | elastic modulus of the material, a stress (for example Pa) | Finite, above 0. |
| `i` | `number` | length to the power 4 | second moment of area of the cross-section (length to the power 4) | Finite, above 0. |
| `l_eff` | `number` | length | effective length of the column (length) | Finite, above 0. |

- **Result:** The critical force, in the force unit that fits `e` and the lengths. The type is `number`.
- **Errors:** the call throws `StabilityError` when `e`, `i` or `l_eff` is not finite or is 0 or less; or the result is too large for the number type. `e.code` is `invalid_input` or `not_finite`. `e.input` names the input in error. Correct that input.
- **Example:** `m` is the loaded module (see Quick start).

```js
console.log(m.f64.eulerLoad(200000, 1000000, 3000));
```

Prints:

```text
219324.54224643015
```

- **Method:** Euler's elastic buckling formula: pi squared times stiffness over effective length squared.

### `eulerStress`

- **In plain words:** Tells you the stress at which a column of a given slenderness starts to bend sideways. Use it when you know the slenderness and not the section.
- **Call:** `m.f64.eulerStress(e, slenderness)`. It returns a `number`. `m.f32.eulerStress` takes the same inputs. It rounds them to `f32` and calculates in `f32`.
- **Inputs:** all are JavaScript `number` values.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `e` | `number` | stress | elastic modulus (stress) | Finite, above 0. |
| `slenderness` | `number` | no unit | effective length divided by radius of gyration (no unit) | Finite, above 0. |

- **Result:** The critical stress, in the unit of `e`. The type is `number`.
- **Errors:** the call throws `StabilityError` when `e` or `slenderness` is not finite or is 0 or less; or the result is too large. `e.code` is `invalid_input` or `not_finite`. `e.input` names the input in error. Correct that input.
- **Example:** `m` is the loaded module (see Quick start).

```js
console.log(m.f64.eulerStress(200000, 100));
```

Prints:

```text
197.39208802178717
```

- **Method:** Euler stress: pi squared times `e` over slenderness squared.

### `eulerSlenderness`

- **In plain words:** Tells you how slim a column may be before a given stress makes it bend sideways. It is the reverse of `euler_stress`.
- **Call:** `m.f64.eulerSlenderness(e, stress)`. It returns a `number`. `m.f32.eulerSlenderness` takes the same inputs. It rounds them to `f32` and calculates in `f32`.
- **Inputs:** all are JavaScript `number` values.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `e` | `number` | stress | elastic modulus (stress) | Finite, above 0. |
| `stress` | `number` | same unit as the other inputs | target stress, same unit as `e` | Finite, above 0. |

- **Result:** The slenderness (no unit). The type is `number`.
- **Errors:** the call throws `StabilityError` when `e` or `stress` is not finite or is 0 or less; or the result is too large. `e.code` is `invalid_input` or `not_finite`. `e.input` names the input in error. Correct that input.
- **Example:** `m` is the loaded module (see Quick start).

```js
console.log(m.f64.eulerSlenderness(200000, 100));
```

Prints:

```text
140.49629462081452
```

- **Method:** Solves the Euler stress formula for the slenderness.

### `secantMaxStress`

- **In plain words:** Tells you the largest stress in a column when the load does not push exactly on the centre line. Use it to see how much a small offset adds to the stress.
- **Call:** `m.f64.secantMaxStress(sigma, e, slenderness, ecc)`. It returns a `number`. `m.f32.secantMaxStress` takes the same inputs. It rounds them to `f32` and calculates in `f32`.
- **Inputs:** all are JavaScript `number` values.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sigma` | `number` | stress | average stress, force over area (stress) | Finite, 0 or more, and below the Euler stress of the column. |
| `e` | `number` | same unit as the other inputs | elastic modulus, same unit | Finite, above 0. |
| `slenderness` | `number` | no unit | effective length over radius of gyration (no unit) | Finite, above 0. |
| `ecc` | `number` | no unit | offset ratio, offset times distance to the edge over radius of gyration squared (no unit) | Finite, 0 or more. |

- **Result:** The largest stress, in the unit of `sigma`. The type is `number`.
- **Errors:** the call throws `StabilityError` when `sigma` is below 0, or is at or above the Euler stress; `e` or `slenderness` is 0 or less; `ecc` is below 0; an input is not finite; or the result is too large. `e.code` is `invalid_input` or `not_finite`. `e.input` names the input in error. Correct that input.
- **Example:** `m` is the loaded module (see Quick start).

```js
console.log(m.f64.secantMaxStress(100, 200000, 100, 0.2));
```

Prints:

```text
145.71938426346114
```

- **Method:** The secant formula of a column with pinned ends and an offset load.

### `secantYieldStress`

- **In plain words:** Tells you the average stress at which an offset column first starts to yield (the material starts to deform for good). It is the reverse of `secant_max_stress`.
- **Call:** `m.f64.secantYieldStress(yield_stress, e, slenderness, ecc)`. It returns a `number`. `m.f32.secantYieldStress` takes the same inputs. It rounds them to `f32` and calculates in `f32`.
- **Inputs:** all are JavaScript `number` values.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `yield_stress` | `number` | stress | yield stress of the material (stress) | Finite, above 0. |
| `e` | `number` | same unit as the other inputs | elastic modulus, same unit | Finite, above 0. |
| `slenderness` | `number` | same unit as the other inputs | no unit | Finite, above 0. |
| `ecc` | `number` | no unit | offset ratio, as for `secant_max_stress` (no unit) | Finite, above 0. |

- **Result:** The average stress at first yield, in the unit of `yield_stress`. The type is `number`.
- **Errors:** the call throws `StabilityError` when an input is not finite or is 0 or less; the search finds no answer; or the result is too large. `e.code` is `invalid_input` or `not_finite` or `not_converged`. `e.input` names the input in error. Correct that input.
- **Example:** `m` is the loaded module (see Quick start).

```js
console.log(m.f64.secantYieldStress(250, 200000, 100, 0.25));
```

Prints:

```text
132.29652427848828
```

- **Method:** Searches by bisection for the stress at which the largest stress equals the yield stress.

### `johnsonTransition`

- **In plain words:** Tells you the slenderness where two column rules meet. Below it the column fails by yielding. Above it the column bends sideways.
- **Call:** `m.f64.johnsonTransition(yield_stress, e)`. It returns a `number`. `m.f32.johnsonTransition` takes the same inputs. It rounds them to `f32` and calculates in `f32`.
- **Inputs:** all are JavaScript `number` values.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `yield_stress` | `number` | stress | yield stress (stress) | Finite, above 0. |
| `e` | `number` | same unit as the other inputs | elastic modulus, same unit | Finite, above 0. |

- **Result:** The transition slenderness (no unit). The type is `number`.
- **Errors:** the call throws `StabilityError` when `yield_stress` or `e` is not finite or is 0 or less; or the result is too large. `e.code` is `invalid_input` or `not_finite`. `e.input` names the input in error. Correct that input.
- **Example:** `m` is the loaded module (see Quick start).

```js
console.log(m.f64.johnsonTransition(250, 200000));
```

Prints:

```text
125.66370614359174
```

- **Method:** Makes the parabola and the Euler curve meet with the same slope, and gives the slenderness at that point.

### `johnsonStress`

- **In plain words:** Tells you the failure stress of a column of a given slenderness, for short and long columns with one rule. Use it when a column may yield before it bends.
- **Call:** `m.f64.johnsonStress(yield_stress, e, slenderness)`. It returns a `number`. `m.f32.johnsonStress` takes the same inputs. It rounds them to `f32` and calculates in `f32`.
- **Inputs:** all are JavaScript `number` values.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `yield_stress` | `number` | stress | yield stress (stress) | Finite, above 0. |
| `e` | `number` | same unit as the other inputs | elastic modulus, same unit | Finite, above 0. |
| `slenderness` | `number` | same unit as the other inputs | no unit | Finite, 0 or more. |

- **Result:** The stress, in the unit of `yield_stress`. A slenderness of 0 gives the yield stress. The type is `number`.
- **Errors:** the call throws `StabilityError` when `yield_stress` or `e` is 0 or less; `slenderness` is below 0; an input is not finite; or the result is too large. `e.code` is `invalid_input` or `not_finite`. `e.input` names the input in error. Correct that input.
- **Example:** `m` is the loaded module (see Quick start).

```js
console.log(m.f64.johnsonStress(250, 200000, 60));
```

Prints:

```text
221.50341710059251
```

- **Method:** A parabola below the transition slenderness, and the Euler stress above it.

### `rankineStress`

- **In plain words:** Tells you the failure stress of a column by a second rule. This rule blends yielding and sideways bending in one smooth curve.
- **Call:** `m.f64.rankineStress(yield_stress, e, slenderness)`. It returns a `number`. `m.f32.rankineStress` takes the same inputs. It rounds them to `f32` and calculates in `f32`.
- **Inputs:** all are JavaScript `number` values.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `yield_stress` | `number` | stress | yield stress (stress) | Finite, above 0. |
| `e` | `number` | same unit as the other inputs | elastic modulus, same unit | Finite, above 0. |
| `slenderness` | `number` | same unit as the other inputs | no unit | Finite, 0 or more. |

- **Result:** The stress, in the unit of `yield_stress`. A slenderness of 0 gives the yield stress. The type is `number`.
- **Errors:** the call throws `StabilityError` when `yield_stress` or `e` is 0 or less; `slenderness` is below 0; an input is not finite; or the result is too large. `e.code` is `invalid_input` or `not_finite`. `e.input` names the input in error. Correct that input.
- **Example:** `m` is the loaded module (see Quick start).

```js
console.log(m.f64.rankineStress(250, 200000, 60));
```

Prints:

```text
171.70974449966667
```

- **Method:** Combines the yield stress and the Euler stress as the reverse of the sum of their reverses.

### `kBraced`

- **In plain words:** Tells you how long a column behaves, as a share of its real length, when the frame cannot sway. Use the answer with `euler_load`.
- **Call:** `m.f64.kBraced(ga, gb)`. It returns a `number`. `m.f32.kBraced` takes the same inputs. It rounds them to `f32` and calculates in `f32`.
- **Inputs:** all are JavaScript `number` values.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `ga` | `number` | no unit | stiffness ratio at one end, the sum of column stiffness over the sum of beam stiffness (no unit) | Finite, above 0. Tested from 0.000001 to 1000000. |
| `gb` | `number` | same unit as the other inputs | same ratio at the other end | Finite, above 0. |

- **Result:** The effective length factor K (no unit). The type is `number`.
- **Errors:** the call throws `StabilityError` when `ga` or `gb` is not finite or is 0 or less; the search finds no answer; or the result is not finite. `e.code` is `invalid_input` or `not_finite` or `not_converged`. `e.input` names the input in error. Correct that input.
- **Example:** `m` is the loaded module (see Quick start).

```js
console.log(m.f64.kBraced(1, 1));
```

Prints:

```text
0.7742650686480755
```

- **Method:** Solves the alignment chart equation for a frame that cannot sway, by a root search.

### `kSway`

- **In plain words:** Tells you how long a column behaves, as a share of its real length, when the frame can sway. The answer is more than 1.
- **Call:** `m.f64.kSway(ga, gb)`. It returns a `number`. `m.f32.kSway` takes the same inputs. It rounds them to `f32` and calculates in `f32`.
- **Inputs:** all are JavaScript `number` values.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `ga` | `number` | no unit | stiffness ratio at one end (no unit) | Finite, above 0. Tested from 0.000001 to 1000000. |
| `gb` | `number` | same unit as the other inputs | same ratio at the other end | Finite, above 0. |

- **Result:** The effective length factor K (no unit), above 1. The type is `number`.
- **Errors:** the call throws `StabilityError` when `ga` or `gb` is not finite or is 0 or less; the search finds no answer; or the result is not finite. `e.code` is `invalid_input` or `not_finite` or `not_converged`. `e.input` names the input in error. Correct that input.
- **Example:** `m` is the loaded module (see Quick start).

```js
console.log(m.f64.kSway(1, 1));
```

Prints:

```text
1.3172751026289122
```

- **Method:** Solves the alignment chart equation for a frame that can sway, by a root search.

### `torsionalLoad`

- **In plain words:** Tells you the force at which a thin open section, such as an angle or a channel, starts to twist along its length.
- **Call:** `m.f64.torsionalLoad(e, g, j, cw, l_z, r0)`. It returns a `number`. `m.f32.torsionalLoad` takes the same inputs. It rounds them to `f32` and calculates in `f32`.
- **Inputs:** all are JavaScript `number` values.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `e` | `number` | stress | elastic modulus (stress) | Finite, above 0. |
| `g` | `number` | stress | shear modulus (stress) | Finite, above 0. |
| `j` | `number` | length to the power 4 | torsion constant (length to the power 4) | Finite, above 0. |
| `cw` | `number` | length to the power 6 | warping constant (length to the power 6) | Finite, 0 or more. |
| `l_z` | `number` | length | effective length for twisting (length) | Finite, above 0. |
| `r0` | `number` | length | polar radius of gyration about the shear centre (length) | Finite, above 0. |

- **Result:** The force at which twisting starts. The type is `number`.
- **Errors:** the call throws `StabilityError` when `cw` is below 0; any other input is 0 or less; an input is not finite; or the result is too large. `e.code` is `invalid_input` or `not_finite`. `e.input` names the input in error. Correct that input.
- **Example:** `m` is the loaded module (see Quick start).

```js
console.log(m.f64.torsionalLoad(200000, 80000, 10000, 10000000000, 3000, 100));
```

Prints:

```text
299324.5422464301
```

- **Method:** Adds the twist stiffness of the section and its warping stiffness, then divides by the polar radius squared.

### `flexuralTorsionalSymmetric`

- **In plain words:** Tells you the buckling force of a column that bends and twists together, when the section has one line of symmetry.
- **Call:** `m.f64.flexuralTorsionalSymmetric(py, pz, h)`. It returns a `number`. `m.f32.flexuralTorsionalSymmetric` takes the same inputs. It rounds them to `f32` and calculates in `f32`.
- **Inputs:** all are JavaScript `number` values.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `py` | `number` | force | Euler force for bending (force) | Finite, above 0. |
| `pz` | `number` | force | force for pure twisting (force) | Finite, above 0. |
| `h` | `number` | no unit | shape factor (no unit) | Above 0 and at most 1. |

- **Result:** The smaller force at which bending and twisting buckle together. The type is `number`.
- **Errors:** the call throws `StabilityError` when `py`, `pz` or `h` is 0 or less; `h` is above 1; an input is not finite; or the result is too large. `e.code` is `invalid_input` or `not_finite`. `e.input` names the input in error. Correct that input.
- **Example:** `m` is the loaded module (see Quick start).

```js
console.log(m.f64.flexuralTorsionalSymmetric(1000, 800, 0.9));
```

Prints:

```text
666.6666666666667
```

- **Method:** Solves a quadratic equation and takes the smaller root.

### `flexuralTorsionalLoad`

- **In plain words:** Tells you the buckling force of a column that bends and twists together, when the section has no line of symmetry.
- **Call:** `m.f64.flexuralTorsionalLoad(px, py, pz, x0, y0, r0)`. It returns a `number`. `m.f32.flexuralTorsionalLoad` takes the same inputs. It rounds them to `f32` and calculates in `f32`.
- **Inputs:** all are JavaScript `number` values.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `px` | `number` | force | Euler force about the first axis (force) | Finite, above 0. |
| `py` | `number` | force | Euler force about the second axis (force) | Finite, above 0. |
| `pz` | `number` | force | force for pure twisting (force) | Finite, above 0. |
| `x0` | `number` | length | shear centre offset in the first direction (length) | Finite; it may be negative. |
| `y0` | `number` | length | shear centre offset in the second direction (length) | Finite; it may be negative. |
| `r0` | `number` | length | polar radius about the shear centre (length) | Finite, above 0. Its square must be above `x0` squared plus `y0` squared. |

- **Result:** The smallest force at which bending and twisting buckle together. The type is `number`.
- **Errors:** the call throws `StabilityError` when a force or `r0` is 0 or less; an offset is not finite; the offsets are too large for `r0`; the root search fails; or the result is too large. `e.code` is `invalid_input` or `not_finite` or `not_converged`. `e.input` names the input in error. Correct that input.
- **Example:** `m` is the loaded module (see Quick start).

```js
console.log(m.f64.flexuralTorsionalLoad(1000, 1200, 800, 10, 20, 100));
```

Prints:

```text
733.6319532400119
```

- **Method:** Finds the lowest root of the coupled cubic equation by a root search.

### `ltbMoment`

- **In plain words:** Tells you the bending moment at which a deep, narrow beam twists and falls sideways. You need it when a beam has no side support along its span.
- **Call:** `m.f64.ltbMoment(e, g, iy, j, cw, l, k, kw)`. It returns a `number`. `m.f32.ltbMoment` takes the same inputs. It rounds them to `f32` and calculates in `f32`.
- **Inputs:** all are JavaScript `number` values.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `e` | `number` | stress | elastic modulus (stress) | Finite, above 0. |
| `g` | `number` | stress | shear modulus (stress) | Finite, above 0. |
| `iy` | `number` | length to the power 4 | second moment of area about the weak axis (length to the power 4) | Finite, above 0. |
| `j` | `number` | length to the power 4 | torsion constant (length to the power 4) | Finite, above 0. |
| `cw` | `number` | length to the power 6 | warping constant (length to the power 6) | Finite, 0 or more. |
| `l` | `number` | length | span between side supports (length) | Finite, above 0. |
| `k` | `number` | no unit | effective length factor for sideways bending (no unit) | Finite, above 0. |
| `kw` | `number` | no unit | effective length factor for warping (no unit) | Finite, above 0. |

- **Result:** The critical moment (force times length). The type is `number`.
- **Errors:** the call throws `StabilityError` when `cw` is below 0; any other input is 0 or less; an input is not finite; or the result is too large. `e.code` is `invalid_input` or `not_finite`. `e.input` names the input in error. Correct that input.
- **Example:** `m` is the loaded module (see Quick start).

```js
console.log(m.f64.ltbMoment(200000, 80000, 1000000, 10000, 10000000000, 3000, 1, 1));
```

Prints:

```text
25622103.389714226
```

- **Method:** The elastic formula for a beam with equal end moments, with one term for twisting and one for warping.

### `ltbLength`

- **In plain words:** Tells you how long a beam may span between side supports before a given moment makes it fall sideways. It is the reverse of `ltb_moment` with both factors at 1.
- **Call:** `m.f64.ltbLength(e, g, iy, j, cw, m)`. It returns a `number`. `m.f32.ltbLength` takes the same inputs. It rounds them to `f32` and calculates in `f32`.
- **Inputs:** all are JavaScript `number` values.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `e` | `number` | stress | elastic modulus (stress) | Finite, above 0. |
| `g` | `number` | stress | shear modulus (stress) | Finite, above 0. |
| `iy` | `number` | length to the power 4 | weak axis second moment of area (length to the power 4) | Finite, above 0. |
| `j` | `number` | length to the power 4 | torsion constant (length to the power 4) | Finite, above 0. |
| `cw` | `number` | length to the power 6 | warping constant (length to the power 6) | Finite, 0 or more. |
| `m` | `number` | force times length | target moment (force times length) | Finite, above 0. |

- **Result:** The span (length). The type is `number`.
- **Errors:** the call throws `StabilityError` when `cw` is below 0; any other input is 0 or less; an input is not finite; or the result is too large. `e.code` is `invalid_input` or `not_finite`. `e.input` names the input in error. Correct that input.
- **Example:** `m` is the loaded module (see Quick start).

```js
console.log(m.f64.ltbLength(200000, 80000, 1000000, 10000, 10000000000, 25000000));
```

Prints:

```text
3042.929339956786
```

- **Method:** Solves the critical moment formula for the span.

### `plateKCompression`

- **In plain words:** Tells you the buckling coefficient of a flat rectangular plate that is pushed along its length. Use it before `plate_critical_stress`.
- **Call:** `m.f64.plateKCompression(alpha)`. It returns a pair `readonly [number, number]`. `m.f32.plateKCompression` takes the same inputs. It rounds them to `f32` and calculates in `f32`.
- **Inputs:** all are JavaScript `number` values.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `alpha` | `number` | no unit | length over width of the plate (no unit) | Finite, above 0. Tested from 0.1 to 1000000. |

- **Result:** Two numbers: the coefficient `k` (no unit), and the number of half waves `m` of the buckled shape (as a float). The pair holds `[k, m]`. `m` is a `number`.
- **Errors:** the call throws `StabilityError` when `alpha` is not finite or is 0 or less; or `k` is too large. `e.code` is `invalid_input` or `not_finite`. `e.input` names the input in error. Correct that input.
- **Example:** `m` is the loaded module (see Quick start).

```js
const [k, halfWaves] = m.f64.plateKCompression(1.5);
console.log(k, halfWaves);
```

Prints:

```text
4.340277777777777 2
```

- **Method:** Takes the lowest coefficient over the whole numbers of half waves, for a plate with simply supported edges.

### `plateKBiaxial`

- **In plain words:** Tells you the buckling coefficient of a flat plate that is pushed along its length and also pushed or pulled across its width.
- **Call:** `m.f64.plateKBiaxial(alpha, phi)`. It returns a pair `readonly [number, number]`. `m.f32.plateKBiaxial` takes the same inputs. It rounds them to `f32` and calculates in `f32`.
- **Inputs:** all are JavaScript `number` values.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `alpha` | `number` | no unit | length over width (no unit) | Finite, above 0. Tested from 0.1 to 1000000. |
| `phi` | `number` | no unit | cross stress over length stress (no unit) | Finite, at most 2. A negative value means a pull. |

- **Result:** Two numbers: the coefficient `k`, and the number of half waves `m` (as a float). The pair holds `[k, m]`. `m` is a `number`.
- **Errors:** the call throws `StabilityError` when `alpha` is 0 or less; `phi` is above 2; an input is not finite; or `k` is too large. `e.code` is `invalid_input` or `not_finite`. `e.input` names the input in error. Correct that input.
- **Example:** `m` is the loaded module (see Quick start).

```js
const [k, halfWaves] = m.f64.plateKBiaxial(1.5, 0.5);
console.log(k, halfWaves);
```

Prints:

```text
2.2091503267973858 1
```

- **Method:** Takes the lowest coefficient over the whole numbers of half waves, with the cross stress added.

### `plateCriticalStress`

- **In plain words:** Tells you the stress at which a flat plate starts to buckle, when you know its coefficient, material, thickness and width.
- **Call:** `m.f64.plateCriticalStress(k, e, nu, t, b)`. It returns a `number`. `m.f32.plateCriticalStress` takes the same inputs. It rounds them to `f32` and calculates in `f32`.
- **Inputs:** all are JavaScript `number` values.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `k` | `number` | no unit | buckling coefficient (no unit) | Finite, above 0. |
| `e` | `number` | stress | elastic modulus (stress) | Finite, above 0. |
| `nu` | `number` | no unit | Poisson's ratio of the material, how much it gets thinner when you stretch it (no unit) | Finite, above -1 and at most 0.5. |
| `t` | `number` | length | plate thickness (length) | Finite, above 0. |
| `b` | `number` | length, same unit as `t` | plate width (length, same unit as `t`) | Finite, above 0. |

- **Result:** The critical stress, in the unit of `e`. The type is `number`.
- **Errors:** the call throws `StabilityError` when `k`, `e`, `t` or `b` is 0 or less; `nu` is outside its range; an input is not finite; or the result is too large. `e.code` is `invalid_input` or `not_finite`. `e.input` names the input in error. Correct that input.
- **Example:** `m` is the loaded module (see Quick start).

```js
console.log(m.f64.plateCriticalStress(4, 200000, 0.3, 10, 200));
```

Prints:

```text
1807.61985367937
```

- **Method:** The classic plate buckling formula: `k` times a stiffness term times thickness over width, squared.

### `amplificationUniformLoad`

- **In plain words:** Tells you by how much a compression force makes the bending of a column grow, when the sideways load is spread along the column.
- **Call:** `m.f64.amplificationUniformLoad(p)`. It returns a `number`. `m.f32.amplificationUniformLoad` takes the same inputs. It rounds them to `f32` and calculates in `f32`.
- **Inputs:** all are JavaScript `number` values.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `number` | no unit | compression force over the Euler force of the column (no unit) | Finite, 0 or more, and below 1. |

- **Result:** The factor by which the bending grows (no unit). The type is `number`.
- **Errors:** the call throws `StabilityError` when `p` is below 0, is 1 or more, or is not finite; or the result is too large. `e.code` is `invalid_input` or `not_finite`. `e.input` names the input in error. Correct that input.
- **Example:** `m` is the loaded module (see Quick start).

```js
console.log(m.f64.amplificationUniformLoad(0.4));
```

Prints:

```text
1.6863695684240598
```

- **Method:** A closed formula from the beam-column equation for pinned ends.

### `amplificationPointLoad`

- **In plain words:** Tells you by how much a compression force makes the bending of a column grow, when one sideways load acts at mid-span.
- **Call:** `m.f64.amplificationPointLoad(p)`. It returns a `number`. `m.f32.amplificationPointLoad` takes the same inputs. It rounds them to `f32` and calculates in `f32`.
- **Inputs:** all are JavaScript `number` values.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `number` | no unit | compression force over the Euler force (no unit) | Finite, 0 or more, and below 1. |

- **Result:** The factor by which the bending grows (no unit). The type is `number`.
- **Errors:** the call throws `StabilityError` when `p` is below 0, is 1 or more, or is not finite; or the result is too large. `e.code` is `invalid_input` or `not_finite`. `e.input` names the input in error. Correct that input.
- **Example:** `m` is the loaded module (see Quick start).

```js
console.log(m.f64.amplificationPointLoad(0.4));
```

Prints:

```text
1.545334764924219
```

- **Method:** A closed formula from the beam-column equation for pinned ends.

### `amplificationEndMoments`

- **In plain words:** Tells you by how much a compression force makes the bending of a column grow, when moments act at the two ends.
- **Call:** `m.f64.amplificationEndMoments(p, beta)`. It returns a `number`. `m.f32.amplificationEndMoments` takes the same inputs. It rounds them to `f32` and calculates in `f32`.
- **Inputs:** all are JavaScript `number` values.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `number` | no unit | compression force over the Euler force (no unit) | Finite, 0 or more, and below 1. |
| `beta` | `number` | no unit | ratio of the two end moments (no unit) | Finite, from -1 to 1. |

- **Result:** The factor by which the bending grows (no unit). The type is `number`.
- **Errors:** the call throws `StabilityError` when `p` is below 0, is 1 or more, or is not finite; `beta` is outside -1 to 1 or not finite; or the result is too large. `e.code` is `invalid_input` or `not_finite`. `e.input` names the input in error. Correct that input.
- **Example:** `m` is the loaded module (see Quick start).

```js
console.log(m.f64.amplificationEndMoments(0.4, 0.5));
```

Prints:

```text
1.4061597770848517
```

- **Method:** A closed formula from the beam-column equation for pinned ends.

## Uncertainty

The [guide on numbers with an uncertainty](https://github.com/ricemath/ricemath-stability/blob/main/docs/guide/numbers-with-an-uncertainty.md) shows the plain call and the uncertain call side by side. The plain call does not change.

The plain call above is unchanged. Each function also accepts a `{ value, stdDev }` record in place of a
number, in the original argument order. The two calls below are side by side: the plain call returns a
number, the call with a record returns the nominal value, the standard deviation and the gradient.

```js
import { load } from '@ricemath/stability';

const m = await load();
const plain = m.f64.eulerLoad(200000, 1e6, 3000);
const r = m.f64.eulerLoad({ value: 200000, stdDev: 2000 }, { value: 1e6, stdDev: 2e4 }, 3000);
console.log(plain);
console.log(r.value, r.stdDev);
const [gE, gI] = r.gradient;
console.log(Math.abs(gE * 2000 + gI * 2e4));
```

Prints:

```text
219324.54224643015
219324.54224643015 4904.245855970423
6579.736267392905
```

- **Plain calls are unchanged.** A call with only numbers has the same signature, result and errors as before.
- **Inputs are independent.** The standard deviation `r.stdDev` treats every input as independent of the others.
- **Correlated inputs.** `r.gradient` holds the partial derivative of the result for each input, in argument
  order. For inputs with a known correlation, combine it with the standard deviations yourself. In the
  example, `E` and `I` are fully correlated, so the deviation is `|gE * sE + gI * sI|`, printed last.
- **Warnings.** A nominal input whose two-standard-deviation interval leaves its range still gives a result.
  `r.warnings` lists `{ type: 'near_limit', input }` and the call also writes it with `console.warn`.
- **Two outputs.** A function with two results returns two records; a record is `null` when that output has a
  jump across a formula seam, and `r.unavailable` gives the reason. A call with no available output throws.
- **Errors.** A negative, infinite or NaN `stdDev` throws a `StabilityError` with input `std_dev`. A RiceMath
  `Uncertain` object is rejected, because converting it would lose its correlations.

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
| `INVALID_INPUT` | 1 | An input is not permitted. Correct the input that `e.input` names. |
| `NOT_FINITE` | 2 | A value is not finite. |
| `NOT_CONVERGED` | 3 | The calculation did not converge. |
| `BAD_CALL` | 100 | Wrong argument count, unknown function or too many values. |

The `status` of a calculation error also holds the position of the input.
Compare `status & 255` with `INVALID_INPUT`, `NOT_FINITE` or `NOT_CONVERGED`.
A panic in the module appears as a `WebAssembly.RuntimeError`.

## Number types

Plain calls on `m.f64` use JavaScript `number` values. Calls on `m.f32` round
inputs and calculate in single precision. Both return JavaScript numbers.
The same members also have `F32` and `Ratio` endings on either object.

`F32` takes numbers, applies `Math.fround` to each input, and evaluates in
single precision. Each output is a single-precision number. Inputs or results
that overflow single precision throw `StabilityError`.

```js
console.log(m.f64.amplificationUniformLoadF32(0));
```

Prints:

```text
1
```

`Ratio` accepts a `bigint` integer or a `{ num, den }` record with bigint parts
for each input. These forms can be mixed in one call. Each part must fit a signed
64-bit integer, and a denominator must be nonzero. A whole number that cannot be
represented exactly as a JavaScript number throws `StabilityError`, including
`9007199254740993n` (2^53 + 1). A nonintegral ratio is rounded once to double
precision before the plain double-precision calculation. Ratio calls on `m.f32`
also evaluate in double precision. All current ratio results are numbers or
frozen pairs of numbers; none of the current registry entries has an exact
ratio result. The declarations export `Ratio` and `RatioInput` types.

```js
console.log(m.f64.amplificationEndMomentsRatio(0n, { num: -1n, den: 1n }));
```

Prints:

```text
1
```

The array functions `euler_load_batch`, `euler_stress_batch` and
`euler_slenderness_batch` have no JavaScript forms: this binding has no batch
input or caller-owned output buffer interface. `batch_kernel` and
`batch_force_scalar` have no real-number forms in the registry and are not
exported by this binding. Every scalar-input function in this package has both
forms, including functions that return a pair.

Use one consistent unit system and give angles in radians. The results are
elastic mechanics values. Use one module instance for each thread.

## Accuracy

The results come from the Rust crate. The project compared them with mpmath, a library for numbers with many
digits (60 digits here). It also compared them with numpy and scipy on many rows.
The report has 656 rows for `f64` and 655 rows for `f32`.
The largest error is 4709 for `f64` and 4991 for `f32`.
Each error is in units of `eps * scale`. `eps` is the smallest step of the number type.
`scale` is a size that fits the case.
Near a critical load, a small change of an input can cause a large change of the result.
The report is evidence for the tested cases. It is not a guarantee for all inputs.
The JavaScript results have the same bits as the native Rust results on the recorded cases.
The full report is [docs/validation-report.json](https://github.com/ricemath/ricemath-stability/blob/main/docs/validation-report.json).

The batch functions are in the Rust library only.

Not in this language: euler_load_batch, euler_stress_batch, euler_slenderness_batch, batch_kernel, batch_force_scalar

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-stability/blob/main/CHANGELOG.md).

- **0.1.1 (2026-12-12):** first JavaScript and TypeScript release, `@ricemath/stability` on npm. It uses a WebAssembly module and has every function for `f64` and `f32`.
- 0.1.0 (2026-12-08): Rust only. There was no JavaScript release.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-stability/issues).

## Technical notes

The JavaScript wrapper computes nothing. Every number comes from the packaged module `stability.wasm`.
Read the ABI, the wrapper and the rules in [docs/wasm.md](https://github.com/ricemath/ricemath-stability/blob/main/docs/wasm.md).
Licence: MIT OR Apache-2.0, at your option. See the files `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE` in the package.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-stability/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-stability/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
