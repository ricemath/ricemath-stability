# WebAssembly module and JavaScript wrapper

The workspace member `wasm/` (crate `ricemath-stability-wasm`, not published) builds a WebAssembly
module with a plain C ABI. It has no import and no wasm-bindgen. It uses the error codes and the detail
record of the C library (`capi/`, see `docs/c-api.md`).

## Status

| Part | Content | State |
| --- | --- | --- |
| 1 | Module `wasm/`: ABI and the calls of 40 functions, this document | done |
| 2 | JavaScript wrapper | done |
| 3 | Gate step: types check and fixture replay | not written |
| 4 | Document and example | not written |

## Module ABI

Build: `cargo build --offline --locked --release --target wasm32-unknown-unknown -p ricemath-stability-wasm`.
All addresses are `u32` offsets in the module memory. All argument and result values are f64.

Exports:

| Export | Meaning |
| --- | --- |
| `rm_stability_wasm_args(count) -> u32` | Size the argument list to `count` values (zero filled); the address, or 0 when `count` is above 16777216. |
| `rm_stability_wasm_call(function) -> i32` | Call in f64; the status. |
| `rm_stability_wasm_call_f32(function) -> i32` | Round each argument to f32, call in f32, widen each result to f64; the status. |
| `rm_stability_wasm_result_ptr() -> u32` | Address of the result list. |
| `rm_stability_wasm_result_len() -> u32` | Number of result values (0 after an error). |
| `rm_stability_wasm_error_ptr() -> u32` | Address of the detail record of the last call. |
| `rm_stability_wasm_function_count() -> u32` | Number of functions (40). |
| `rm_stability_wasm_function_name(function) -> u32` | Address of a zero-ended name; 0 for an unknown number. |
| `rm_stability_wasm_status_name(status) -> u32` | Address of a zero-ended status name. |
| `rm_stability_wasm_version() -> u32` | Address of the version string. |

Call order:
1. `args(count)`, then write `count` f64 values at the address (little endian). Read the address again
   after every call to `args`: the memory can grow.
2. `call(function)` or `call_f32(function)`.
3. Read the status. When it is 0, read `result_len` f64 values at `result_ptr`. Otherwise read the
   detail record at `error_ptr`.

Record layout: the detail record is `RmStabilityErrorDetail` of `capi/` (`repr(C)`): `code` i32, `set` u32,
`expected` u64, `found` u64, `index` u64, `expected_value` f64, `found_value` f64, `field` 32 bytes,
`reason` 128 bytes (zero ended UTF-8). For status 100 only `code` and `reason` are set.

Status codes: 0 is success. A core error gives the C code `kind + 256 * (k + 1)` (`k` the position of the input in the
argument list; kinds: 1 invalid input, 2 not finite, 3 not converged). 100
(`RM_STABILITY_WASM_BAD_CALL`, name `bad_call`) is a wrong argument count, an unknown function number or
a list above 16777216 values; the result list is empty.

Function numbers. Format: `number name(arguments)`. One result value, except `[2]` (a pair: two values, in order).
Slice arguments are the rest of the list.

| Module | Functions |
| --- | --- |
| euler | 0 `euler_load(e, i, l_eff)`; 1 `stepped_column_factor(e, i1, l1, n1, i2, l2, n2)`; 2 `euler_load_foundation(e, i, l, k_f)` [2]; 3 `euler_stress(e, slenderness)`; 4 `euler_slenderness(e, stress)` |
| secant | 5 `secant_max_stress(sigma, e, slenderness, ecc)`; 6 `secant_yield_stress(yield_stress, e, slenderness, ecc)`; 7 `secant_max_stress_unequal(sigma, e, slenderness, ecc_a, ecc_b)`; 8 `secant_yield_stress_unequal(yield_stress, e, slenderness, ecc_a, ecc_b)` |
| alignment | 9 `k_braced(ga, gb)`; 10 `k_sway(ga, gb)`; 11 `g_for_k_braced(k, gb)`; 12 `g_for_k_sway(k, gb)`; 13 `stability_functions(p)` [2] |
| beamcolumn | 14 `amplification_uniform_load(p)`; 15 `amplification_point_load(p)`; 16 `amplification_end_moments(p, beta)`; 17 `amplification_fixed_uniform_end(p)`; 18 `amplification_fixed_uniform_mid(p)`; 19 `amplification_fixed_point_load(p)`; 20 `deflection_amplification_uniform_load(p)`; 21 `deflection_amplification_point_load(p)`; 22 `deflection_amplification_fixed_uniform_load(p)`; 23 `deflection_amplification_fixed_point_load(p)` |
| johnson | 24 `johnson_transition(yield_stress, e)`; 25 `johnson_stress(yield_stress, e, slenderness)`; 26 `rankine_stress(yield_stress, e, slenderness)`; 27 `tangent_modulus(e, sigma_02, n, sigma)`; 28 `tangent_modulus_stress(e, sigma_02, n, slenderness)` |
| ltb | 29 `ltb_moment(e, g, iy, j, cw, l, k, kw)`; 30 `ltb_length(e, g, iy, j, cw, m)`; 31 `ltb_moment_monosymmetric(e, g, iy, j, cw, beta_x, l)` |
| plate | 32 `plate_k_compression(alpha)` [2]; 33 `plate_k_biaxial(alpha, phi)` [2]; 34 `plate_critical_stress(k, e, nu, t, b)`; 35 `plate_k_compression_clamped(alpha)` [2]; 36 `plate_k_compression_free_edge(alpha, nu)` |
| torsional | 37 `torsional_load(e, g, j, cw, l_z, r0)`; 38 `flexural_torsional_symmetric(py, pz, h)`; 39 `flexural_torsional_load(px, py, pz, x0, y0, r0)` |

## JavaScript wrapper

`wasm/js/stability.js` is an ES module for Node 22 and browsers (JSDoc types, no import, no network).
`wasm/js/stability.d.ts` holds the declarations; `wasm/js/package.json` names it `@ricemath/stability`
(private). The wrapper computes nothing: every number comes from the module.

Exports:
- `STATUS`: frozen object, `OK` 0, `INVALID_INPUT` 1, `NOT_FINITE` 2, `NOT_CONVERGED` 3, `BAD_CALL` 100.
- `StabilityError extends Error`: `status` (C code or 100), `code` (kind name), `input` (the `field` of the
  detail record), `reason`, and `detail` (`set`, `expected`, `found`, `index`, `expectedValue`, `foundValue`).
- `load(source)`: `source` is an `ArrayBuffer`, a typed array or a `WebAssembly.Module`. It returns a promise of
  exactly `version`, `exports`, `functionNames`, `f64` and `f32`. A function number is the position of its name in
  `functionNames`; the wrapper has no table of numbers.

Each precision object (`f64`, `f32`) has `call(name, args)` and one camelCase member per function, made from one
table (member, function name, argument names). The views of the memory are made again after each call of the
module, because the memory can grow. An unknown name throws status 100 and makes no call. A wrong argument
count gives status 100 from the module. A function of the pair kind (marked [2] above) gives a frozen array of
two numbers; the others give a number.

| Member | Function | Member | Function |
| --- | --- | --- | --- |
| `eulerLoad` | `euler_load` | `johnsonStress` | `johnson_stress` |
| `steppedColumnFactor` | `stepped_column_factor` | `rankineStress` | `rankine_stress` |
| `eulerLoadFoundation` | `euler_load_foundation` | `tangentModulus` | `tangent_modulus` |
| `eulerStress` | `euler_stress` | `tangentModulusStress` | `tangent_modulus_stress` |
| `eulerSlenderness` | `euler_slenderness` | `ltbMoment` | `ltb_moment` |
| `secantMaxStress` | `secant_max_stress` | `ltbLength` | `ltb_length` |
| `secantYieldStress` | `secant_yield_stress` | `ltbMomentMonosymmetric` | `ltb_moment_monosymmetric` |
| `secantMaxStressUnequal` | `secant_max_stress_unequal` | `plateKCompression` | `plate_k_compression` |
| `secantYieldStressUnequal` | `secant_yield_stress_unequal` | `plateKBiaxial` | `plate_k_biaxial` |
| `kBraced` | `k_braced` | `plateCriticalStress` | `plate_critical_stress` |
| `kSway` | `k_sway` | `plateKCompressionClamped` | `plate_k_compression_clamped` |
| `gForKBraced` | `g_for_k_braced` | `plateKCompressionFreeEdge` | `plate_k_compression_free_edge` |
| `gForKSway` | `g_for_k_sway` | `torsionalLoad` | `torsional_load` |
| `stabilityFunctions` | `stability_functions` | `flexuralTorsionalSymmetric` | `flexural_torsional_symmetric` |
| `amplificationUniformLoad` | `amplification_uniform_load` | `flexuralTorsionalLoad` | `flexural_torsional_load` |
| `amplificationPointLoad` | `amplification_point_load` | `johnsonTransition` | `johnson_transition` |
| `amplificationEndMoments` | `amplification_end_moments` | | |
| `amplificationFixedUniformEnd` | `amplification_fixed_uniform_end` | | |
| `amplificationFixedUniformMid` | `amplification_fixed_uniform_mid` | | |
| `amplificationFixedPointLoad` | `amplification_fixed_point_load` | | |
| `deflectionAmplificationUniformLoad` | `deflection_amplification_uniform_load` | | |
| `deflectionAmplificationPointLoad` | `deflection_amplification_point_load` | | |
| `deflectionAmplificationFixedUniformLoad` | `deflection_amplification_fixed_uniform_load` | | |
| `deflectionAmplificationFixedPointLoad` | `deflection_amplification_fixed_point_load` | | |

The arguments of a member are the numbers of the function in the order of the list above.

```js
import { readFile } from 'node:fs/promises';
import { load, StabilityError } from './wasm/js/stability.js';

const m = await load(await readFile('ricemath_stability_wasm.wasm'));
console.log(m.f64.eulerLoad(200e9, 8e-6, 3.0));
try {
  m.f64.eulerLoad(-1, 8e-6, 3.0);
} catch (e) {
  if (e instanceof StabilityError) console.log(e.code, e.input, e.status);
}
```


## Tests and proof of equal bits

Given Node and the `wasm32-unknown-unknown` target, `tools/gate.sh` builds the release
module, copies it to `target/wasm/`, and runs `wasm/tests/check-types.mjs`. This checks
all JavaScript value exports against the declarations, the 40 named methods against
`Functions` (and `call` against `Precision`), and the private, dependency-free package.

The native example `wasm/examples/fixture_results.rs` includes the 22 fixture files
and calls the same numbered interface for every row in f64 and f32. It rejects a
wrong error kind or input field and every `BadCall`. Each tab-separated `R` record
contains precision, function number, case, argument bits, result bits, status and
input field (`-` when absent). Each number uses 16 hexadecimal digits for its f64
representation, including widened f32 results. The final record is `END <count>`.
This format is also available to the Python and Perl binding replays.

`wasm/tests/replay.mjs` checks that the module has no imports, loads it through
`load`, and compares all 3,119 rows with native results: exact bits (including NaN),
status and input field. It requires rows for every function in both precisions,
checks the final count, prints at most 20 differences, and compares `eulerLoad`,
`plateKCompression` and `gForKSway` with `call` in both precisions. These scripts
fail on a missing declaration or a changed WebAssembly call. The gate prints
`types check:` and `wasm replay:` on success. When Node or the target is absent,
it prints `SKIPPED:` and continues with the remaining checks.
