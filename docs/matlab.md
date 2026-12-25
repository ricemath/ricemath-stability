# ricemath.stability, for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-stability/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-stability/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-stability/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-stability/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-stability/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-stability/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-stability/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-stability/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-stability/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-stability/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-stability/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-stability/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-stability/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-stability/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-stability/blob/main/docs/excel-xll.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-stability/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-stability/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-stability/blob/main/docs/pages/under-construction.md#vb)

ricemath-stability is a library of small calculations for slim parts that can bend, twist or buckle. Buckling means that a part under push suddenly bends away, even when the material is still strong. A thin ruler that you push on its ends does this. Engineers who design columns, beams, steel frames and thin plates need these numbers. So do students and people who write tools for them. You give the library sizes, material values and loads, and it gives back a force, a stress or a length. For example, you give the stiffness of a steel column and its length, and `euler_load` tells you the force at which the column starts to bend sideways. The library has no design rules and no safety factors: it gives the pure physical values.

This page is about the package `ricemath.stability` for MATLAB and Octave. It calls the C library through one MEX gateway (a MEX file is a compiled function that MATLAB or Octave can call). Angles are in radians. The package gives elastic mechanics values, not design strengths.

## Install

The package is in no registry, not even File Exchange. Build it from a checkout of the repository. Use Octave 8 or later, or MATLAB with a supported C compiler. The build commands below are for Linux. For other systems, use the library and linker options of that system. The tests run only in Octave. No MATLAB licence is available to the tests.

What differs: Octave builds the MEX with `mkoctfile` and can install a package archive with `pkg install`. MATLAB builds the MEX with `mex` and uses `addpath`. The archive built for Octave only works for one machine type and one Octave version. Build it again on each machine.

### Octave

Use Octave 8 or later, `mkoctfile`, Cargo and Python 3. Run these commands from
the repository root. These are the gate's static-library and MEX build commands
(on Linux), with two Cargo jobs:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-stability-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_stability_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_stability_mex.mex
```

In Octave, from the same directory:

```octave
addpath(fullfile(pwd, 'matlab', 'src'), fullfile(pwd, 'matlab', 'generated'), ...
        fullfile(pwd, 'target', 'matlab'), fullfile(pwd, 'matlab', 'pkg'));
ricemath.stability.euler_load(200000, 1e6, 3000)
out_dir = tempname();
archive = build_pkg(out_dir, which('ricemath_stability_mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-stability');
```

`build_pkg(out_dir, mex_file)` returns
`out_dir/ricemath-stability-0.1.2.tar.gz`. It stages everything under `out_dir`
and removes its staging directory on return, including on failure. Use a scratch
directory outside the checkout. The archive includes the helper and gateway
source from `matlab/src`, the generated namespace, the built MEX, `DESCRIPTION`,
an `INDEX` made from the generator's `--list`, and both licence files. `COPYING`
contains the MIT licence for Octave's package installer. No download is needed.

The archive contains a prebuilt MEX and is specific to its host architecture and
Octave ABI. Rebuild it on the destination platform. The builder is an Octave
packaging tool; MATLAB users add the source and generated paths directly.
After installation, start a fresh Octave session and use `pkg load
ricemath-stability` to select the installed copy. `pkg uninstall -local
ricemath-stability` removes it. The package test redirects both the prefix and
package list to a temporary folder in an isolated Octave process and removes
that folder with `onCleanup`.

### MATLAB

Build the static C library as above. On Linux, in MATLAB from the repository root:

```octave
mex('-I./capi/include', '-I./matlab/src', '-I./matlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_stability_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_stability_mex');
addpath(fullfile(pwd, 'matlab', 'src'), fullfile(pwd, 'matlab', 'generated'), ...
        fullfile(pwd, 'target', 'matlab'));
```

Use a MATLAB-supported C compiler and the platform's library/linker options
on other systems. The gate does not run MATLAB: no MATLAB licence is available.
Octave's `%!test` blocks are run by Octave, not by MATLAB.

The import line: after `addpath` (or `pkg load ricemath-stability`), call a function with its full name, for example `ricemath.stability.euler_load(200000, 1e6, 3000)`. No `import` is needed.

## Quick start

[`matlab/examples/example.m`](https://github.com/ricemath/ricemath-stability/blob/main/matlab/examples/example.m) uses N and mm,
prints five calls from four modules with `%.12g`, and returns one error with
the two-output form. With the paths above, run
`eval(fileread('matlab/examples/example.m'))` from the repository root.

```matlab
% EXAMPLE Elastic mechanics in N and mm through the C library.
% Copyright (c) 2026 Kevin J. Rice
load_value = ricemath.stability.euler_load(200000, 1e6, 3000);
fprintf('euler_load: %.12g\n', load_value);
stress = ricemath.stability.secant_yield_stress(250, 200000, 100, 0.2);
fprintf('secant_yield_stress: %.12g\n', stress);
plate = ricemath.stability.plate_k_compression(2.4);
fprintf('plate_k_compression: k=%.12g m=%.12g\n', plate.out_k, plate.out_m);
factor = ricemath.stability.k_sway(1, 1);
fprintf('k_sway: %.12g\n', factor);
load_single = ricemath.stability.euler_load(single(200000), single(1e6), single(3000));
fprintf('euler_load_single: %.12g\n', load_single);
[result, err] = ricemath.stability.euler_load(-1, 1, 1);
fprintf('error: status=%.12g kind=%s field=%s\n', err.status, err.kind_name, err.field);
```

<!-- expected output of matlab/examples/example.m -->
```text
euler_load: 219324.542246
secant_yield_stress: 138.94493504
plate_k_compression: k=4.13444444444 m=2
k_sway: 1.31727510263
euler_load_single: 219324.578125
error: status=257 kind=invalid_input field=e
```

## Functions

Use `result = ricemath.stability.function(arguments)` to get an error when an input is wrong. Use `[result, err] = ricemath.stability.function(arguments)` to get the error as a value. On success `err` is `[]`. On an error, `result` is `[]`. One bad element makes the whole result `[]`. Use one set of units for all inputs. Examples use N and mm.

Input class and size: each input is a full real `double` or `single` array. Arrays of different sizes expand if each size is 1 or equal, as in MATLAB arithmetic. The result has the expanded size. Other classes, such as integers, complex numbers and sparse arrays, give the error `ricemath:stability:invalid_input`.

- [`ricemath.stability.amplification_end_moments`](#amplification_end_moments)
- [`ricemath.stability.amplification_fixed_point_load`](#amplification_fixed_point_load)
- [`ricemath.stability.amplification_fixed_uniform_end`](#amplification_fixed_uniform_end)
- [`ricemath.stability.amplification_fixed_uniform_mid`](#amplification_fixed_uniform_mid)
- [`ricemath.stability.amplification_point_load`](#amplification_point_load)
- [`ricemath.stability.amplification_uniform_load`](#amplification_uniform_load)
- [`ricemath.stability.deflection_amplification_fixed_point_load`](#deflection_amplification_fixed_point_load)
- [`ricemath.stability.deflection_amplification_fixed_uniform_load`](#deflection_amplification_fixed_uniform_load)
- [`ricemath.stability.deflection_amplification_point_load`](#deflection_amplification_point_load)
- [`ricemath.stability.deflection_amplification_uniform_load`](#deflection_amplification_uniform_load)
- [`ricemath.stability.euler_load`](#euler_load)
- [`ricemath.stability.euler_load_foundation`](#euler_load_foundation)
- [`ricemath.stability.euler_slenderness`](#euler_slenderness)
- [`ricemath.stability.euler_stress`](#euler_stress)
- [`ricemath.stability.flexural_torsional_load`](#flexural_torsional_load)
- [`ricemath.stability.flexural_torsional_symmetric`](#flexural_torsional_symmetric)
- [`ricemath.stability.g_for_k_braced`](#g_for_k_braced)
- [`ricemath.stability.g_for_k_sway`](#g_for_k_sway)
- [`ricemath.stability.johnson_stress`](#johnson_stress)
- [`ricemath.stability.johnson_transition`](#johnson_transition)
- [`ricemath.stability.k_braced`](#k_braced)
- [`ricemath.stability.k_sway`](#k_sway)
- [`ricemath.stability.ltb_length`](#ltb_length)
- [`ricemath.stability.ltb_moment`](#ltb_moment)
- [`ricemath.stability.ltb_moment_monosymmetric`](#ltb_moment_monosymmetric)
- [`ricemath.stability.plate_critical_stress`](#plate_critical_stress)
- [`ricemath.stability.plate_k_biaxial`](#plate_k_biaxial)
- [`ricemath.stability.plate_k_compression`](#plate_k_compression)
- [`ricemath.stability.plate_k_compression_clamped`](#plate_k_compression_clamped)
- [`ricemath.stability.plate_k_compression_free_edge`](#plate_k_compression_free_edge)
- [`ricemath.stability.rankine_stress`](#rankine_stress)
- [`ricemath.stability.secant_max_stress`](#secant_max_stress)
- [`ricemath.stability.secant_max_stress_unequal`](#secant_max_stress_unequal)
- [`ricemath.stability.secant_yield_stress`](#secant_yield_stress)
- [`ricemath.stability.secant_yield_stress_unequal`](#secant_yield_stress_unequal)
- [`ricemath.stability.stability_functions`](#stability_functions)
- [`ricemath.stability.stepped_column_factor`](#stepped_column_factor)
- [`ricemath.stability.tangent_modulus`](#tangent_modulus)
- [`ricemath.stability.tangent_modulus_stress`](#tangent_modulus_stress)
- [`ricemath.stability.torsional_load`](#torsional_load)
- [`ricemath.stability.version`](#version)

### `amplification_end_moments`

- **In plain words:** Tells you by how much a compression force makes the bending of a column grow, when moments act at the two ends.
- **Call:** `result = ricemath.stability.amplification_end_moments(p, beta)` or `[result, err] = ricemath.stability.amplification_end_moments(p, beta)`. Use `single` inputs to call the single precision function.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | real `double` or `single` array | none | compression force over the Euler force | Finite, 0 or more, and below 1 |
| `beta` | real `double` or `single` array | none | ratio of the two end moments | Finite, from -1 to 1 |

- **Result:** The factor by which the bending grows (no unit). It is a numeric array with the size of the expanded inputs. It is `single` when any input is `single`, else `double`.
- **Errors:**

- `ricemath:stability:invalid_input`: `p` is below 0, is 1 or more, or is not finite. Correct the input.
- `ricemath:stability:not_finite`: the result is too large for the number type. Use smaller inputs or double precision.

- **Example:**

```matlab
fprintf('%.12g\n', ricemath.stability.amplification_end_moments(0.5, 0.5));
```

Printed result:

```text
1.71201758361
```

- **Method:** A closed formula from the beam-column equation for pinned ends.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-stability/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-stability/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

### `amplification_fixed_point_load`

- **In plain words:** Tells you by how much a compression force makes the bending of a column grow, when both ends are fixed and one sideways load acts at mid-span.
- **Call:** `result = ricemath.stability.amplification_fixed_point_load(p)` or `[result, err] = ricemath.stability.amplification_fixed_point_load(p)`. Use `single` inputs to call the single precision function.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | real `double` or `single` array | no unit | compression force over the Euler force of the column | Finite, 0 or more, and below 4. |

- **Result:** The factor by which the bending grows (no unit). It is a numeric array with the size of the expanded inputs. It is `single` when any input is `single`, else `double`.
- **Errors:**

- `ricemath:stability:invalid_input`: `p` is below 0, is 4 or more, or is not finite. Correct that input.
- `ricemath:stability:not_finite`: the result is too large for the type. Use smaller values.

- **Example:**

```matlab
fprintf('%.12g\n', ricemath.stability.amplification_fixed_point_load(1.0));
```

Printed result:

```text
1.27323954474
```

- **Method:** A closed formula from the beam-column equation.

### `amplification_fixed_uniform_end`

- **In plain words:** Tells you by how much a compression force makes the bending at the ends of a column grow, when both ends are fixed and the sideways load is spread along the column.
- **Call:** `result = ricemath.stability.amplification_fixed_uniform_end(p)` or `[result, err] = ricemath.stability.amplification_fixed_uniform_end(p)`. Use `single` inputs to call the single precision function.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | real `double` or `single` array | no unit | compression force over the Euler force of the column | Finite, 0 or more, and below 4. |

- **Result:** The factor by which the bending at the ends grows (no unit). It is a numeric array with the size of the expanded inputs. It is `single` when any input is `single`, else `double`.
- **Errors:**

- `ricemath:stability:invalid_input`: `p` is below 0, is 4 or more, or is not finite. Correct that input.
- `ricemath:stability:not_finite`: the result is too large for the type. Use smaller values.

- **Example:**

```matlab
fprintf('%.12g\n', ricemath.stability.amplification_fixed_uniform_end(1.0));
```

Printed result:

```text
1.21585420371
```

- **Method:** A closed formula from the beam-column equation.

### `amplification_fixed_uniform_mid`

- **In plain words:** Tells you by how much a compression force makes the bending at mid-span of a column grow, when both ends are fixed and the sideways load is spread along the column.
- **Call:** `result = ricemath.stability.amplification_fixed_uniform_mid(p)` or `[result, err] = ricemath.stability.amplification_fixed_uniform_mid(p)`. Use `single` inputs to call the single precision function.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | real `double` or `single` array | no unit | compression force over the Euler force of the column | Finite, 0 or more, and below 4. |

- **Result:** The factor by which the bending at mid-span grows (no unit). It is a numeric array with the size of the expanded inputs. It is `single` when any input is `single`, else `double`.
- **Errors:**

- `ricemath:stability:invalid_input`: `p` is below 0, is 4 or more, or is not finite. Correct that input.
- `ricemath:stability:not_finite`: the result is too large for the type. Use smaller values.

- **Example:**

```matlab
fprintf('%.12g\n', ricemath.stability.amplification_fixed_uniform_mid(1.0));
```

Printed result:

```text
1.38801022679
```

- **Method:** A closed formula from the beam-column equation.

### `amplification_point_load`

- **In plain words:** Tells you by how much a compression force makes the bending of a column grow, when one sideways load acts at mid-span.
- **Call:** `result = ricemath.stability.amplification_point_load(p)` or `[result, err] = ricemath.stability.amplification_point_load(p)`. Use `single` inputs to call the single precision function.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | real `double` or `single` array | none | compression force over the Euler force | Finite, 0 or more, and below 1 |

- **Result:** The factor by which the bending grows (no unit). It is a numeric array with the size of the expanded inputs. It is `single` when any input is `single`, else `double`.
- **Errors:**

- `ricemath:stability:invalid_input`: `p` is below 0, is 1 or more, or is not finite. Correct the input.
- `ricemath:stability:not_finite`: the result is too large for the number type. Use smaller inputs or double precision.

- **Example:**

```matlab
fprintf('%.12g\n', ricemath.stability.amplification_point_load(0.5));
```

Printed result:

```text
1.81682812714
```

- **Method:** A closed formula from the beam-column equation for pinned ends.

### `amplification_uniform_load`

- **In plain words:** Tells you by how much a compression force makes the bending of a column grow, when the sideways load is spread along the column.
- **Call:** `result = ricemath.stability.amplification_uniform_load(p)` or `[result, err] = ricemath.stability.amplification_uniform_load(p)`. Use `single` inputs to call the single precision function.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | real `double` or `single` array | none | compression force over the Euler force of the column | Finite, 0 or more, and below 1 |

- **Result:** The factor by which the bending grows (no unit). It is a numeric array with the size of the expanded inputs. It is `single` when any input is `single`, else `double`.
- **Errors:**

- `ricemath:stability:invalid_input`: `p` is below 0, is 1 or more, or is not finite. Correct the input.
- `ricemath:stability:not_finite`: the result is too large for the number type. Use smaller inputs or double precision.

- **Example:**

```matlab
fprintf('%.12g\n', ricemath.stability.amplification_uniform_load(0.5));
```

Printed result:

```text
2.02994462912
```

- **Method:** A closed formula from the beam-column equation for pinned ends.

### `deflection_amplification_fixed_point_load`

- **In plain words:** Tells you by how much a compression force makes the sideways deflection of a column grow, when both ends are fixed and one sideways load acts at mid-span.
- **Call:** `result = ricemath.stability.deflection_amplification_fixed_point_load(p)` or `[result, err] = ricemath.stability.deflection_amplification_fixed_point_load(p)`. Use `single` inputs to call the single precision function.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | real `double` or `single` array | no unit | compression force over the Euler force of the column | Finite, 0 or more, and below 4. |

- **Result:** The factor by which the sideways deflection grows (no unit). It is a numeric array with the size of the expanded inputs. It is `single` when any input is `single`, else `double`.
- **Errors:**

- `ricemath:stability:invalid_input`: `p` is below 0, is 4 or more, or is not finite. Correct that input.
- `ricemath:stability:not_finite`: the result is too large for the type. Use smaller values.

- **Example:**

```matlab
fprintf('%.12g\n', ricemath.stability.deflection_amplification_fixed_point_load(1.0));
```

Printed result:

```text
1.32887779634
```

- **Method:** A closed formula from the beam-column equation.

### `deflection_amplification_fixed_uniform_load`

- **In plain words:** Tells you by how much a compression force makes the sideways deflection of a column grow, when both ends are fixed and the sideways load is spread along the column.
- **Call:** `result = ricemath.stability.deflection_amplification_fixed_uniform_load(p)` or `[result, err] = ricemath.stability.deflection_amplification_fixed_uniform_load(p)`. Use `single` inputs to call the single precision function.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | real `double` or `single` array | no unit | compression force over the Euler force of the column | Finite, 0 or more, and below 4. |

- **Result:** The factor by which the sideways deflection grows (no unit). It is a numeric array with the size of the expanded inputs. It is `single` when any input is `single`, else `double`.
- **Errors:**

- `ricemath:stability:invalid_input`: `p` is below 0, is 4 or more, or is not finite. Correct that input.
- `ricemath:stability:not_finite`: the result is too large for the type. Use smaller values.

- **Example:**

```matlab
fprintf('%.12g\n', ricemath.stability.deflection_amplification_fixed_uniform_load(1.0));
```

Printed result:

```text
1.32887779634
```

- **Method:** A closed formula from the beam-column equation.

### `deflection_amplification_point_load`

- **In plain words:** Tells you by how much a compression force makes the sideways deflection of a column grow, when the ends are pinned and one sideways load acts at mid-span.
- **Call:** `result = ricemath.stability.deflection_amplification_point_load(p)` or `[result, err] = ricemath.stability.deflection_amplification_point_load(p)`. Use `single` inputs to call the single precision function.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | real `double` or `single` array | no unit | compression force over the Euler force of the column | Finite, 0 or more, and below 1. |

- **Result:** The factor by which the sideways deflection grows (no unit). It is a numeric array with the size of the expanded inputs. It is `single` when any input is `single`, else `double`.
- **Errors:**

- `ricemath:stability:invalid_input`: `p` is below 0, is 1 or more, or is not finite. Correct that input.
- `ricemath:stability:not_finite`: the result is too large for the type. Use smaller values.

- **Example:**

```matlab
fprintf('%.12g\n', ricemath.stability.deflection_amplification_point_load(0.5));
```

Printed result:

```text
1.98628782418
```

- **Method:** A closed formula from the beam-column equation.

### `deflection_amplification_uniform_load`

- **In plain words:** Tells you by how much a compression force makes the sideways deflection of a column grow, when the ends are pinned and the sideways load is spread along the column.
- **Call:** `result = ricemath.stability.deflection_amplification_uniform_load(p)` or `[result, err] = ricemath.stability.deflection_amplification_uniform_load(p)`. Use `single` inputs to call the single precision function.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | real `double` or `single` array | no unit | compression force over the Euler force of the column | Finite, 0 or more, and below 1. |

- **Result:** The factor by which the sideways deflection grows (no unit). It is a numeric array with the size of the expanded inputs. It is `single` when any input is `single`, else `double`.
- **Errors:**

- `ricemath:stability:invalid_input`: `p` is below 0, is 1 or more, or is not finite. Correct that input.
- `ricemath:stability:not_finite`: the result is too large for the type. Use smaller values.

- **Example:**

```matlab
fprintf('%.12g\n', ricemath.stability.deflection_amplification_uniform_load(0.5));
```

Printed result:

```text
2.00362001104
```

- **Method:** A closed formula from the beam-column equation.

### `euler_load`

- **In plain words:** Tells you the force at which a long, thin, straight column starts to bend sideways. You need it when you check that a column is not too slim for its load.
- **Call:** `result = ricemath.stability.euler_load(e, i, l_eff)` or `[result, err] = ricemath.stability.euler_load(e, i, l_eff)`. Use `single` inputs to call the single precision function.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | real `double` or `single` array | for example Pa | elastic modulus of the material, a stress | Finite, above 0 |
| `i` | real `double` or `single` array | length to the power 4 | second moment of area of the cross-section | Finite, above 0 |
| `l_eff` | real `double` or `single` array | length | effective length of the column | Finite, above 0 |

- **Result:** The critical force, in the force unit that fits `e` and the lengths. It is a numeric array with the size of the expanded inputs. It is `single` when any input is `single`, else `double`.
- **Errors:**

- `ricemath:stability:invalid_input`: `e`, `i` or `l_eff` is not finite or is 0 or less. Correct the input.
- `ricemath:stability:not_finite`: the result is too large for the number type. Use smaller inputs or double precision.

- **Example:**

```matlab
fprintf('%.12g\n', ricemath.stability.euler_load(200000, 1000000, 3000));
```

Printed result:

```text
219324.542246
```

- **Method:** Euler's elastic buckling formula: pi squared times stiffness over effective length squared.

### `euler_load_foundation`

- **In plain words:** Tells you the force at which a column that rests on an elastic bed starts to bend, and how many half waves the bent shape has. The bed can be soil or a row of springs along the column.
- **Call:** `s = ricemath.stability.euler_load_foundation(e, i, l, k_f)` or `[s, err] = ricemath.stability.euler_load_foundation(e, i, l, k_f)`. Use `single` inputs to call the single precision function.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | real `double` or `single` array | stress | elastic modulus | Finite, above 0. |
| `i` | real `double` or `single` array | length to the power 4 | second moment of area | Finite, above 0. |
| `l` | real `double` or `single` array | length | length of the column | Finite, above 0. |
| `k_f` | real `double` or `single` array | force per length squared | stiffness of the bed | Finite, 0 or more. |

- **Result:** Two numbers. Field `out_k` is the critical force (force). Field `out_m` is the number of half waves (no unit). In MATLAB and Octave the result is a scalar struct. Each field has the size of the expanded inputs.
- **Errors:**

- `ricemath:stability:invalid_input`: `e`, `i` or `l` is 0 or less; `k_f` is below 0; an input is not finite. Correct that input.
- `ricemath:stability:not_finite`: the result is too large for the type. Use smaller values.

- **Example:**

```matlab
r = ricemath.stability.euler_load_foundation(200000.0, 1000000.0, 3000.0, 0.5); fprintf('%.12g %.12g\n', r.out_k, r.out_m);
```

Printed result:

```text
675269.868637 1
```

- **Method:** Tries whole numbers of half waves and takes the one with the lowest force.

### `euler_slenderness`

- **In plain words:** Tells you how slim a column may be before a given stress makes it bend sideways. It is the reverse of `euler_stress`.
- **Call:** `result = ricemath.stability.euler_slenderness(e, stress)` or `[result, err] = ricemath.stability.euler_slenderness(e, stress)`. Use `single` inputs to call the single precision function.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | real `double` or `single` array | stress | elastic modulus | Finite, above 0 |
| `stress` | real `double` or `single` array | same unit system as the other inputs | target stress, same unit as `e` | Finite, above 0 |

- **Result:** The slenderness (no unit). It is a numeric array with the size of the expanded inputs. It is `single` when any input is `single`, else `double`.
- **Errors:**

- `ricemath:stability:invalid_input`: `e` or `stress` is not finite or is 0 or less. Correct the input.
- `ricemath:stability:not_finite`: the result is too large for the number type. Use smaller inputs or double precision.

- **Example:**

```matlab
fprintf('%.12g\n', ricemath.stability.euler_slenderness(200000, 138.94493504));
```

Printed result:

```text
119.191012904
```

- **Method:** Solves the Euler stress formula for the slenderness.

### `euler_stress`

- **In plain words:** Tells you the stress at which a column of a given slenderness starts to bend sideways. Use it when you know the slenderness and not the section.
- **Call:** `result = ricemath.stability.euler_stress(e, slenderness)` or `[result, err] = ricemath.stability.euler_stress(e, slenderness)`. Use `single` inputs to call the single precision function.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | real `double` or `single` array | stress | elastic modulus | Finite, above 0 |
| `slenderness` | real `double` or `single` array | none | effective length divided by radius of gyration | Finite, above 0 |

- **Result:** The critical stress, in the unit of `e`. It is a numeric array with the size of the expanded inputs. It is `single` when any input is `single`, else `double`.
- **Errors:**

- `ricemath:stability:invalid_input`: `e` or `slenderness` is not finite or is 0 or less. Correct the input.
- `ricemath:stability:not_finite`: the result is too large for the number type. Use smaller inputs or double precision.

- **Example:**

```matlab
fprintf('%.12g\n', ricemath.stability.euler_stress(200000, 100));
```

Printed result:

```text
197.392088022
```

- **Method:** Euler stress: pi squared times `e` over slenderness squared.

### `flexural_torsional_load`

- **In plain words:** Tells you the buckling force of a column that bends and twists together, when the section has no line of symmetry.
- **Call:** `result = ricemath.stability.flexural_torsional_load(px, py, pz, x0, y0, r0)` or `[result, err] = ricemath.stability.flexural_torsional_load(px, py, pz, x0, y0, r0)`. Use `single` inputs to call the single precision function.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `px` | real `double` or `single` array | force | Euler force about the first axis | Finite, above 0 |
| `py` | real `double` or `single` array | force | Euler force about the second axis | Finite, above 0 |
| `pz` | real `double` or `single` array | force | force for pure twisting | Finite, above 0 |
| `x0` | real `double` or `single` array | length | shear centre offset in the first direction | Finite; it may be negative |
| `y0` | real `double` or `single` array | length | shear centre offset in the second direction | Finite; it may be negative |
| `r0` | real `double` or `single` array | length | polar radius about the shear centre. Finite, above 0 | Its square must be above `x0` squared plus `y0` squared |

- **Result:** The smallest force at which bending and twisting buckle together. It is a numeric array with the size of the expanded inputs. It is `single` when any input is `single`, else `double`.
- **Errors:**

- `ricemath:stability:invalid_input`: A force or `r0` is 0 or less. Correct the input.
- `ricemath:stability:not_finite`: the result is too large for the number type. Use smaller inputs or double precision.

- **Example:**

```matlab
fprintf('%.12g\n', ricemath.stability.flexural_torsional_load(600000, 500000, 300000, 20, 10, 80));
```

Printed result:

```text
279279.046604
```

- **Method:** Finds the lowest root of the coupled cubic equation by a root search.

### `flexural_torsional_symmetric`

- **In plain words:** Tells you the buckling force of a column that bends and twists together, when the section has one line of symmetry.
- **Call:** `result = ricemath.stability.flexural_torsional_symmetric(py, pz, h)` or `[result, err] = ricemath.stability.flexural_torsional_symmetric(py, pz, h)`. Use `single` inputs to call the single precision function.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `py` | real `double` or `single` array | force | Euler force for bending | Finite, above 0 |
| `pz` | real `double` or `single` array | force | force for pure twisting | Finite, above 0 |
| `h` | real `double` or `single` array | none | shape factor | Above 0 and at most 1 |

- **Result:** The smaller force at which bending and twisting buckle together. It is a numeric array with the size of the expanded inputs. It is `single` when any input is `single`, else `double`.
- **Errors:**

- `ricemath:stability:invalid_input`: `py`, `pz` or `h` is 0 or less. Correct the input.
- `ricemath:stability:not_finite`: the result is too large for the number type. Use smaller inputs or double precision.

- **Example:**

```matlab
fprintf('%.12g\n', ricemath.stability.flexural_torsional_symmetric(500000, 300000, 0.8));
```

Printed result:

```text
250000
```

- **Method:** Solves a quadratic equation and takes the smaller root.

### `g_for_k_braced`

- **In plain words:** Tells you what end stiffness ratio one end of a braced frame column needs to reach a target effective length factor. It is the reverse of `k_braced`.
- **Call:** `result = ricemath.stability.g_for_k_braced(k, gb)` or `[result, err] = ricemath.stability.g_for_k_braced(k, gb)`. Use `single` inputs to call the single precision function.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | real `double` or `single` array | no unit | target effective length factor | Finite, above 0.5 and below 1. |
| `gb` | real `double` or `single` array | no unit | end stiffness ratio of the other end | Finite, above 0. |

- **Result:** The end stiffness ratio of the first end (no unit). It is a numeric array with the size of the expanded inputs. It is `single` when any input is `single`, else `double`.
- **Errors:**

- `ricemath:stability:invalid_input`: `k` is not above 0.5 and below 1; `gb` is 0 or less; an input is not finite; the target cannot be reached with this `gb`. Correct that input.
- `ricemath:stability:not_finite`: the result is too large for the type. Use smaller values.

- **Example:**

```matlab
fprintf('%.12g\n', ricemath.stability.g_for_k_braced(0.8, 1.0));
```

Printed result:

```text
1.54403178987
```

- **Method:** Solves the alignment equation of the braced frame for the stiffness ratio of one end.

### `g_for_k_sway`

- **In plain words:** Tells you what end stiffness ratio one end of a sway frame column needs to reach a target effective length factor. It is the reverse of `k_sway`.
- **Call:** `result = ricemath.stability.g_for_k_sway(k, gb)` or `[result, err] = ricemath.stability.g_for_k_sway(k, gb)`. Use `single` inputs to call the single precision function.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | real `double` or `single` array | no unit | target effective length factor | Finite, above 1. |
| `gb` | real `double` or `single` array | no unit | end stiffness ratio of the other end | Finite, above 0. |

- **Result:** The end stiffness ratio of the first end (no unit). It is a numeric array with the size of the expanded inputs. It is `single` when any input is `single`, else `double`.
- **Errors:**

- `ricemath:stability:invalid_input`: `k` is not above 1; `gb` is 0 or less; an input is not finite; the target cannot be reached with this `gb`. Correct that input.
- `ricemath:stability:not_finite`: the result is too large for the type. Use smaller values.

- **Example:**

```matlab
fprintf('%.12g\n', ricemath.stability.g_for_k_sway(1.5, 1.0));
```

Printed result:

```text
2.46912662474
```

- **Method:** Solves the alignment equation of the sway frame for the stiffness ratio of one end.

### `johnson_stress`

- **In plain words:** Tells you the failure stress of a column of a given slenderness, for short and long columns with one rule. Use it when a column may yield before it bends.
- **Call:** `result = ricemath.stability.johnson_stress(yield_stress, e, slenderness)` or `[result, err] = ricemath.stability.johnson_stress(yield_stress, e, slenderness)`. Use `single` inputs to call the single precision function.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `yield_stress` | real `double` or `single` array | stress | yield stress | Finite, above 0 |
| `e` | real `double` or `single` array | same unit system as the other inputs | elastic modulus, same unit | Finite, above 0 |
| `slenderness` | real `double` or `single` array | same unit system as the other inputs | no unit | Finite, 0 or more |

- **Result:** The stress, in the unit of `yield_stress`. A slenderness of 0 gives the yield stress. It is a numeric array with the size of the expanded inputs. It is `single` when any input is `single`, else `double`.
- **Errors:**

- `ricemath:stability:invalid_input`: `yield_stress` or `e` is 0 or less. Correct the input.
- `ricemath:stability:not_finite`: the result is too large for the number type. Use smaller inputs or double precision.

- **Example:**

```matlab
fprintf('%.12g\n', ricemath.stability.johnson_stress(250, 200000, 60));
```

Printed result:

```text
221.503417101
```

- **Method:** A parabola below the transition slenderness, and the Euler stress above it.

### `johnson_transition`

- **In plain words:** Tells you the slenderness where two column rules meet. Below it the column fails by yielding. Above it the column bends sideways.
- **Call:** `result = ricemath.stability.johnson_transition(yield_stress, e)` or `[result, err] = ricemath.stability.johnson_transition(yield_stress, e)`. Use `single` inputs to call the single precision function.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `yield_stress` | real `double` or `single` array | stress | yield stress | Finite, above 0 |
| `e` | real `double` or `single` array | same unit system as the other inputs | elastic modulus, same unit | Finite, above 0 |

- **Result:** The transition slenderness (no unit). It is a numeric array with the size of the expanded inputs. It is `single` when any input is `single`, else `double`.
- **Errors:**

- `ricemath:stability:invalid_input`: `yield_stress` or `e` is not finite or is 0 or less. Correct the input.
- `ricemath:stability:not_finite`: the result is too large for the number type. Use smaller inputs or double precision.

- **Example:**

```matlab
fprintf('%.12g\n', ricemath.stability.johnson_transition(250, 200000));
```

Printed result:

```text
125.663706144
```

- **Method:** Makes the parabola and the Euler curve meet with the same slope, and gives the slenderness at that point.

### `k_braced`

- **In plain words:** Tells you how long a column behaves, as a share of its real length, when the frame cannot sway. Use the answer with `euler_load`.
- **Call:** `result = ricemath.stability.k_braced(ga, gb)` or `[result, err] = ricemath.stability.k_braced(ga, gb)`. Use `single` inputs to call the single precision function.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ga` | real `double` or `single` array | none | stiffness ratio at one end, the sum of column stiffness over the sum of beam stiffness. Finite, above 0 | Tested from 0.000001 to 1000000 |
| `gb` | real `double` or `single` array | same unit system as the other inputs | same ratio at the other end | Finite, above 0 |

- **Result:** The effective length factor K (no unit). It is a numeric array with the size of the expanded inputs. It is `single` when any input is `single`, else `double`.
- **Errors:**

- `ricemath:stability:invalid_input`: `ga` or `gb` is not finite or is 0 or less. Correct the input.
- `ricemath:stability:not_finite`: the result is too large for the number type. Use smaller inputs or double precision.

- **Example:**

```matlab
fprintf('%.12g\n', ricemath.stability.k_braced(1, 1));
```

Printed result:

```text
0.774265068648
```

- **Method:** Solves the alignment chart equation for a frame that cannot sway, by a root search.

### `k_sway`

- **In plain words:** Tells you how long a column behaves, as a share of its real length, when the frame can sway. The answer is more than 1.
- **Call:** `result = ricemath.stability.k_sway(ga, gb)` or `[result, err] = ricemath.stability.k_sway(ga, gb)`. Use `single` inputs to call the single precision function.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ga` | real `double` or `single` array | none | stiffness ratio at one end. Finite, above 0 | Tested from 0.000001 to 1000000 |
| `gb` | real `double` or `single` array | same unit system as the other inputs | same ratio at the other end | Finite, above 0 |

- **Result:** The effective length factor K (no unit), above 1. It is a numeric array with the size of the expanded inputs. It is `single` when any input is `single`, else `double`.
- **Errors:**

- `ricemath:stability:invalid_input`: `ga` or `gb` is not finite or is 0 or less. Correct the input.
- `ricemath:stability:not_finite`: the result is too large for the number type. Use smaller inputs or double precision.

- **Example:**

```matlab
fprintf('%.12g\n', ricemath.stability.k_sway(1, 1));
```

Printed result:

```text
1.31727510263
```

- **Method:** Solves the alignment chart equation for a frame that can sway, by a root search.

### `ltb_length`

- **In plain words:** Tells you how long a beam may span between side supports before a given moment makes it fall sideways. It is the reverse of `ltb_moment` with both factors at 1.
- **Call:** `result = ricemath.stability.ltb_length(e, g, iy, j, cw, m)` or `[result, err] = ricemath.stability.ltb_length(e, g, iy, j, cw, m)`. Use `single` inputs to call the single precision function.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | real `double` or `single` array | stress | elastic modulus | Finite, above 0 |
| `g` | real `double` or `single` array | stress | shear modulus | Finite, above 0 |
| `iy` | real `double` or `single` array | length to the power 4 | weak axis second moment of area | Finite, above 0 |
| `j` | real `double` or `single` array | length to the power 4 | torsion constant | Finite, above 0 |
| `cw` | real `double` or `single` array | length to the power 6 | warping constant | Finite, 0 or more |
| `m` | real `double` or `single` array | force times length | target moment | Finite, above 0 |

- **Result:** The span (length). It is a numeric array with the size of the expanded inputs. It is `single` when any input is `single`, else `double`.
- **Errors:**

- `ricemath:stability:invalid_input`: `cw` is below 0. Correct the input.
- `ricemath:stability:not_finite`: the result is too large for the number type. Use smaller inputs or double precision.

- **Example:**

```matlab
fprintf('%.12g\n', ricemath.stability.ltb_length(200000, 77000, 5000000, 200000, 50000000000, 100000000));
```

Printed result:

```text
4478.39671538
```

- **Method:** Solves the critical moment formula for the span.

### `ltb_moment`

- **In plain words:** Tells you the bending moment at which a deep, narrow beam twists and falls sideways. You need it when a beam has no side support along its span.
- **Call:** `result = ricemath.stability.ltb_moment(e, g, iy, j, cw, l, k, kw)` or `[result, err] = ricemath.stability.ltb_moment(e, g, iy, j, cw, l, k, kw)`. Use `single` inputs to call the single precision function.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | real `double` or `single` array | stress | elastic modulus | Finite, above 0 |
| `g` | real `double` or `single` array | stress | shear modulus | Finite, above 0 |
| `iy` | real `double` or `single` array | length to the power 4 | second moment of area about the weak axis | Finite, above 0 |
| `j` | real `double` or `single` array | length to the power 4 | torsion constant | Finite, above 0 |
| `cw` | real `double` or `single` array | length to the power 6 | warping constant | Finite, 0 or more |
| `l` | real `double` or `single` array | length | span between side supports | Finite, above 0 |
| `k` | real `double` or `single` array | none | effective length factor for sideways bending | Finite, above 0 |
| `kw` | real `double` or `single` array | none | effective length factor for warping | Finite, above 0 |

- **Result:** The critical moment (force times length). It is a numeric array with the size of the expanded inputs. It is `single` when any input is `single`, else `double`.
- **Errors:**

- `ricemath:stability:invalid_input`: `cw` is below 0. Correct the input.
- `ricemath:stability:not_finite`: the result is too large for the number type. Use smaller inputs or double precision.

- **Example:**

```matlab
fprintf('%.12g\n', ricemath.stability.ltb_moment(200000, 77000, 5000000, 200000, 50000000000, 4000, 1, 1));
```

Printed result:

```text
115345294.029
```

- **Method:** The elastic formula for a beam with equal end moments, with one term for twisting and one for warping.

### `ltb_moment_monosymmetric`

- **In plain words:** Tells you the bending moment at which a beam with unequal flanges twists and falls sideways. Use it when the section has one line of symmetry.
- **Call:** `result = ricemath.stability.ltb_moment_monosymmetric(e, g, iy, j, cw, beta_x, l)` or `[result, err] = ricemath.stability.ltb_moment_monosymmetric(e, g, iy, j, cw, beta_x, l)`. Use `single` inputs to call the single precision function.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | real `double` or `single` array | stress | elastic modulus | Finite, above 0. |
| `g` | real `double` or `single` array | stress | shear modulus | Finite, above 0. |
| `iy` | real `double` or `single` array | length to the power 4 | second moment of area about the weak axis | Finite, above 0. |
| `j` | real `double` or `single` array | length to the power 4 | torsion constant | Finite, above 0. |
| `cw` | real `double` or `single` array | length to the power 6 | warping constant | Finite, 0 or more. |
| `beta_x` | real `double` or `single` array | length | asymmetry length of the section | Finite; it may be negative. A positive value puts the larger flange in compression. |
| `l` | real `double` or `single` array | length | span between side supports | Finite, above 0. |

- **Result:** The critical moment (force times length). It is a numeric array with the size of the expanded inputs. It is `single` when any input is `single`, else `double`.
- **Errors:**

- `ricemath:stability:invalid_input`: `cw` is below 0; `e`, `g`, `iy`, `j` or `l` is 0 or less; an input is not finite. Correct that input.
- `ricemath:stability:not_finite`: the result is too large for the type. Use smaller values.

- **Example:**

```matlab
fprintf('%.12g\n', ricemath.stability.ltb_moment_monosymmetric(200000.0, 77000.0, 1000000.0, 10000.0, 1000000000.0, 50.0, 3000.0));
```

Printed result:

```text
21200864.2423
```

- **Method:** The elastic formula for a beam with one line of symmetry, with a term for the asymmetry of the section.

### `plate_critical_stress`

- **In plain words:** Tells you the stress at which a flat plate starts to buckle, when you know its coefficient, material, thickness and width.
- **Call:** `result = ricemath.stability.plate_critical_stress(k, e, nu, t, b)` or `[result, err] = ricemath.stability.plate_critical_stress(k, e, nu, t, b)`. Use `single` inputs to call the single precision function.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | real `double` or `single` array | none | buckling coefficient | Finite, above 0 |
| `e` | real `double` or `single` array | stress | elastic modulus | Finite, above 0 |
| `nu` | real `double` or `single` array | none | Poisson's ratio of the material, how much it gets thinner when you stretch it | Finite, above -1 and at most 0.5 |
| `t` | real `double` or `single` array | length | plate thickness | Finite, above 0 |
| `b` | real `double` or `single` array | length, same unit as `t` | plate width | Finite, above 0 |

- **Result:** The critical stress, in the unit of `e`. It is a numeric array with the size of the expanded inputs. It is `single` when any input is `single`, else `double`.
- **Errors:**

- `ricemath:stability:invalid_input`: `k`, `e`, `t` or `b` is 0 or less. Correct the input.
- `ricemath:stability:not_finite`: the result is too large for the number type. Use smaller inputs or double precision.

- **Example:**

```matlab
fprintf('%.12g\n', ricemath.stability.plate_critical_stress(4, 200000, 0.3, 10, 500));
```

Printed result:

```text
289.219176589
```

- **Method:** The classic plate buckling formula: `k` times a stiffness term times thickness over width, squared.

### `plate_k_biaxial`

- **In plain words:** Tells you the buckling coefficient of a flat plate that is pushed along its length and also pushed or pulled across its width.
- **Call:** `s = ricemath.stability.plate_k_biaxial(alpha, phi)` or `[s, err] = ricemath.stability.plate_k_biaxial(alpha, phi)`. Use `single` inputs to call the single precision function.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `alpha` | real `double` or `single` array | none | length over width. Finite, above 0 | Tested from 0.1 to 1000000 |
| `phi` | real `double` or `single` array | none | cross stress over length stress. Finite, at most 2 | A negative value means a pull |

- **Result:** Two numbers: the coefficient `k`, and the number of half waves `m` (as a float). In MATLAB and Octave the result is a scalar struct. Field `out_k` is `k`. Field `out_m` is `m` as a floating point number. Each field has the size of the expanded inputs.
- **Errors:**

- `ricemath:stability:invalid_input`: `alpha` is 0 or less. Correct the input.

- **Example:**

```matlab
r = ricemath.stability.plate_k_biaxial(2, 0.5); fprintf('%.12g %.12g\n', r.out_k, r.out_m);
```

Printed result:

```text
2.08333333333 1
```

- **Method:** Takes the lowest coefficient over the whole numbers of half waves, with the cross stress added.

### `plate_k_compression`

- **In plain words:** Tells you the buckling coefficient of a flat rectangular plate that is pushed along its length. Use it before `plate_critical_stress`.
- **Call:** `s = ricemath.stability.plate_k_compression(alpha)` or `[s, err] = ricemath.stability.plate_k_compression(alpha)`. Use `single` inputs to call the single precision function.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `alpha` | real `double` or `single` array | none | length over width of the plate. Finite, above 0 | Tested from 0.1 to 1000000 |

- **Result:** Two numbers: the coefficient `k` (no unit), and the number of half waves `m` of the buckled shape (as a float). In MATLAB and Octave the result is a scalar struct. Field `out_k` is `k`. Field `out_m` is `m` as a floating point number. Each field has the size of the expanded inputs.
- **Errors:**

- `ricemath:stability:invalid_input`: `alpha` is not finite or is 0 or less. Correct the input.

- **Example:**

```matlab
r = ricemath.stability.plate_k_compression(2.4); fprintf('%.12g %.12g\n', r.out_k, r.out_m);
```

Printed result:

```text
4.13444444444 2
```

- **Method:** Takes the lowest coefficient over the whole numbers of half waves, for a plate with simply supported edges.

### `plate_k_compression_clamped`

- **In plain words:** Tells you the buckling coefficient of a plate that is pressed on two opposite edges and clamped on its long sides, and the number of half waves.
- **Call:** `s = ricemath.stability.plate_k_compression_clamped(alpha)` or `[s, err] = ricemath.stability.plate_k_compression_clamped(alpha)`. Use `single` inputs to call the single precision function.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `alpha` | real `double` or `single` array | no unit | plate length over plate width | Finite, above 0. |

- **Result:** Two numbers. Field `out_k` is the buckling coefficient (no unit). Field `out_m` is the number of half waves, as a number (no unit). In MATLAB and Octave the result is a scalar struct. Each field has the size of the expanded inputs.
- **Errors:**

- `ricemath:stability:invalid_input`: `alpha` is 0 or less or is not finite. Correct that input.
- `ricemath:stability:not_finite`: the result is too large for the type. Use smaller values.
- `ricemath:stability:not_converged`: the root search ended before it found a result. Check the inputs; they may be extreme.

- **Example:**

```matlab
r = ricemath.stability.plate_k_compression_clamped(2.4); fprintf('%.12g %.12g\n', r.out_k, r.out_m);
```

Printed result:

```text
7.05521463789 4
```

- **Method:** Solves the buckling equation of the clamped plate for each half-wave count and takes the lowest coefficient.

### `plate_k_compression_free_edge`

- **In plain words:** Tells you the buckling coefficient of a plate that is pressed on two opposite edges, held on one long side and free on the other.
- **Call:** `result = ricemath.stability.plate_k_compression_free_edge(alpha, nu)` or `[result, err] = ricemath.stability.plate_k_compression_free_edge(alpha, nu)`. Use `single` inputs to call the single precision function.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `alpha` | real `double` or `single` array | no unit | plate length over plate width | Finite, above 0. |
| `nu` | real `double` or `single` array | no unit | Poisson's ratio | Finite, 0 or more and at most 0.5. |

- **Result:** The buckling coefficient `k` (no unit). It is a numeric array with the size of the expanded inputs. It is `single` when any input is `single`, else `double`.
- **Errors:**

- `ricemath:stability:invalid_input`: `alpha` is 0 or less; `nu` is outside 0 to 0.5; an input is not finite. Correct that input.
- `ricemath:stability:not_finite`: the result is too large for the type. Use smaller values.
- `ricemath:stability:not_converged`: the root search ended before it found a result. Check the inputs; they may be extreme.

- **Example:**

```matlab
fprintf('%.12g\n', ricemath.stability.plate_k_compression_free_edge(2.4, 0.3));
```

Printed result:

```text
0.593828938529
```

- **Method:** Finds the lowest root of the buckling equation of the plate with one free edge.

### `rankine_stress`

- **In plain words:** Tells you the failure stress of a column by a second rule. This rule blends yielding and sideways bending in one smooth curve.
- **Call:** `result = ricemath.stability.rankine_stress(yield_stress, e, slenderness)` or `[result, err] = ricemath.stability.rankine_stress(yield_stress, e, slenderness)`. Use `single` inputs to call the single precision function.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `yield_stress` | real `double` or `single` array | stress | yield stress | Finite, above 0 |
| `e` | real `double` or `single` array | same unit system as the other inputs | elastic modulus, same unit | Finite, above 0 |
| `slenderness` | real `double` or `single` array | same unit system as the other inputs | no unit | Finite, 0 or more |

- **Result:** The stress, in the unit of `yield_stress`. A slenderness of 0 gives the yield stress. It is a numeric array with the size of the expanded inputs. It is `single` when any input is `single`, else `double`.
- **Errors:**

- `ricemath:stability:invalid_input`: `yield_stress` or `e` is 0 or less. Correct the input.
- `ricemath:stability:not_finite`: the result is too large for the number type. Use smaller inputs or double precision.

- **Example:**

```matlab
fprintf('%.12g\n', ricemath.stability.rankine_stress(250, 200000, 100));
```

Printed result:

```text
110.301508066
```

- **Method:** Combines the yield stress and the Euler stress as the reverse of the sum of their reverses.

### `secant_max_stress`

- **In plain words:** Tells you the largest stress in a column when the load does not push exactly on the centre line. Use it to see how much a small offset adds to the stress.
- **Call:** `result = ricemath.stability.secant_max_stress(sigma, e, slenderness, ecc)` or `[result, err] = ricemath.stability.secant_max_stress(sigma, e, slenderness, ecc)`. Use `single` inputs to call the single precision function.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sigma` | real `double` or `single` array | stress | average stress, force over area | Finite, 0 or more, and below the Euler stress of the column |
| `e` | real `double` or `single` array | same unit system as the other inputs | elastic modulus, same unit | Finite, above 0 |
| `slenderness` | real `double` or `single` array | none | effective length over radius of gyration | Finite, above 0 |
| `ecc` | real `double` or `single` array | none | offset ratio, offset times distance to the edge over radius of gyration squared | Finite, 0 or more |

- **Result:** The largest stress, in the unit of `sigma`. It is a numeric array with the size of the expanded inputs. It is `single` when any input is `single`, else `double`.
- **Errors:**

- `ricemath:stability:invalid_input`: `sigma` is below 0, or is at or above the Euler stress. Correct the input.
- `ricemath:stability:not_finite`: the result is too large for the number type. Use smaller inputs or double precision.

- **Example:**

```matlab
fprintf('%.12g\n', ricemath.stability.secant_max_stress(138.94493504, 200000, 100, 0.2));
```

Printed result:

```text
249.999999999
```

- **Method:** The secant formula of a column with pinned ends and an offset load.

### `secant_max_stress_unequal`

- **In plain words:** Tells you the largest stress in a column when the load is offset by different amounts at the two ends. Use it when the load does not push at the same distance from the centre line at both ends.
- **Call:** `result = ricemath.stability.secant_max_stress_unequal(sigma, e, slenderness, ecc_a, ecc_b)` or `[result, err] = ricemath.stability.secant_max_stress_unequal(sigma, e, slenderness, ecc_a, ecc_b)`. Use `single` inputs to call the single precision function.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sigma` | real `double` or `single` array | stress | average stress, force over area | Finite, 0 or more, and below the Euler stress. |
| `e` | real `double` or `single` array | stress | elastic modulus | Finite, above 0. |
| `slenderness` | real `double` or `single` array | no unit | effective length over radius of gyration | Finite, above 0. |
| `ecc_a` | real `double` or `single` array | no unit | offset ratio at end A | Finite; its size is at most `ecc_b`; it may be negative. |
| `ecc_b` | real `double` or `single` array | no unit | offset ratio at end B | Finite, 0 or more. |

- **Result:** The largest compressive stress, in the unit of `sigma`. It is a numeric array with the size of the expanded inputs. It is `single` when any input is `single`, else `double`.
- **Errors:**

- `ricemath:stability:invalid_input`: `sigma` is below 0 or not below the Euler stress; `e` or `slenderness` is 0 or less; `ecc_b` is below 0; the size of `ecc_a` is above `ecc_b`; an input is not finite. Correct that input.
- `ricemath:stability:not_finite`: the result is too large for the type. Use smaller values.

- **Example:**

```matlab
fprintf('%.12g\n', ricemath.stability.secant_max_stress_unequal(100.0, 200000.0, 100.0, 0.1, 0.2));
```

Printed result:

```text
134.73742466
```

- **Method:** The secant formula with a different offset at each end. It uses the plain secant formula when the two offsets are equal.

### `secant_yield_stress`

- **In plain words:** Tells you the average stress at which an offset column first starts to yield (the material starts to deform for good). It is the reverse of `secant_max_stress`.
- **Call:** `result = ricemath.stability.secant_yield_stress(yield_stress, e, slenderness, ecc)` or `[result, err] = ricemath.stability.secant_yield_stress(yield_stress, e, slenderness, ecc)`. Use `single` inputs to call the single precision function.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `yield_stress` | real `double` or `single` array | stress | yield stress of the material | Finite, above 0 |
| `e` | real `double` or `single` array | same unit system as the other inputs | elastic modulus, same unit | Finite, above 0 |
| `slenderness` | real `double` or `single` array | same unit system as the other inputs | no unit | Finite, above 0 |
| `ecc` | real `double` or `single` array | none | offset ratio, as for `secant_max_stress` | Finite, above 0 |

- **Result:** The average stress at first yield, in the unit of `yield_stress`. It is a numeric array with the size of the expanded inputs. It is `single` when any input is `single`, else `double`.
- **Errors:**

- `ricemath:stability:invalid_input`: An input is not finite or is 0 or less. Correct the input.
- `ricemath:stability:not_finite`: the result is too large for the number type. Use smaller inputs or double precision.

- **Example:**

```matlab
fprintf('%.12g\n', ricemath.stability.secant_yield_stress(250, 200000, 100, 0.2));
```

Printed result:

```text
138.94493504
```

- **Method:** Searches by bisection for the stress at which the largest stress equals the yield stress.

### `secant_yield_stress_unequal`

- **In plain words:** Tells you the average stress at which the largest stress of a column with different end offsets reaches the yield stress.
- **Call:** `result = ricemath.stability.secant_yield_stress_unequal(yield_stress, e, slenderness, ecc_a, ecc_b)` or `[result, err] = ricemath.stability.secant_yield_stress_unequal(yield_stress, e, slenderness, ecc_a, ecc_b)`. Use `single` inputs to call the single precision function.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `yield_stress` | real `double` or `single` array | stress | yield stress | Finite, above 0. |
| `e` | real `double` or `single` array | stress | elastic modulus | Finite, above 0. |
| `slenderness` | real `double` or `single` array | no unit | effective length over radius of gyration | Finite, above 0. |
| `ecc_a` | real `double` or `single` array | no unit | offset ratio at end A | Finite; its size is at most `ecc_b`; it may be negative. |
| `ecc_b` | real `double` or `single` array | no unit | offset ratio at end B | Finite, 0 or more. |

- **Result:** The average stress at first yield, in the unit of `yield_stress`. It is a numeric array with the size of the expanded inputs. It is `single` when any input is `single`, else `double`.
- **Errors:**

- `ricemath:stability:invalid_input`: `yield_stress`, `e` or `slenderness` is 0 or less; `ecc_b` is below 0; the size of `ecc_a` is above `ecc_b`; an input is not finite. Correct that input.
- `ricemath:stability:not_finite`: the result is too large for the type. Use smaller values.
- `ricemath:stability:not_converged`: the root search ended before it found a result. Check the inputs; they may be extreme.

- **Example:**

```matlab
fprintf('%.12g\n', ricemath.stability.secant_yield_stress_unequal(250.0, 200000.0, 100.0, 0.1, 0.2));
```

Printed result:

```text
146.8688607
```

- **Method:** Searches by bisection for the average stress at which the largest stress equals the yield stress.

### `stability_functions`

- **In plain words:** Tells you the two stiffness numbers of a beam that carries a compression force. They change the stiffness of a member in a frame analysis when it is loaded in compression.
- **Call:** `s = ricemath.stability.stability_functions(p)` or `[s, err] = ricemath.stability.stability_functions(p)`. Use `single` inputs to call the single precision function.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | real `double` or `single` array | no unit | compression force over the Euler force | Finite, 0 or more, and below 4. |

- **Result:** Two numbers. Field `out_k` is `s`, the first stability function. Field `out_m` is `c`, the second one (no unit). In MATLAB and Octave the result is a scalar struct. Each field has the size of the expanded inputs.
- **Errors:**

- `ricemath:stability:invalid_input`: `p` is below 0, is 4 or more, or is not finite; or a result is not finite. Correct that input.

- **Example:**

```matlab
r = ricemath.stability.stability_functions(0.5); fprintf('%.12g %.12g\n', r.out_k, r.out_m);
```

Printed result:

```text
3.29446547431 2.19364588102
```

- **Method:** Closed formulas with sine and cosine of the load ratio; a series avoids loss of digits for small arguments.

### `stepped_column_factor`

- **In plain words:** Tells you by what factor you must multiply the force pattern of a column made of two segments of different stiffness to reach its buckling load. Use it for a column that has a thicker part and a thinner part.
- **Call:** `result = ricemath.stability.stepped_column_factor(e, i1, l1, n1, i2, l2, n2)` or `[result, err] = ricemath.stability.stepped_column_factor(e, i1, l1, n1, i2, l2, n2)`. Use `single` inputs to call the single precision function.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | real `double` or `single` array | stress | elastic modulus | Finite, above 0. |
| `i1` | real `double` or `single` array | length to the power 4 | second moment of area of segment 1 | Finite, above 0. |
| `l1` | real `double` or `single` array | length | length of segment 1 | Finite, above 0. |
| `n1` | real `double` or `single` array | force | axial force in segment 1 | Finite, above 0. |
| `i2` | real `double` or `single` array | length to the power 4 | second moment of area of segment 2 | Finite, above 0. |
| `l2` | real `double` or `single` array | length | length of segment 2 | Finite, above 0. |
| `n2` | real `double` or `single` array | force | axial force in segment 2 | Finite, above 0. |

- **Result:** The factor (no unit). Multiply `n1` and `n2` by it to get the buckling forces. It is a numeric array with the size of the expanded inputs. It is `single` when any input is `single`, else `double`.
- **Errors:**

- `ricemath:stability:invalid_input`: An input is 0 or less or is not finite. Correct that input.
- `ricemath:stability:not_finite`: the result is too large for the type. Use smaller values.
- `ricemath:stability:not_converged`: the root search ended before it found a result. Check the inputs; they may be extreme.

- **Example:**

```matlab
fprintf('%.12g\n', ricemath.stability.stepped_column_factor(200000.0, 1000000.0, 1500.0, 1000.0, 500000.0, 1500.0, 1000.0));
```

Printed result:

```text
45.9385088164
```

- **Method:** Finds the first root of the buckling condition of the two segments by a root search.

### `tangent_modulus`

- **In plain words:** Tells you how stiff a material is at a given stress, when its stress-strain curve bends. Steel and aluminium without a clear yield point behave like this.
- **Call:** `result = ricemath.stability.tangent_modulus(e, sigma_02, n, sigma)` or `[result, err] = ricemath.stability.tangent_modulus(e, sigma_02, n, sigma)`. Use `single` inputs to call the single precision function.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | real `double` or `single` array | stress | elastic modulus | Finite, above 0. |
| `sigma_02` | real `double` or `single` array | stress | stress at 0.2 percent permanent strain | Finite, above 0. |
| `n` | real `double` or `single` array | no unit | shape number of the curve | Finite, above 1. |
| `sigma` | real `double` or `single` array | stress | stress at which you want the stiffness | Finite, 0 or more. |

- **Result:** The tangent modulus, in the unit of `e`. At `sigma` = 0 it equals `e`. It is a numeric array with the size of the expanded inputs. It is `single` when any input is `single`, else `double`.
- **Errors:**

- `ricemath:stability:invalid_input`: `e` or `sigma_02` is 0 or less; `n` is 1 or less; `sigma` is below 0; an input is not finite. Correct that input.
- `ricemath:stability:not_finite`: the result is too large for the type. Use smaller values.

- **Example:**

```matlab
fprintf('%.12g\n', ricemath.stability.tangent_modulus(200000.0, 250.0, 10.0, 200.0));
```

Printed result:

```text
63542.8241628
```

- **Method:** The tangent of a Ramberg-Osgood stress-strain curve.

### `tangent_modulus_stress`

- **In plain words:** Tells you the stress at which a column of a given slenderness starts to bend sideways, when the material stiffness falls as the stress grows.
- **Call:** `result = ricemath.stability.tangent_modulus_stress(e, sigma_02, n, slenderness)` or `[result, err] = ricemath.stability.tangent_modulus_stress(e, sigma_02, n, slenderness)`. Use `single` inputs to call the single precision function.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | real `double` or `single` array | stress | elastic modulus | Finite, above 0. |
| `sigma_02` | real `double` or `single` array | stress | stress at 0.2 percent permanent strain | Finite, above 0. |
| `n` | real `double` or `single` array | no unit | shape number of the curve | Finite, above 1. |
| `slenderness` | real `double` or `single` array | no unit | effective length over radius of gyration | Finite, above 0. |

- **Result:** The critical stress, in the unit of `e`. It is a numeric array with the size of the expanded inputs. It is `single` when any input is `single`, else `double`.
- **Errors:**

- `ricemath:stability:invalid_input`: `e`, `sigma_02` or `slenderness` is 0 or less; `n` is 1 or less; an input is not finite. Correct that input.
- `ricemath:stability:not_finite`: the result is too large for the type. Use smaller values.
- `ricemath:stability:not_converged`: the root search ended before it found a result. Check the inputs; they may be extreme.

- **Example:**

```matlab
fprintf('%.12g\n', ricemath.stability.tangent_modulus_stress(200000.0, 250.0, 10.0, 60.0));
```

Printed result:

```text
196.072948791
```

- **Method:** Searches by bisection for the stress at which the Euler stress with the tangent modulus equals the stress.

### `torsional_load`

- **In plain words:** Tells you the force at which a thin open section, such as an angle or a channel, starts to twist along its length.
- **Call:** `result = ricemath.stability.torsional_load(e, g, j, cw, l_z, r0)` or `[result, err] = ricemath.stability.torsional_load(e, g, j, cw, l_z, r0)`. Use `single` inputs to call the single precision function.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | real `double` or `single` array | stress | elastic modulus | Finite, above 0 |
| `g` | real `double` or `single` array | stress | shear modulus | Finite, above 0 |
| `j` | real `double` or `single` array | length to the power 4 | torsion constant | Finite, above 0 |
| `cw` | real `double` or `single` array | length to the power 6 | warping constant | Finite, 0 or more |
| `l_z` | real `double` or `single` array | length | effective length for twisting | Finite, above 0 |
| `r0` | real `double` or `single` array | length | polar radius of gyration about the shear centre | Finite, above 0 |

- **Result:** The force at which twisting starts. It is a numeric array with the size of the expanded inputs. It is `single` when any input is `single`, else `double`.
- **Errors:**

- `ricemath:stability:invalid_input`: `cw` is below 0. Correct the input.
- `ricemath:stability:not_finite`: the result is too large for the number type. Use smaller inputs or double precision.

- **Example:**

```matlab
fprintf('%.12g\n', ricemath.stability.torsional_load(200000, 77000, 100000, 1000000000, 3000, 60));
```

Printed result:

```text
2199812.37285
```

- **Method:** Adds the twist stiffness of the section and its warping stiffness, then divides by the polar radius squared.

### `version`

- **Call:** `v = ricemath.stability.version()`. It has one output.
- **Inputs:** none.
- **Result:** a character vector with the version of the C library, for example `0.1.2`.
- **Errors:** none that you can correct.
- **Method:** it returns the version string of the C library.

## Measured inputs

The [guide on numbers with an uncertainty](https://github.com/ricemath/ricemath-stability/blob/main/docs/guide/numbers-with-an-uncertainty.md) shows the plain call and the uncertain call side by side. The plain call does not change.

A function that has a plain call also takes measured inputs. Pass a scalar struct with the fields `value` and `std_dev` in place of a number, in the same argument position. Numbers and structs can be mixed. A plain number is exact and adds no uncertainty. The function name does not change. The `std_dev` is in the same unit as the `value` (N, mm or MPa in the examples of this page). A struct array is refused: pass one scalar struct for each input.

Plain calls do not change: a call with numbers only returns the same number, with the same errors, as before. The gateway looks at the arguments for structs only when it finds a value that is not a number.

```matlab
% Plain call: a number.
plain = ricemath.stability.euler_load(200000, 1e6, 3000);

% Measured call: e and l_eff have a standard deviation, i is exact.
measured = ricemath.stability.euler_load(struct('value', 200000, 'std_dev', 2000), 1e6, ...
                                         struct('value', 3000, 'std_dev', 15));
fprintf('%.10g N, std_dev %.6g N\n', measured.value, measured.std_dev);
```

```text
219324.5422 N, std_dev 3101.72 N
```

The result of a measured call is a struct with `value`, `std_dev` and `gradient` (one partial derivative for each input, in argument order, as a row), and the struct `unavailable`. A function with two results (for example `plate_k_compression`) gives `out_k` and `out_m`, each with `value`, `std_dev` and `gradient`.

The inputs are treated as independent: the gateway assumes that no input is correlated with another. If your inputs are correlated, use the `gradient` to combine the variances yourself: the variance of the result is the sum over all input pairs of `gradient(i) * gradient(j) * cov(i, j)`.

An error in `std_dev` (negative, infinite or not a number) names `std_dev`. When the interval of two standard deviations around an input leaves the valid range of that input, the call still returns the full result and raises the warning `ricemath:stability:near_limit` that names the input. Near a formula seam, an output that cannot be given has NaN values and a reason in `unavailable`. A call with no available output raises an error.

A RiceMath Uncertain handle that is held as a plain `double` cannot be recognized: MATLAB passes a `double` and the gateway cannot see where it came from, so it is used as an exact number. Pass structs to give a standard deviation.

## Errors

An error from a calculation has one of these identifiers:

- `ricemath:stability:invalid_input`: an input is not finite or is outside its limits.
- `ricemath:stability:not_finite`: the result is too large for the number type.
- `ricemath:stability:not_converged`: a root search did not end.
- `ricemath:stability:null_pointer`, `ricemath:stability:panic` and `ricemath:stability:unknown_error`: faults inside the library. They should not happen. Report them.

To catch an error:

```matlab
try
    ricemath.stability.euler_load(-1, 1, 1);
catch caught
    disp(caught.identifier)
end
```

The two-output form returns the error as a struct `err`. It has the fields `status` (the number of the C error code), `kind_name`, `message`, `field` and `reason`. It can also have `expected`, `found`, `index`, `expected_value` and `found_value`. A wrong class or an input size that cannot expand throws an error even in the two-output form. In that case, there is no `err` struct. Calls keep no error state between them. For the C codes, see [the C error details](https://github.com/ricemath/ricemath-stability/blob/main/docs/c-api.md#error-details).

## Number types

- `double` inputs give a `double` result.
- If any input is `single`, all inputs are made `single`, and the result is `single`.
- Both give the same bits as the Rust core for that number type. A `single` result is not a rounded `double` result.

## Accuracy

The tests compared each function with an independent calculation (mpmath at 60 digits, and numpy and scipy). The [validation report](https://github.com/ricemath/ricemath-stability/blob/main/docs/validation-report.json) lists, for each function and number type, the number of rows tested and the largest error (`worst`) that was found. The wrapper gives the same result bits as the Rust core for the same number type. The report is evidence for the tested cases. It is not a promise for every input. Near a critical load a small input change can cause a large change in the result.

The batch functions are in the Rust library only.

Not in this language: euler_load_batch, euler_stress_batch, euler_slenderness_batch, batch_kernel, batch_force_scalar

## Release notes

Newest first. Only changes that a MATLAB and Octave user can see are listed.

- **Unreleased:** MATLAB and Octave wrapper around the C library, with all 21 functions. Build it from a checkout. It is in no package registry.
- **0.1.1 and 0.1.0 (2026-12-08):** no MATLAB and Octave package. These releases hold the Rust crate, which the C library wraps. The 21 functions were in the first release.

The full list is in the [CHANGELOG](https://github.com/ricemath/ricemath-stability/blob/main/CHANGELOG.md).

## Help

To report a fault or ask a question, use the [issues page](https://github.com/ricemath/ricemath-stability/issues).

## Technical notes

### Bits

The gateway calls the Rust core through C without reimplementing a formula.
Double results have the native f64 bits; single results have the native f32 bits.
Selecting single rounds all inputs first. The core uses `libm` for transcendental
operations. The replay checks result bits (including signed zero), status codes
and core input field names against native Rust fixture results in both precisions.
The error tests also check the returned fields and messages against the throwing
form. This is equality with the native core in the selected precision, not
between single and double computations.

### Lint and tests

Run the declared gate from the repository root:

```sh
nice -n 10 tools/gate.sh
```

It checks generated files with `python3 -I tools/matlab/gen_mex.py --check`, runs
`mh_style matlab/`, `mh_lint matlab/` and `mh_metric --ci matlab/` when installed,
and checks the gateway with the C lint tools. Generated wrappers are excluded
from miss_hit by their generated configuration. Exception syntax is
`%| pragma Justify(mh_metric, "<metric>", "<reason>");` for metrics and
`% mh:ignore_style -- <reason>` for style, on the smallest relevant item.
No new exception is needed for this row.

The Octave step builds the MEX, produces native reference results, and runs all
`matlab/tests/test_*.m` files through `matlab/tests/run_tests.m`:

```sh
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-stability-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_STABILITY_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
```

`test_docs.m` compares the script and captured output with the blocks below,
reports a differing output line, and checks every function in `--list`.
`test_pkg.m` builds, installs, loads, calls and uninstalls the package without
repository binding paths in the child process. The Octave tests must finish in
under one minute. Missing optional tools are reported as `SKIPPED` by the gate;
a successful gate ends with `GATE GREEN`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-stability/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-stability/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
