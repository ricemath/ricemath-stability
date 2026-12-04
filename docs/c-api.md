# C library

`capi/` is a thin C layer over the Rust crate: it has no formula of its own.
Each successful result has the bits of the Rust result in the same precision.
Results are elastic values of mechanics, not design strengths.
The library is not published. The core Rust crate has no unsafe code;
`capi/` uses `unsafe` only at the C boundary.

## Build and link

Run commands from the repository root. Build the static and shared libraries:

```sh
cargo build --release -p ricemath-stability-capi
```

On Linux, compile and link a C99 program with the static library:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_stability_capi.a -ldl -lpthread -lm -o prog
./prog
```

Or link the shared library and give its directory to the runtime loader:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_stability_capi -lm -o prog
LD_LIBRARY_PATH=target/release ./prog
```

For a no_std static library, with the target installed:

```sh
cargo rustc --release -p ricemath-stability-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf
```

The archive is `target/thumbv7em-none-eabihf/release/libricemath_stability_capi.a`.
It holds a panic handler, so firmware links one Rust static library only.

Include `ricemath_stability.h`. The header at
[`capi/include/ricemath_stability.h`](../capi/include/ricemath_stability.h)
is generated, and the gate checks it:

```sh
python3 -I tools/gen_capi.py
```

## Names, arguments and units

The name is `rm_stability_<function>` for f64 (`double`), with `_f32` appended
for f32 (`float`). Arguments are the Rust function's arguments in their order
and with their names, then `out` (or `out_k` and `out_m` for plate coefficients),
then `detail`.

Every calculation returns an `int32_t` status code. Results go through output
pointers of the selected precision; plate `m` is also a floating-point value.
Use one consistent unit system for every argument; angles are in radians.
The Rust [function index](../README.md#find-a-function) gives input units and domains.

The tables list all 40 functions by Rust module. Apply the naming rule above;
arguments shown here precede the output pointers and `detail`.

| Module | Function | Arguments | Result |
|---|---|---|---|
| `euler` | `euler_load` | `e, i, l_eff` | Critical load |
| `euler` | `euler_stress` | `e, slenderness` | Critical stress |
| `euler` | `euler_slenderness` | `e, stress` | Slenderness |
| `secant` | `secant_max_stress` | `sigma, e, slenderness, ecc` | Maximum stress |
| `secant` | `secant_yield_stress` | `yield_stress, e, slenderness, ecc` | Mean stress at first yield |
| `johnson` | `johnson_transition` | `yield_stress, e` | Transition slenderness |
| `johnson` | `johnson_stress` | `yield_stress, e, slenderness` | Critical stress |
| `johnson` | `rankine_stress` | `yield_stress, e, slenderness` | Critical stress |
| `alignment` | `k_braced` | `ga, gb` | Effective length factor |
| `alignment` | `k_sway` | `ga, gb` | Effective length factor |
| `torsional` | `torsional_load` | `e, g, j, cw, l_z, r0` | Critical load |
| `torsional` | `flexural_torsional_symmetric` | `py, pz, h` | Smaller coupled load |
| `torsional` | `flexural_torsional_load` | `px, py, pz, x0, y0, r0` | Smallest coupled load |
| `ltb` | `ltb_moment` | `e, g, iy, j, cw, l, k, kw` | Critical moment |
| `ltb` | `ltb_length` | `e, g, iy, j, cw, m` | Critical span |
| `plate` | `plate_k_compression` | `alpha` | Coefficient `k`, half-wave count `m` |
| `plate` | `plate_k_biaxial` | `alpha, phi` | Coefficient `k`, half-wave count `m` |
| `plate` | `plate_critical_stress` | `k, e, nu, t, b` | Critical stress |
| `beamcolumn` | `amplification_uniform_load` | `p` | Moment amplification |
| `beamcolumn` | `amplification_point_load` | `p` | Moment amplification |
| `beamcolumn` | `amplification_end_moments` | `p, beta` | Moment amplification |

## Status codes and output pointers

Code `0` means success (`RM_STABILITY_OK`). Otherwise the code is
`kind + 256 * (position + 1)`, where `position` is the zero-based C argument
position. When no argument is named, the code is the kind alone.
For a code that names an argument, `code / 256 - 1` recovers its position.

| Kind | Name | Meaning |
|---|---|---|
| 1 | `invalid_input` | Nonfinite or out-of-domain input |
| 2 | `not_finite` | Result is not finite in the selected precision |
| 3 | `not_converged` | Root search did not converge |
| 4 | `null_pointer` | Required output pointer is null |
| 5 | `panic` | Internal panic caught with `std` |
| 6 | `unknown_error` | Unrecognized Rust error variant |

`rm_stability_error_kind(code)` extracts the kind.
`rm_stability_error_kind_name(code)` returns its name (`ok` for zero,
`unknown` for an unrecognized kind). `rm_stability_version()` returns the
library version. These three functions have no `detail` argument.
Returned strings are static, NUL-terminated and must not be freed.

Outputs are written only on success, after all output pointers have been checked
and the Rust call has succeeded. On any error, output values remain unchanged,
including both outputs of a plate coefficient call. Output pointers must be
aligned and writable for one value of the selected precision.
For each pointer except `detail`, null returns code
`4 + 256 * (position + 1)`. Pointer checks precede the core input checks.
The caller must supply valid non-null pointers; the library cannot validate
arbitrary addresses or detect overlapping storage.

With `std`, the boundary catches an unwinding panic and returns kind 5.
The no_std firmware panic handler loops; it cannot return a panic code.
Calls have no shared state and may run on any thread at the same time.

## Error details

The last argument is an optional caller-owned `rm_stability_error_detail *`.
Pass `NULL` when details are not needed. Otherwise provide aligned, writable
storage for one struct, with no overlap with another argument. Use one struct
for each call in progress, including concurrent calls. No error state is kept
between calls. The complete detail is written once after panic handling;
on success every field is zero, including the text arrays.

The struct occupies 208 bytes, with the following byte offsets:

| Member | C type | Offset |
|---|---|---|
| `code` | `int32_t` | 0 |
| `set` | `uint32_t` | 4 |
| `expected` | `uint64_t` | 8 |
| `found` | `uint64_t` | 16 |
| `index` | `uint64_t` | 24 |
| `expected_value` | `double` | 32 |
| `found_value` | `double` | 40 |
| `field` | `char[32]` | 48 |
| `reason` | `char[128]` | 80 |

`code` equals the return code. Bits of `set` mark valid numeric fields;
unused numeric fields are zero:

| Bit macro | Value | Valid member |
|---|---|---|
| `RM_STABILITY_DETAIL_EXPECTED` | 1 | `expected` |
| `RM_STABILITY_DETAIL_FOUND` | 2 | `found` |
| `RM_STABILITY_DETAIL_INDEX` | 4 | `index` |
| `RM_STABILITY_DETAIL_EXPECTED_VALUE` | 8 | `expected_value` |
| `RM_STABILITY_DETAIL_FOUND_VALUE` | 16 | `found_value` |

`field` is the core input name; the code gives the C argument position.
For `InvalidInput`, `reason` contains the core reason. For `NotConverged`,
`found` holds `steps`, with `RM_STABILITY_DETAIL_FOUND` set.
For `NotFinite`, both text arrays are empty. A null output identifies its
output argument in `field` and gives the null-pointer reason in `reason`.
Text is UTF-8, NUL-terminated and padded with zeros. The f32 and f64 functions
use the same detail layout; the two value members are always `double`.

## Example

[`capi/examples/example.c`](../capi/examples/example.c) prints five f64 results,
one f32 result and an invalid-input code with its kind, name, position and field.
The gate builds it with both libraries and compares both outputs to this block.
To build and run the static example:

```sh
cc -std=c99 -I capi/include capi/examples/example.c target/release/libricemath_stability_capi.a -ldl -lpthread -lm -o target/capi/example
./target/capi/example
```

<!-- expected output of capi/examples/example.c -->
```text
euler_load: 219324.54224643
secant_yield_stress: 132.296524278488
plate_k_compression: k=4.34027777777778 m=2
k_sway: 1.31727510262891
ltb_moment: 25622103.3897142
euler_load_f32: 219325
error: code=257 kind=1 name=invalid_input position=0 field=e
```

Additional elastic mechanics exports (the same naming rule and `detail` argument apply):

| Function | Inputs in order | Result |
|---|---|---|
| `stepped_column_factor` | `e, i1, l1, n1, i2, l2, n2` | scalar |
| `euler_load_foundation` | `e, i, l, k_f` | pair |
| `secant_max_stress_unequal` | `sigma, e, slenderness, ecc_a, ecc_b` | scalar |
| `secant_yield_stress_unequal` | `yield_stress, e, slenderness, ecc_a, ecc_b` | scalar |
| `g_for_k_braced` | `k, gb` | scalar |
| `g_for_k_sway` | `k, gb` | scalar |
| `stability_functions` | `p` | pair |
| `amplification_fixed_uniform_end` | `p` | scalar |
| `amplification_fixed_uniform_mid` | `p` | scalar |
| `amplification_fixed_point_load` | `p` | scalar |
| `deflection_amplification_uniform_load` | `p` | scalar |
| `deflection_amplification_point_load` | `p` | scalar |
| `deflection_amplification_fixed_uniform_load` | `p` | scalar |
| `deflection_amplification_fixed_point_load` | `p` | scalar |
| `tangent_modulus` | `e, sigma_02, n, sigma` | scalar |
| `tangent_modulus_stress` | `e, sigma_02, n, slenderness` | scalar |
| `ltb_moment_monosymmetric` | `e, g, iy, j, cw, beta_x, l` | scalar |
| `plate_k_compression_clamped` | `alpha` | pair |
| `plate_k_compression_free_edge` | `alpha, nu` | scalar |
