# ricemath-stability C library, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-stability/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-stability/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-stability/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-stability/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-stability/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-stability/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-stability/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-stability/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-stability/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-stability/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-stability/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-stability/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-stability/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-stability/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-stability/blob/main/docs/excel-xll.md) | [PHP](https://github.com/ricemath/ricemath-stability/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-stability/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-stability/blob/main/vb/README.md)

ricemath-stability is a library of small calculations for slim parts that can bend, twist or buckle. Buckling means that a part under push suddenly bends away, even when the material is still strong. A thin ruler that you push on its ends does this. Engineers who design columns, beams, steel frames and thin plates need these numbers. So do students and people who write tools for them. You give the library sizes, material values and loads, and it gives back a force, a stress or a length. For example, you give the stiffness of a steel column and its length, and `euler_load` tells you the force at which the column starts to bend sideways. The library has no design rules and no safety factors: it gives the pure physical values.

## Install

Install the `ricemath-stability-capi` package for your platform from the project release archives.
If the registry does not have this version, build it from the source. Run the commands from the
repository root. You need a Rust toolchain and a C compiler.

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

The shared library names itself: on Linux its SONAME is `lib<name>.so`, and on macOS its install name is `@rpath/lib<name>.dylib`. A program finds it through an rpath or a standard folder, not through the build folder.

- The header is [`capi/include/ricemath_stability.h`](https://github.com/ricemath/ricemath-stability/blob/main/capi/include/ricemath_stability.h). It is C99. It also works in C++.
- Import line: `#include "ricemath_stability.h"`.
- The platforms are Linux (shown here) and other systems that Rust and a C99 compiler support.

## Prebuilt archives

Get the archives from [GitHub Releases](https://github.com/ricemath/ricemath-stability/releases).
The file name is `ricemath-stability-capi-<version>-<target>.tar.gz`.
On Windows, the file name is `ricemath-stability-capi-<version>-<target>.zip`.

| Archive name ends with | System | Level | Format |
| --- | --- | --- | --- |
| `x86_64-unknown-linux-gnu` (normal, recommended) | Linux, x86-64 | baseline | `.tar.gz` |
| `aarch64-unknown-linux-gnu` | Linux, ARM64 | baseline | `.tar.gz` |
| `x86_64-apple-darwin` | macOS, Intel | baseline | `.tar.gz` |
| `aarch64-apple-darwin` | macOS, Apple silicon | baseline | `.tar.gz` |
| `x86_64-pc-windows-msvc` (normal, recommended) | Windows, x86-64, MSVC | baseline | `.zip` |
| `aarch64-pc-windows-msvc` | Windows, ARM64, MSVC | baseline | `.zip` |
| `x86_64-unknown-linux-gnu-x86-64-v3` | Linux, x86-64 | x86-64-v3 | `.tar.gz` |
| `x86_64-unknown-linux-gnu-x86-64-v4` | Linux, x86-64 | x86-64-v4 | `.tar.gz` |
| `x86_64-pc-windows-msvc-x86-64-v3` | Windows, x86-64, MSVC | x86-64-v3 | `.zip` |
| `x86_64-pc-windows-msvc-x86-64-v4` | Windows, x86-64, MSVC | x86-64-v4 | `.zip` |

Use the normal archive of your system. It is built for the baseline processor and runs everywhere.
The level archives are named `ricemath-stability-capi-<version>-<target>-<level>`.
They are built for a fixed processor level, with fused multiply-add turned off, so the results have the same bits as the normal archive.
A program stops on a processor below the level of its archive.
On Linux, run `/lib64/ld-linux-x86-64.so.2 --help` and read the list of supported levels near the end.
The release text says when a level archive was built and not run on its test runner.

Each archive has one folder named `ricemath-stability-capi-<version>-<target>`.
It contains `include/ricemath_stability.h` and the libraries in `lib/`.
It also contains `LICENSE-MIT`, `LICENSE-APACHE`, and `NOTICE`.
Linux has `.so` and `.a` libraries.
macOS has `.dylib` and `.a` libraries.
Windows has a `.dll`, its `.dll.lib` import library, and a `.lib` static library.
The Linux builds use Ubuntu 24.04 with glibc.
Use a system with compatible system libraries.
Use the MSVC tools for the Windows libraries.

Download all ten archives and `SHA256SUMS.txt` from the same release.
Put the files in one directory.
Run this command in that directory before you extract an archive:

```sh
sha256sum -c SHA256SUMS.txt
```

Check that each file has an `OK` result.
Then extract the archive for your target.
Use its `include/` and `lib/` paths when you compile and link your program.

The workflow builds archives on `v*` and `c-v*` tag pushes.
The tag version must match the C crate and core crate versions.
A manual workflow run builds test artifacts only.
It does not create or update a release.

## Quick start

This program gets a result. Build it as the commands above show.

```c
#include "ricemath_stability.h"
#include <stdio.h>

int main(void)
{
    double out = 0;
    int32_t code = rm_stability_euler_load(200000, 1e6, 3000, &out, NULL);
    if (code != 0) { return 1; }
    (void)printf("euler_load: %.15g\n", out);
    return 0;
}
```

Prints:

```text
euler_load: 219324.54224643
```

This program gives an error. The input `e` is below 0.

```c
#include "ricemath_stability.h"
#include <stdio.h>

int main(void)
{
    double out = 0;
    rm_stability_error_detail detail;
    int32_t code = rm_stability_euler_load(-1, 1e6, 3000, &out, &detail);
    (void)printf("code=%d name=%s field=%s\n", (int)code, rm_stability_error_kind_name(code), detail.field);
    return 0;
}
```

Prints:

```text
code=257 name=invalid_input field=e
```

The file [`capi/examples/example.c`](https://github.com/ricemath/ricemath-stability/blob/main/capi/examples/example.c) prints five `f64` results,
one `f32` result and an invalid-input code with its kind, name, position and field.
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

## Functions

The name is `rm_stability_<function>` for `f64` (`double`), with `_f32` appended for `f32` (`float`).
Every function returns an `int32_t` status code. Results go through output pointers of the selected precision.
A plate coefficient call has two outputs, `out_k` and `out_m`. `m` is also a floating-point value.
Use one consistent unit system for every input. Give angles in radians.
Each section below shows the `f64` form. The `f32` form has the same inputs in `float`.

| Function | Result |
| --- | --- |
| [`euler_load`](#euler_load) | The critical force, in the force unit that fits `e` and the lengths |
| [`euler_stress`](#euler_stress) | The critical stress, in the unit of `e` |
| [`euler_slenderness`](#euler_slenderness) | The slenderness (no unit) |
| [`secant_max_stress`](#secant_max_stress) | The largest stress, in the unit of `sigma` |
| [`secant_yield_stress`](#secant_yield_stress) | The average stress at first yield, in the unit of `yield_stress` |
| [`johnson_transition`](#johnson_transition) | The transition slenderness (no unit) |
| [`johnson_stress`](#johnson_stress) | The stress, in the unit of `yield_stress` |
| [`rankine_stress`](#rankine_stress) | The stress, in the unit of `yield_stress` |
| [`k_braced`](#k_braced) | The effective length factor K (no unit) |
| [`k_sway`](#k_sway) | The effective length factor K (no unit), above 1 |
| [`torsional_load`](#torsional_load) | The force at which twisting starts |
| [`flexural_torsional_symmetric`](#flexural_torsional_symmetric) | The smaller force at which bending and twisting buckle together |
| [`flexural_torsional_load`](#flexural_torsional_load) | The smallest force at which bending and twisting buckle together |
| [`ltb_moment`](#ltb_moment) | The critical moment (force times length) |
| [`ltb_length`](#ltb_length) | The span (length) |
| [`plate_k_compression`](#plate_k_compression) | Two numbers: the coefficient `k` (no unit), and the number of half waves `m` of the buckled shape (as a float) |
| [`plate_k_biaxial`](#plate_k_biaxial) | Two numbers: the coefficient `k`, and the number of half waves `m` (as a float) |
| [`plate_critical_stress`](#plate_critical_stress) | The critical stress, in the unit of `e` |
| [`amplification_uniform_load`](#amplification_uniform_load) | The factor by which the bending grows (no unit) |
| [`amplification_point_load`](#amplification_point_load) | The factor by which the bending grows (no unit) |
| [`amplification_end_moments`](#amplification_end_moments) | The factor by which the bending grows (no unit) |

These functions are also in the library (the same naming rule and `detail` argument apply):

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

### `euler_load`

- **In plain words:** Tells you the force at which a long, thin, straight column starts to bend sideways. You need it when you check that a column is not too slim for its load.
- **Call:** `int32_t rm_stability_euler_load(double e, double i, double l_eff, double *out, rm_stability_error_detail *detail);` The `f32` form is `rm_stability_euler_load_f32`. It uses `float` for the inputs and the outputs.
- **Inputs:** all are `double`. The pointers `out` must not be null. `detail` may be null. The caller owns all memory. The library keeps no pointer after the call.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `e` | `double` | for example Pa | elastic modulus of the material, a stress (for example Pa) | Finite, above 0. |
| `i` | `double` | length to the power 4 | second moment of area of the cross-section (length to the power 4) | Finite, above 0. |
| `l_eff` | `double` | length | effective length of the column (length) | Finite, above 0. |

- **Result:** the function returns an `int32_t` status. `0` means success. `*out` gets the value. The critical force, in the force unit that fits `e` and the lengths. On an error, the outputs stay as they were.
- **Errors:** the function returns a code that is not 0 when `e`, `i` or `l_eff` is not finite or is 0 or less; or the result is too large for the number type. The kind is `invalid_input` or `not_finite` (see Errors). A null output pointer gives kind 4. `detail->field` names the input in error.
- **Example:**

```c
double out = 0;
int32_t code = rm_stability_euler_load(200000, 1000000, 3000, &out, NULL);
printf("code=%d out=%.15g\n", (int)code, out);
```

Prints:

```text
code=0 out=219324.54224643
```

- **Method:** Euler's elastic buckling formula: pi squared times stiffness over effective length squared.

### `euler_stress`

- **In plain words:** Tells you the stress at which a column of a given slenderness starts to bend sideways. Use it when you know the slenderness and not the section.
- **Call:** `int32_t rm_stability_euler_stress(double e, double slenderness, double *out, rm_stability_error_detail *detail);` The `f32` form is `rm_stability_euler_stress_f32`. It uses `float` for the inputs and the outputs.
- **Inputs:** all are `double`. The pointers `out` must not be null. `detail` may be null. The caller owns all memory. The library keeps no pointer after the call.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `e` | `double` | stress | elastic modulus (stress) | Finite, above 0. |
| `slenderness` | `double` | no unit | effective length divided by radius of gyration (no unit) | Finite, above 0. |

- **Result:** the function returns an `int32_t` status. `0` means success. `*out` gets the value. The critical stress, in the unit of `e`. On an error, the outputs stay as they were.
- **Errors:** the function returns a code that is not 0 when `e` or `slenderness` is not finite or is 0 or less; or the result is too large. The kind is `invalid_input` or `not_finite` (see Errors). A null output pointer gives kind 4. `detail->field` names the input in error.
- **Example:**

```c
double out = 0;
int32_t code = rm_stability_euler_stress(200000, 100, &out, NULL);
printf("code=%d out=%.15g\n", (int)code, out);
```

Prints:

```text
code=0 out=197.392088021787
```

- **Method:** Euler stress: pi squared times `e` over slenderness squared.

### `euler_slenderness`

- **In plain words:** Tells you how slim a column may be before a given stress makes it bend sideways. It is the reverse of `euler_stress`.
- **Call:** `int32_t rm_stability_euler_slenderness(double e, double stress, double *out, rm_stability_error_detail *detail);` The `f32` form is `rm_stability_euler_slenderness_f32`. It uses `float` for the inputs and the outputs.
- **Inputs:** all are `double`. The pointers `out` must not be null. `detail` may be null. The caller owns all memory. The library keeps no pointer after the call.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `e` | `double` | stress | elastic modulus (stress) | Finite, above 0. |
| `stress` | `double` | same unit as the other inputs | target stress, same unit as `e` | Finite, above 0. |

- **Result:** the function returns an `int32_t` status. `0` means success. `*out` gets the value. The slenderness (no unit). On an error, the outputs stay as they were.
- **Errors:** the function returns a code that is not 0 when `e` or `stress` is not finite or is 0 or less; or the result is too large. The kind is `invalid_input` or `not_finite` (see Errors). A null output pointer gives kind 4. `detail->field` names the input in error.
- **Example:**

```c
double out = 0;
int32_t code = rm_stability_euler_slenderness(200000, 100, &out, NULL);
printf("code=%d out=%.15g\n", (int)code, out);
```

Prints:

```text
code=0 out=140.496294620815
```

- **Method:** Solves the Euler stress formula for the slenderness.

### `secant_max_stress`

- **In plain words:** Tells you the largest stress in a column when the load does not push exactly on the centre line. Use it to see how much a small offset adds to the stress.
- **Call:** `int32_t rm_stability_secant_max_stress(double sigma, double e, double slenderness, double ecc, double *out, rm_stability_error_detail *detail);` The `f32` form is `rm_stability_secant_max_stress_f32`. It uses `float` for the inputs and the outputs.
- **Inputs:** all are `double`. The pointers `out` must not be null. `detail` may be null. The caller owns all memory. The library keeps no pointer after the call.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sigma` | `double` | stress | average stress, force over area (stress) | Finite, 0 or more, and below the Euler stress of the column. |
| `e` | `double` | same unit as the other inputs | elastic modulus, same unit | Finite, above 0. |
| `slenderness` | `double` | no unit | effective length over radius of gyration (no unit) | Finite, above 0. |
| `ecc` | `double` | no unit | offset ratio, offset times distance to the edge over radius of gyration squared (no unit) | Finite, 0 or more. |

- **Result:** the function returns an `int32_t` status. `0` means success. `*out` gets the value. The largest stress, in the unit of `sigma`. On an error, the outputs stay as they were.
- **Errors:** the function returns a code that is not 0 when `sigma` is below 0, or is at or above the Euler stress; `e` or `slenderness` is 0 or less; `ecc` is below 0; an input is not finite; or the result is too large. The kind is `invalid_input` or `not_finite` (see Errors). A null output pointer gives kind 4. `detail->field` names the input in error.
- **Example:**

```c
double out = 0;
int32_t code = rm_stability_secant_max_stress(100, 200000, 100, 0.2, &out, NULL);
printf("code=%d out=%.15g\n", (int)code, out);
```

Prints:

```text
code=0 out=145.719384263461
```

- **Method:** The secant formula of a column with pinned ends and an offset load.

### `secant_yield_stress`

- **In plain words:** Tells you the average stress at which an offset column first starts to yield (the material starts to deform for good). It is the reverse of `secant_max_stress`.
- **Call:** `int32_t rm_stability_secant_yield_stress(double yield_stress, double e, double slenderness, double ecc, double *out, rm_stability_error_detail *detail);` The `f32` form is `rm_stability_secant_yield_stress_f32`. It uses `float` for the inputs and the outputs.
- **Inputs:** all are `double`. The pointers `out` must not be null. `detail` may be null. The caller owns all memory. The library keeps no pointer after the call.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `yield_stress` | `double` | stress | yield stress of the material (stress) | Finite, above 0. |
| `e` | `double` | same unit as the other inputs | elastic modulus, same unit | Finite, above 0. |
| `slenderness` | `double` | same unit as the other inputs | no unit | Finite, above 0. |
| `ecc` | `double` | no unit | offset ratio, as for `secant_max_stress` (no unit) | Finite, above 0. |

- **Result:** the function returns an `int32_t` status. `0` means success. `*out` gets the value. The average stress at first yield, in the unit of `yield_stress`. On an error, the outputs stay as they were.
- **Errors:** the function returns a code that is not 0 when an input is not finite or is 0 or less; the search finds no answer; or the result is too large. The kind is `invalid_input` or `not_finite` or `not_converged` (see Errors). A null output pointer gives kind 4. `detail->field` names the input in error.
- **Example:**

```c
double out = 0;
int32_t code = rm_stability_secant_yield_stress(250, 200000, 100, 0.25, &out, NULL);
printf("code=%d out=%.15g\n", (int)code, out);
```

Prints:

```text
code=0 out=132.296524278488
```

- **Method:** Searches by bisection for the stress at which the largest stress equals the yield stress.

### `johnson_transition`

- **In plain words:** Tells you the slenderness where two column rules meet. Below it the column fails by yielding. Above it the column bends sideways.
- **Call:** `int32_t rm_stability_johnson_transition(double yield_stress, double e, double *out, rm_stability_error_detail *detail);` The `f32` form is `rm_stability_johnson_transition_f32`. It uses `float` for the inputs and the outputs.
- **Inputs:** all are `double`. The pointers `out` must not be null. `detail` may be null. The caller owns all memory. The library keeps no pointer after the call.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `yield_stress` | `double` | stress | yield stress (stress) | Finite, above 0. |
| `e` | `double` | same unit as the other inputs | elastic modulus, same unit | Finite, above 0. |

- **Result:** the function returns an `int32_t` status. `0` means success. `*out` gets the value. The transition slenderness (no unit). On an error, the outputs stay as they were.
- **Errors:** the function returns a code that is not 0 when `yield_stress` or `e` is not finite or is 0 or less; or the result is too large. The kind is `invalid_input` or `not_finite` (see Errors). A null output pointer gives kind 4. `detail->field` names the input in error.
- **Example:**

```c
double out = 0;
int32_t code = rm_stability_johnson_transition(250, 200000, &out, NULL);
printf("code=%d out=%.15g\n", (int)code, out);
```

Prints:

```text
code=0 out=125.663706143592
```

- **Method:** Makes the parabola and the Euler curve meet with the same slope, and gives the slenderness at that point.

### `johnson_stress`

- **In plain words:** Tells you the failure stress of a column of a given slenderness, for short and long columns with one rule. Use it when a column may yield before it bends.
- **Call:** `int32_t rm_stability_johnson_stress(double yield_stress, double e, double slenderness, double *out, rm_stability_error_detail *detail);` The `f32` form is `rm_stability_johnson_stress_f32`. It uses `float` for the inputs and the outputs.
- **Inputs:** all are `double`. The pointers `out` must not be null. `detail` may be null. The caller owns all memory. The library keeps no pointer after the call.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `yield_stress` | `double` | stress | yield stress (stress) | Finite, above 0. |
| `e` | `double` | same unit as the other inputs | elastic modulus, same unit | Finite, above 0. |
| `slenderness` | `double` | same unit as the other inputs | no unit | Finite, 0 or more. |

- **Result:** the function returns an `int32_t` status. `0` means success. `*out` gets the value. The stress, in the unit of `yield_stress`. A slenderness of 0 gives the yield stress. On an error, the outputs stay as they were.
- **Errors:** the function returns a code that is not 0 when `yield_stress` or `e` is 0 or less; `slenderness` is below 0; an input is not finite; or the result is too large. The kind is `invalid_input` or `not_finite` (see Errors). A null output pointer gives kind 4. `detail->field` names the input in error.
- **Example:**

```c
double out = 0;
int32_t code = rm_stability_johnson_stress(250, 200000, 60, &out, NULL);
printf("code=%d out=%.15g\n", (int)code, out);
```

Prints:

```text
code=0 out=221.503417100593
```

- **Method:** A parabola below the transition slenderness, and the Euler stress above it.

### `rankine_stress`

- **In plain words:** Tells you the failure stress of a column by a second rule. This rule blends yielding and sideways bending in one smooth curve.
- **Call:** `int32_t rm_stability_rankine_stress(double yield_stress, double e, double slenderness, double *out, rm_stability_error_detail *detail);` The `f32` form is `rm_stability_rankine_stress_f32`. It uses `float` for the inputs and the outputs.
- **Inputs:** all are `double`. The pointers `out` must not be null. `detail` may be null. The caller owns all memory. The library keeps no pointer after the call.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `yield_stress` | `double` | stress | yield stress (stress) | Finite, above 0. |
| `e` | `double` | same unit as the other inputs | elastic modulus, same unit | Finite, above 0. |
| `slenderness` | `double` | same unit as the other inputs | no unit | Finite, 0 or more. |

- **Result:** the function returns an `int32_t` status. `0` means success. `*out` gets the value. The stress, in the unit of `yield_stress`. A slenderness of 0 gives the yield stress. On an error, the outputs stay as they were.
- **Errors:** the function returns a code that is not 0 when `yield_stress` or `e` is 0 or less; `slenderness` is below 0; an input is not finite; or the result is too large. The kind is `invalid_input` or `not_finite` (see Errors). A null output pointer gives kind 4. `detail->field` names the input in error.
- **Example:**

```c
double out = 0;
int32_t code = rm_stability_rankine_stress(250, 200000, 60, &out, NULL);
printf("code=%d out=%.15g\n", (int)code, out);
```

Prints:

```text
code=0 out=171.709744499667
```

- **Method:** Combines the yield stress and the Euler stress as the reverse of the sum of their reverses.

### `k_braced`

- **In plain words:** Tells you how long a column behaves, as a share of its real length, when the frame cannot sway. Use the answer with `euler_load`.
- **Call:** `int32_t rm_stability_k_braced(double ga, double gb, double *out, rm_stability_error_detail *detail);` The `f32` form is `rm_stability_k_braced_f32`. It uses `float` for the inputs and the outputs.
- **Inputs:** all are `double`. The pointers `out` must not be null. `detail` may be null. The caller owns all memory. The library keeps no pointer after the call.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `ga` | `double` | no unit | stiffness ratio at one end, the sum of column stiffness over the sum of beam stiffness (no unit) | Finite, above 0. Tested from 0.000001 to 1000000. |
| `gb` | `double` | same unit as the other inputs | same ratio at the other end | Finite, above 0. |

- **Result:** the function returns an `int32_t` status. `0` means success. `*out` gets the value. The effective length factor K (no unit). On an error, the outputs stay as they were.
- **Errors:** the function returns a code that is not 0 when `ga` or `gb` is not finite or is 0 or less; the search finds no answer; or the result is not finite. The kind is `invalid_input` or `not_finite` or `not_converged` (see Errors). A null output pointer gives kind 4. `detail->field` names the input in error.
- **Example:**

```c
double out = 0;
int32_t code = rm_stability_k_braced(1, 1, &out, NULL);
printf("code=%d out=%.15g\n", (int)code, out);
```

Prints:

```text
code=0 out=0.774265068648076
```

- **Method:** Solves the alignment chart equation for a frame that cannot sway, by a root search.

### `k_sway`

- **In plain words:** Tells you how long a column behaves, as a share of its real length, when the frame can sway. The answer is more than 1.
- **Call:** `int32_t rm_stability_k_sway(double ga, double gb, double *out, rm_stability_error_detail *detail);` The `f32` form is `rm_stability_k_sway_f32`. It uses `float` for the inputs and the outputs.
- **Inputs:** all are `double`. The pointers `out` must not be null. `detail` may be null. The caller owns all memory. The library keeps no pointer after the call.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `ga` | `double` | no unit | stiffness ratio at one end (no unit) | Finite, above 0. Tested from 0.000001 to 1000000. |
| `gb` | `double` | same unit as the other inputs | same ratio at the other end | Finite, above 0. |

- **Result:** the function returns an `int32_t` status. `0` means success. `*out` gets the value. The effective length factor K (no unit), above 1. On an error, the outputs stay as they were.
- **Errors:** the function returns a code that is not 0 when `ga` or `gb` is not finite or is 0 or less; the search finds no answer; or the result is not finite. The kind is `invalid_input` or `not_finite` or `not_converged` (see Errors). A null output pointer gives kind 4. `detail->field` names the input in error.
- **Example:**

```c
double out = 0;
int32_t code = rm_stability_k_sway(1, 1, &out, NULL);
printf("code=%d out=%.15g\n", (int)code, out);
```

Prints:

```text
code=0 out=1.31727510262891
```

- **Method:** Solves the alignment chart equation for a frame that can sway, by a root search.

### `torsional_load`

- **In plain words:** Tells you the force at which a thin open section, such as an angle or a channel, starts to twist along its length.
- **Call:** `int32_t rm_stability_torsional_load(double e, double g, double j, double cw, double l_z, double r0, double *out, rm_stability_error_detail *detail);` The `f32` form is `rm_stability_torsional_load_f32`. It uses `float` for the inputs and the outputs.
- **Inputs:** all are `double`. The pointers `out` must not be null. `detail` may be null. The caller owns all memory. The library keeps no pointer after the call.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `e` | `double` | stress | elastic modulus (stress) | Finite, above 0. |
| `g` | `double` | stress | shear modulus (stress) | Finite, above 0. |
| `j` | `double` | length to the power 4 | torsion constant (length to the power 4) | Finite, above 0. |
| `cw` | `double` | length to the power 6 | warping constant (length to the power 6) | Finite, 0 or more. |
| `l_z` | `double` | length | effective length for twisting (length) | Finite, above 0. |
| `r0` | `double` | length | polar radius of gyration about the shear centre (length) | Finite, above 0. |

- **Result:** the function returns an `int32_t` status. `0` means success. `*out` gets the value. The force at which twisting starts. On an error, the outputs stay as they were.
- **Errors:** the function returns a code that is not 0 when `cw` is below 0; any other input is 0 or less; an input is not finite; or the result is too large. The kind is `invalid_input` or `not_finite` (see Errors). A null output pointer gives kind 4. `detail->field` names the input in error.
- **Example:**

```c
double out = 0;
int32_t code = rm_stability_torsional_load(200000, 80000, 10000, 10000000000, 3000, 100, &out, NULL);
printf("code=%d out=%.15g\n", (int)code, out);
```

Prints:

```text
code=0 out=299324.54224643
```

- **Method:** Adds the twist stiffness of the section and its warping stiffness, then divides by the polar radius squared.

### `flexural_torsional_symmetric`

- **In plain words:** Tells you the buckling force of a column that bends and twists together, when the section has one line of symmetry.
- **Call:** `int32_t rm_stability_flexural_torsional_symmetric(double py, double pz, double h, double *out, rm_stability_error_detail *detail);` The `f32` form is `rm_stability_flexural_torsional_symmetric_f32`. It uses `float` for the inputs and the outputs.
- **Inputs:** all are `double`. The pointers `out` must not be null. `detail` may be null. The caller owns all memory. The library keeps no pointer after the call.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `py` | `double` | force | Euler force for bending (force) | Finite, above 0. |
| `pz` | `double` | force | force for pure twisting (force) | Finite, above 0. |
| `h` | `double` | no unit | shape factor (no unit) | Above 0 and at most 1. |

- **Result:** the function returns an `int32_t` status. `0` means success. `*out` gets the value. The smaller force at which bending and twisting buckle together. On an error, the outputs stay as they were.
- **Errors:** the function returns a code that is not 0 when `py`, `pz` or `h` is 0 or less; `h` is above 1; an input is not finite; or the result is too large. The kind is `invalid_input` or `not_finite` (see Errors). A null output pointer gives kind 4. `detail->field` names the input in error.
- **Example:**

```c
double out = 0;
int32_t code = rm_stability_flexural_torsional_symmetric(1000, 800, 0.9, &out, NULL);
printf("code=%d out=%.15g\n", (int)code, out);
```

Prints:

```text
code=0 out=666.666666666667
```

- **Method:** Solves a quadratic equation and takes the smaller root.

### `flexural_torsional_load`

- **In plain words:** Tells you the buckling force of a column that bends and twists together, when the section has no line of symmetry.
- **Call:** `int32_t rm_stability_flexural_torsional_load(double px, double py, double pz, double x0, double y0, double r0, double *out, rm_stability_error_detail *detail);` The `f32` form is `rm_stability_flexural_torsional_load_f32`. It uses `float` for the inputs and the outputs.
- **Inputs:** all are `double`. The pointers `out` must not be null. `detail` may be null. The caller owns all memory. The library keeps no pointer after the call.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `px` | `double` | force | Euler force about the first axis (force) | Finite, above 0. |
| `py` | `double` | force | Euler force about the second axis (force) | Finite, above 0. |
| `pz` | `double` | force | force for pure twisting (force) | Finite, above 0. |
| `x0` | `double` | length | shear centre offset in the first direction (length) | Finite; it may be negative. |
| `y0` | `double` | length | shear centre offset in the second direction (length) | Finite; it may be negative. |
| `r0` | `double` | length | polar radius about the shear centre (length) | Finite, above 0. Its square must be above `x0` squared plus `y0` squared. |

- **Result:** the function returns an `int32_t` status. `0` means success. `*out` gets the value. The smallest force at which bending and twisting buckle together. On an error, the outputs stay as they were.
- **Errors:** the function returns a code that is not 0 when a force or `r0` is 0 or less; an offset is not finite; the offsets are too large for `r0`; the root search fails; or the result is too large. The kind is `invalid_input` or `not_finite` or `not_converged` (see Errors). A null output pointer gives kind 4. `detail->field` names the input in error.
- **Example:**

```c
double out = 0;
int32_t code = rm_stability_flexural_torsional_load(1000, 1200, 800, 10, 20, 100, &out, NULL);
printf("code=%d out=%.15g\n", (int)code, out);
```

Prints:

```text
code=0 out=733.631953240012
```

- **Method:** Finds the lowest root of the coupled cubic equation by a root search.

### `ltb_moment`

- **In plain words:** Tells you the bending moment at which a deep, narrow beam twists and falls sideways. You need it when a beam has no side support along its span.
- **Call:** `int32_t rm_stability_ltb_moment(double e, double g, double iy, double j, double cw, double l, double k, double kw, double *out, rm_stability_error_detail *detail);` The `f32` form is `rm_stability_ltb_moment_f32`. It uses `float` for the inputs and the outputs.
- **Inputs:** all are `double`. The pointers `out` must not be null. `detail` may be null. The caller owns all memory. The library keeps no pointer after the call.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `e` | `double` | stress | elastic modulus (stress) | Finite, above 0. |
| `g` | `double` | stress | shear modulus (stress) | Finite, above 0. |
| `iy` | `double` | length to the power 4 | second moment of area about the weak axis (length to the power 4) | Finite, above 0. |
| `j` | `double` | length to the power 4 | torsion constant (length to the power 4) | Finite, above 0. |
| `cw` | `double` | length to the power 6 | warping constant (length to the power 6) | Finite, 0 or more. |
| `l` | `double` | length | span between side supports (length) | Finite, above 0. |
| `k` | `double` | no unit | effective length factor for sideways bending (no unit) | Finite, above 0. |
| `kw` | `double` | no unit | effective length factor for warping (no unit) | Finite, above 0. |

- **Result:** the function returns an `int32_t` status. `0` means success. `*out` gets the value. The critical moment (force times length). On an error, the outputs stay as they were.
- **Errors:** the function returns a code that is not 0 when `cw` is below 0; any other input is 0 or less; an input is not finite; or the result is too large. The kind is `invalid_input` or `not_finite` (see Errors). A null output pointer gives kind 4. `detail->field` names the input in error.
- **Example:**

```c
double out = 0;
int32_t code = rm_stability_ltb_moment(200000, 80000, 1000000, 10000, 10000000000, 3000, 1, 1, &out, NULL);
printf("code=%d out=%.15g\n", (int)code, out);
```

Prints:

```text
code=0 out=25622103.3897142
```

- **Method:** The elastic formula for a beam with equal end moments, with one term for twisting and one for warping.

### `ltb_length`

- **In plain words:** Tells you how long a beam may span between side supports before a given moment makes it fall sideways. It is the reverse of `ltb_moment` with both factors at 1.
- **Call:** `int32_t rm_stability_ltb_length(double e, double g, double iy, double j, double cw, double m, double *out, rm_stability_error_detail *detail);` The `f32` form is `rm_stability_ltb_length_f32`. It uses `float` for the inputs and the outputs.
- **Inputs:** all are `double`. The pointers `out` must not be null. `detail` may be null. The caller owns all memory. The library keeps no pointer after the call.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `e` | `double` | stress | elastic modulus (stress) | Finite, above 0. |
| `g` | `double` | stress | shear modulus (stress) | Finite, above 0. |
| `iy` | `double` | length to the power 4 | weak axis second moment of area (length to the power 4) | Finite, above 0. |
| `j` | `double` | length to the power 4 | torsion constant (length to the power 4) | Finite, above 0. |
| `cw` | `double` | length to the power 6 | warping constant (length to the power 6) | Finite, 0 or more. |
| `m` | `double` | force times length | target moment (force times length) | Finite, above 0. |

- **Result:** the function returns an `int32_t` status. `0` means success. `*out` gets the value. The span (length). On an error, the outputs stay as they were.
- **Errors:** the function returns a code that is not 0 when `cw` is below 0; any other input is 0 or less; an input is not finite; or the result is too large. The kind is `invalid_input` or `not_finite` (see Errors). A null output pointer gives kind 4. `detail->field` names the input in error.
- **Example:**

```c
double out = 0;
int32_t code = rm_stability_ltb_length(200000, 80000, 1000000, 10000, 10000000000, 25000000, &out, NULL);
printf("code=%d out=%.15g\n", (int)code, out);
```

Prints:

```text
code=0 out=3042.92933995679
```

- **Method:** Solves the critical moment formula for the span.

### `plate_k_compression`

- **In plain words:** Tells you the buckling coefficient of a flat rectangular plate that is pushed along its length. Use it before `plate_critical_stress`.
- **Call:** `int32_t rm_stability_plate_k_compression(double alpha, double *out_k, double *out_m, rm_stability_error_detail *detail);` The `f32` form is `rm_stability_plate_k_compression_f32`. It uses `float` for the inputs and the outputs.
- **Inputs:** all are `double`. The pointers `out_k` and `out_m` must not be null. `detail` may be null. The caller owns all memory. The library keeps no pointer after the call.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `alpha` | `double` | no unit | length over width of the plate (no unit) | Finite, above 0. Tested from 0.1 to 1000000. |

- **Result:** the function returns an `int32_t` status. `0` means success. `*out_k` gets the coefficient `k`. `*out_m` gets the half-wave number `m`. Two numbers: the coefficient `k` (no unit), and the number of half waves `m` of the buckled shape (as a float). On an error, the outputs stay as they were.
- **Errors:** the function returns a code that is not 0 when `alpha` is not finite or is 0 or less; or `k` is too large. The kind is `invalid_input` or `not_finite` (see Errors). A null output pointer gives kind 4. `detail->field` names the input in error.
- **Example:**

```c
double k = 0;
double m = 0;
int32_t code = rm_stability_plate_k_compression(1.5, &k, &m, NULL);
printf("code=%d k=%.15g m=%.15g\n", (int)code, k, m);
```

Prints:

```text
code=0 k=4.34027777777778 m=2
```

- **Method:** Takes the lowest coefficient over the whole numbers of half waves, for a plate with simply supported edges.

### `plate_k_biaxial`

- **In plain words:** Tells you the buckling coefficient of a flat plate that is pushed along its length and also pushed or pulled across its width.
- **Call:** `int32_t rm_stability_plate_k_biaxial(double alpha, double phi, double *out_k, double *out_m, rm_stability_error_detail *detail);` The `f32` form is `rm_stability_plate_k_biaxial_f32`. It uses `float` for the inputs and the outputs.
- **Inputs:** all are `double`. The pointers `out_k` and `out_m` must not be null. `detail` may be null. The caller owns all memory. The library keeps no pointer after the call.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `alpha` | `double` | no unit | length over width (no unit) | Finite, above 0. Tested from 0.1 to 1000000. |
| `phi` | `double` | no unit | cross stress over length stress (no unit) | Finite, at most 2. A negative value means a pull. |

- **Result:** the function returns an `int32_t` status. `0` means success. `*out_k` gets the coefficient `k`. `*out_m` gets the half-wave number `m`. Two numbers: the coefficient `k`, and the number of half waves `m` (as a float). On an error, the outputs stay as they were.
- **Errors:** the function returns a code that is not 0 when `alpha` is 0 or less; `phi` is above 2; an input is not finite; or `k` is too large. The kind is `invalid_input` or `not_finite` (see Errors). A null output pointer gives kind 4. `detail->field` names the input in error.
- **Example:**

```c
double k = 0;
double m = 0;
int32_t code = rm_stability_plate_k_biaxial(1.5, 0.5, &k, &m, NULL);
printf("code=%d k=%.15g m=%.15g\n", (int)code, k, m);
```

Prints:

```text
code=0 k=2.20915032679739 m=1
```

- **Method:** Takes the lowest coefficient over the whole numbers of half waves, with the cross stress added.

### `plate_critical_stress`

- **In plain words:** Tells you the stress at which a flat plate starts to buckle, when you know its coefficient, material, thickness and width.
- **Call:** `int32_t rm_stability_plate_critical_stress(double k, double e, double nu, double t, double b, double *out, rm_stability_error_detail *detail);` The `f32` form is `rm_stability_plate_critical_stress_f32`. It uses `float` for the inputs and the outputs.
- **Inputs:** all are `double`. The pointers `out` must not be null. `detail` may be null. The caller owns all memory. The library keeps no pointer after the call.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `k` | `double` | no unit | buckling coefficient (no unit) | Finite, above 0. |
| `e` | `double` | stress | elastic modulus (stress) | Finite, above 0. |
| `nu` | `double` | no unit | Poisson's ratio of the material, how much it gets thinner when you stretch it (no unit) | Finite, above -1 and at most 0.5. |
| `t` | `double` | length | plate thickness (length) | Finite, above 0. |
| `b` | `double` | length, same unit as `t` | plate width (length, same unit as `t`) | Finite, above 0. |

- **Result:** the function returns an `int32_t` status. `0` means success. `*out` gets the value. The critical stress, in the unit of `e`. On an error, the outputs stay as they were.
- **Errors:** the function returns a code that is not 0 when `k`, `e`, `t` or `b` is 0 or less; `nu` is outside its range; an input is not finite; or the result is too large. The kind is `invalid_input` or `not_finite` (see Errors). A null output pointer gives kind 4. `detail->field` names the input in error.
- **Example:**

```c
double out = 0;
int32_t code = rm_stability_plate_critical_stress(4, 200000, 0.3, 10, 200, &out, NULL);
printf("code=%d out=%.15g\n", (int)code, out);
```

Prints:

```text
code=0 out=1807.61985367937
```

- **Method:** The classic plate buckling formula: `k` times a stiffness term times thickness over width, squared.

### `amplification_uniform_load`

- **In plain words:** Tells you by how much a compression force makes the bending of a column grow, when the sideways load is spread along the column.
- **Call:** `int32_t rm_stability_amplification_uniform_load(double p, double *out, rm_stability_error_detail *detail);` The `f32` form is `rm_stability_amplification_uniform_load_f32`. It uses `float` for the inputs and the outputs.
- **Inputs:** all are `double`. The pointers `out` must not be null. `detail` may be null. The caller owns all memory. The library keeps no pointer after the call.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `double` | no unit | compression force over the Euler force of the column (no unit) | Finite, 0 or more, and below 1. |

- **Result:** the function returns an `int32_t` status. `0` means success. `*out` gets the value. The factor by which the bending grows (no unit). On an error, the outputs stay as they were.
- **Errors:** the function returns a code that is not 0 when `p` is below 0, is 1 or more, or is not finite; or the result is too large. The kind is `invalid_input` or `not_finite` (see Errors). A null output pointer gives kind 4. `detail->field` names the input in error.
- **Example:**

```c
double out = 0;
int32_t code = rm_stability_amplification_uniform_load(0.4, &out, NULL);
printf("code=%d out=%.15g\n", (int)code, out);
```

Prints:

```text
code=0 out=1.68636956842406
```

- **Method:** A closed formula from the beam-column equation for pinned ends.

### `amplification_point_load`

- **In plain words:** Tells you by how much a compression force makes the bending of a column grow, when one sideways load acts at mid-span.
- **Call:** `int32_t rm_stability_amplification_point_load(double p, double *out, rm_stability_error_detail *detail);` The `f32` form is `rm_stability_amplification_point_load_f32`. It uses `float` for the inputs and the outputs.
- **Inputs:** all are `double`. The pointers `out` must not be null. `detail` may be null. The caller owns all memory. The library keeps no pointer after the call.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `double` | no unit | compression force over the Euler force (no unit) | Finite, 0 or more, and below 1. |

- **Result:** the function returns an `int32_t` status. `0` means success. `*out` gets the value. The factor by which the bending grows (no unit). On an error, the outputs stay as they were.
- **Errors:** the function returns a code that is not 0 when `p` is below 0, is 1 or more, or is not finite; or the result is too large. The kind is `invalid_input` or `not_finite` (see Errors). A null output pointer gives kind 4. `detail->field` names the input in error.
- **Example:**

```c
double out = 0;
int32_t code = rm_stability_amplification_point_load(0.4, &out, NULL);
printf("code=%d out=%.15g\n", (int)code, out);
```

Prints:

```text
code=0 out=1.54533476492422
```

- **Method:** A closed formula from the beam-column equation for pinned ends.

### `amplification_end_moments`

- **In plain words:** Tells you by how much a compression force makes the bending of a column grow, when moments act at the two ends.
- **Call:** `int32_t rm_stability_amplification_end_moments(double p, double beta, double *out, rm_stability_error_detail *detail);` The `f32` form is `rm_stability_amplification_end_moments_f32`. It uses `float` for the inputs and the outputs.
- **Inputs:** all are `double`. The pointers `out` must not be null. `detail` may be null. The caller owns all memory. The library keeps no pointer after the call.

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `double` | no unit | compression force over the Euler force (no unit) | Finite, 0 or more, and below 1. |
| `beta` | `double` | no unit | ratio of the two end moments (no unit) | Finite, from -1 to 1. |

- **Result:** the function returns an `int32_t` status. `0` means success. `*out` gets the value. The factor by which the bending grows (no unit). On an error, the outputs stay as they were.
- **Errors:** the function returns a code that is not 0 when `p` is below 0, is 1 or more, or is not finite; `beta` is outside -1 to 1 or not finite; or the result is too large. The kind is `invalid_input` or `not_finite` (see Errors). A null output pointer gives kind 4. `detail->field` names the input in error.
- **Example:**

```c
double out = 0;
int32_t code = rm_stability_amplification_end_moments(0.4, 0.5, &out, NULL);
printf("code=%d out=%.15g\n", (int)code, out);
```

Prints:

```text
code=0 out=1.40615977708485
```

- **Method:** A closed formula from the beam-column equation for pinned ends.

## Errors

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

### Error details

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

## Uncertainty propagation

The optional header `ricemath_stability_uncertain.h` declares a `_propagate`
function (and an `_f32` form) for each function that
`docs/uncertainty-scope.md` marks in scope. Arguments: `value`, `std_dev`,
optional row-major `corr` (NULL means identity), `out_value`, `out_std_dev`,
`out_note`, optional `out_grad` (NULL is accepted; otherwise the full
output-by-input gradient in row-major order) and `detail`. Real inputs are
flattened in plain parameter order. On any error no output buffer changes.
A seam within two standard deviations is reported in `out_note`; a lost output
gives NaN value and deviation with the unavailable note, and loss of every
output returns error code 7.

## Numbers with an uncertainty

The [guide on numbers with an uncertainty](https://github.com/ricemath/ricemath-stability/blob/main/docs/guide/numbers-with-an-uncertainty.md) shows the plain call and the uncertain call side by side. The plain call does not change.

Each function in `docs/uncertainty-scope.md` has two measured forms in the optional header
`ricemath_stability_uncertain.h`: `rm_stability_<name>_u` for `double` and
`rm_stability_<name>_f32_u` for `float`. The plain functions do not change. A measured call has the
plain parameter order. Each real input is a `rm_measured` (or `rm_measured_f32`) with `value` and
`std_dev`. Each output pointer is a `rm_measured_out` (or `rm_measured_out_f32`) with `value`,
`std_dev` and `note`. The error detail stays last.

```c
#include "ricemath_stability_uncertain.h"

double load = 0.0;
rm_stability_error_detail d;
/* Plain call. */
int32_t status = rm_stability_euler_load(200000.0, 8.0, 4.0, &load, &d);

/* Measured call: the same inputs, each with a standard deviation. */
rm_measured e = { 200000.0, 20.0 }, i = { 8.0, 0.0008 }, l = { 4.0, 0.0004 };
rm_measured_out out;
status = rm_stability_euler_load_u(e, i, l, &out, &d);
/* status is 0; out.value has the bits of load; out.std_dev is the deviation. */
```

- **Units.** A standard deviation has the unit of its value. For a temperature difference, give the
  deviation in the unit of the difference. The standard deviation must be zero or larger and finite.
- **Exact inputs.** A `std_dev` of 0 marks an exact input. When all inputs are exact, the output
  `std_dev` is 0. Inputs are independent here.
- **Status and note.** Status 0 can come with a note. Read `note` after every call, even when the
  status is 0. A note of 0 means nothing to report. Otherwise the low byte is the kind: 1 is
  `near_limit` (an input or a corner is within two standard deviations) and 2 is `unavailable`
  (a jump removed this output; value and `std_dev` are NaN while other outputs stay normal). Above
  the low byte, the input position plus one is multiplied by 256. `rm_stability_note_text` gives text.
- **Errors.** A negative, infinite or NaN `std_dev` returns an error and names `std_dev` in the detail.
  A nominal value outside the range gives the plain error. A jump that removes every output returns
  error code 7. On any error no output changes.
- **Precision.** The `_f32_u` forms use `float` with the same rules.

### The lower-level interface

For correlated inputs or the gradient, use the `_propagate` and `_propagate_f32` functions in the
section above. They take flat arrays, an optional correlation matrix and an optional gradient.

## Number types

- `f64` functions use `double`. `f32` functions use `float`, with the suffix `_f32`.
- Each successful result has the bits of the Rust result in the same precision.
- Use one consistent unit system. Give angles in radians.
- The results are elastic mechanics values. They are not design strengths.
- Calls keep no shared state. They may run on any thread at the same time.

Each function with real inputs has four forms. The plain function and `_f32` are in `ricemath_stability.h`.
`_ratio` and `_i64` are in the optional header `ricemath_stability_forms.h`, which includes the plain header.

- **`double`:** `rm_stability_euler_load(2e11, 8e-6, 4.0, &out, 0)` gives `out` = 986960.4401089358.
- **`float`:** `rm_stability_euler_load_f32(2e11f, 8e-6f, 4.0f, &out, 0)` takes and gives `float`.
- **Ratio:** `rm_ratio` is `{ int64_t num; int64_t den; }`. `rm_stability_euler_load_ratio(a, b, c, &out, 0)` with
  `a = {200000000000, 1}`, `b = {1, 125000}` and `c = {4, 1}` gives the same `double` as the plain call.
  Each ratio is rounded one time to `double`. A denominator of 0 gives an error code.
- **Integer:** `rm_stability_euler_load_i64(200000000000, 1, 4, &out, 0)` takes an `int64_t` for each real input.
  Use it for whole numbers above 2^53. C changes an `int64_t` to `double` with no message, and the low digits are lost.
  `_i64` gives an error for an integer that `double` cannot hold, for example 2^53 + 1, and it never rounds it.
  An `int32_t` goes into `_i64` with no loss.

The result of `_ratio` and `_i64` is a `double`, the same as the plain function, because each of these functions
rounds its result. A function whose list row has `-` for a form has no such form here. Today each function of the
C library has all four forms. The functions with a list, a structure or an array as input (the `batch` functions)
are not in the C library, so they have none of these forms in C.

## Accuracy

The results come from the Rust crate. The project compared them with mpmath, a library for numbers with many
digits (60 digits here). It also compared them with numpy and scipy on many rows.
The report has 656 rows for `f64` and 655 rows for `f32`.
The largest error is 4709 for `f64` and 4991 for `f32`.
Each error is in units of `eps * scale`. `eps` is the smallest step of the number type.
`scale` is a size that fits the case.
Near a critical load, a small change of an input can cause a large change of the result.
The report is evidence for the tested cases. It is not a guarantee for all inputs.
The C results have the same bits as the Rust results in the same precision.
The full report is [docs/validation-report.json](https://github.com/ricemath/ricemath-stability/blob/main/docs/validation-report.json).

The batch functions are in the Rust library only.

Not in this language: euler_load_batch, euler_stress_batch, euler_slenderness_batch, batch_kernel, batch_force_scalar

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-stability/blob/main/CHANGELOG.md).

- The C library is a static and a shared library with a header file. It has every function for `f32` and `f64`. Build it from a checkout.
- 0.1.1 and 0.1.0: no C release.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-stability/issues).

## Technical notes

The Quick start section shows the output of `capi/examples/example.c`.
The gate builds it with both libraries and compares both outputs to this block.

`capi/` is a thin C layer over the Rust crate. It has no formula of its own.
The core Rust crate has no unsafe code in the default build. The optional feature `simd` uses unsafe code for the processor instructions, in `src/simd/` only. `capi/` uses `unsafe` only at the C boundary.
The header is generated, and the gate checks it:

```sh
python3 -I tools/gen_capi.py
```

For a no_std static library, with the target installed:

```sh
cargo rustc --release -p ricemath-stability-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf
```

The archive is `target/thumbv7em-none-eabihf/release/libricemath_stability_capi.a`.
It holds a panic handler, so firmware links one Rust static library only.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-stability/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-stability/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
