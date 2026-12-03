# WebAssembly module and JavaScript wrapper

The workspace member `wasm/` (crate `ricemath-stability-wasm`, not published) builds a WebAssembly
module with a plain C ABI. It has no import and no wasm-bindgen. It uses the error codes and the detail
record of the C library (`capi/`, see `docs/c-api.md`).

## Status

| Part | Content | State |
| --- | --- | --- |
| 1 | Module `wasm/`: ABI and the calls of 40 functions, this document | done |
| 2 | JavaScript wrapper | not written |
| 3 | Gate step: types check and fixture replay | not written |
| 4 | Document and example | not written |

## Module ABI

Build: `cargo build --offline --locked --release --target wasm32-unknown-unknown -p ricemath-stability-wasm`.
All addresses are `u32` offsets in the module memory. All argument and result values are f64.

### Exports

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

### Call order

1. `args(count)`, then write `count` f64 values at the address (little endian). Read the address again
   after every call to `args`: the memory can grow.
2. `call(function)` or `call_f32(function)`.
3. Read the status. When it is 0, read `result_len` f64 values at `result_ptr`. Otherwise read the
   detail record at `error_ptr`.

### Record layout

The detail record is `RmStabilityErrorDetail` of `capi/` (`repr(C)`): `code` i32, `set` u32,
`expected` u64, `found` u64, `index` u64, `expected_value` f64, `found_value` f64, `field` 32 bytes,
`reason` 128 bytes (zero ended UTF-8). For status 100 only `code` and `reason` are set.

### Status codes

0 is success. A core error gives the C code `kind + 256 * (k + 1)` (`k` the position of the input in the
argument list; kinds: 1 invalid input, 2 not finite, 3 not converged). 100
(`RM_STABILITY_WASM_BAD_CALL`, name `bad_call`) is a wrong argument count, an unknown function number or
a list above 16777216 values; the result list is empty.

### Function numbers

A pair result gives two values in order. The other functions give one value.

| No | Function | Arguments | Result |
| --- | --- | --- | --- |
| 0 | `euler_load` | e, i, l_eff | 1 |
| 1 | `stepped_column_factor` | e, i1, l1, n1, i2, l2, n2 | 1 |
| 2 | `euler_load_foundation` | e, i, l, k_f | 2 |
| 3 | `euler_stress` | e, slenderness | 1 |
| 4 | `euler_slenderness` | e, stress | 1 |
| 5 | `secant_max_stress` | sigma, e, slenderness, ecc | 1 |
| 6 | `secant_yield_stress` | yield_stress, e, slenderness, ecc | 1 |
| 7 | `secant_max_stress_unequal` | sigma, e, slenderness, ecc_a, ecc_b | 1 |
| 8 | `secant_yield_stress_unequal` | yield_stress, e, slenderness, ecc_a, ecc_b | 1 |
| 9 | `k_braced` | ga, gb | 1 |
| 10 | `k_sway` | ga, gb | 1 |
| 11 | `g_for_k_braced` | k, gb | 1 |
| 12 | `g_for_k_sway` | k, gb | 1 |
| 13 | `stability_functions` | p | 2 |
| 14 | `amplification_uniform_load` | p | 1 |
| 15 | `amplification_point_load` | p | 1 |
| 16 | `amplification_end_moments` | p, beta | 1 |
| 17 | `amplification_fixed_uniform_end` | p | 1 |
| 18 | `amplification_fixed_uniform_mid` | p | 1 |
| 19 | `amplification_fixed_point_load` | p | 1 |
| 20 | `deflection_amplification_uniform_load` | p | 1 |
| 21 | `deflection_amplification_point_load` | p | 1 |
| 22 | `deflection_amplification_fixed_uniform_load` | p | 1 |
| 23 | `deflection_amplification_fixed_point_load` | p | 1 |
| 24 | `johnson_transition` | yield_stress, e | 1 |
| 25 | `johnson_stress` | yield_stress, e, slenderness | 1 |
| 26 | `rankine_stress` | yield_stress, e, slenderness | 1 |
| 27 | `tangent_modulus` | e, sigma_02, n, sigma | 1 |
| 28 | `tangent_modulus_stress` | e, sigma_02, n, slenderness | 1 |
| 29 | `ltb_moment` | e, g, iy, j, cw, l, k, kw | 1 |
| 30 | `ltb_length` | e, g, iy, j, cw, m | 1 |
| 31 | `ltb_moment_monosymmetric` | e, g, iy, j, cw, beta_x, l | 1 |
| 32 | `plate_k_compression` | alpha | 2 |
| 33 | `plate_k_biaxial` | alpha, phi | 2 |
| 34 | `plate_critical_stress` | k, e, nu, t, b | 1 |
| 35 | `plate_k_compression_clamped` | alpha | 2 |
| 36 | `plate_k_compression_free_edge` | alpha, nu | 1 |
| 37 | `torsional_load` | e, g, j, cw, l_z, r0 | 1 |
| 38 | `flexural_torsional_symmetric` | py, pz, h | 1 |
| 39 | `flexural_torsional_load` | px, py, pz, x0, y0, r0 | 1 |
