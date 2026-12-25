# Fortran library

**Languages:** [Rust](https://github.com/ricemath/ricemath-stability/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-stability/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-stability/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-stability/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-stability/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-stability/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-stability/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-stability/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-stability/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-stability/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-stability/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-stability/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-stability/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-stability/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-stability/blob/main/docs/excel-xll.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-stability/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-stability/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-stability/blob/main/docs/pages/under-construction.md#vb)

## What the library does

ricemath-stability calculates when slim parts bend, twist or buckle: columns, beams and flat plates. You give sizes, material values
and loads, and it gives back a force, a stress, a length or a factor. The results describe mechanics. They are not design strengths:
no safety factor and no design rule is applied.

The Fortran package is the module `ricemath_stability`. It calls the C library of ricemath-stability through `iso_c_binding`.

## Install

You need a Fortran 2018 compiler (for example gfortran), [fpm](https://fpm.fortran-lang.org), and Rust with cargo to build the C
library.

1. Get the source and build the C library:

```sh
git clone https://github.com/ricemath/ricemath-stability
cd ricemath-stability
cargo build --release -p ricemath-stability-capi
```

2. In the `fpm.toml` of your program, add the package by its path:

```toml
[dependencies]
ricemath_stability = { path = "/path/to/ricemath-stability/fortran" }
```

3. Tell fpm where the C library is, and run your program:

```sh
export LD_LIBRARY_PATH=/path/to/ricemath-stability/target/release
fpm run --link-flag "-L/path/to/ricemath-stability/target/release"
```

## Example

This program is the file `fortran/example/column.f90`. Run it from the source folder with `bash fortran/run.sh run --example column`.

```fortran
program column
    use, intrinsic :: iso_c_binding, only: c_double, c_int32_t
    use ricemath_stability
    implicit none

    ! A steel column in newtons and metres.
    real(c_double), parameter :: e = 200.0e9_c_double
    real(c_double), parameter :: i = 8.0e-6_c_double
    real(c_double), parameter :: l_eff = 3.0_c_double
    real(c_double) :: load
    integer(c_int32_t) :: code
    type(rm_stability_error_detail) :: detail

    code = rm_stability_euler_load(e, i, l_eff, load, detail)
    if (code /= RM_STABILITY_OK) error stop 'unexpected error'
    print '(a,f0.1,a)', 'Euler load: ', load / 1000, ' kN'

    ! A length of zero is not accepted.
    code = rm_stability_euler_load(e, i, 0.0_c_double, load, detail)
    if (code /= RM_STABILITY_OK) then
        print '(4a)', 'Error: ', rm_stability_error_kind_name(code), ' in ', &
            rm_stability_text(detail%field)
    end if
end program column
```

Output:

<!-- expected output of fortran/example/column.f90 -->
```text
Euler load: 1754.6 kN
Error: invalid_input in l_eff
```

## How to read an error

Each function returns an `integer(c_int32_t)` code. The code 0 (`RM_STABILITY_OK`) means success. The program never stops because of
bad input. When the code is not 0, the output variables keep their old values.

- `rm_stability_error_kind(code)` gives the kind: `RM_STABILITY_INVALID_INPUT` (an input is outside its range),
  `RM_STABILITY_NOT_FINITE` (the result is too large), `RM_STABILITY_NOT_CONVERGED` (a search found no answer),
  `RM_STABILITY_NULL_POINTER`, `RM_STABILITY_PANIC` or `RM_STABILITY_UNKNOWN_ERROR`.
- `rm_stability_error_kind_name(code)` gives the kind as text.
- The last argument, `detail`, is optional. Give a variable of type `rm_stability_error_detail` to learn more.
  `rm_stability_text(detail%field)` is the name of the bad input and `rm_stability_text(detail%reason)` is the reason.

## Rules for all functions

Call a function as `code = rm_stability_NAME(inputs..., outputs..., detail)`. All inputs and outputs are `real(c_double)`. Each
function also has a form with the suffix `_f32` for `real(c_float)`. `rm_stability_version()` gives the version of the C library.

Use one set of units for all inputs. Angles are in radians. Below, F is force, L is length and 1 means no unit. Stresses and elastic
moduli (`e`, `g`) have units F/L². Second moments of area (`i`) have units L⁴, torsion constants (`j`) L⁴ and warping constants
(`cw`) L⁶.

## Column buckling (Euler)

### euler_load

**In plain words:** Tells you the force at which a long, thin, straight column starts to bend sideways. You need it when you check that a column is not too slim for its load.

Inputs: `e` (F/L²), `i` (L⁴), `l_eff` effective length (L). Result: the critical force (F).

### euler_stress

**In plain words:** Tells you the stress at which a column of a given slenderness starts to bend sideways. Use it when you know the slenderness and not the section.

Inputs: `e` (F/L²), `slenderness` (1). Result: the critical stress (F/L²).

### euler_slenderness

**In plain words:** Tells you how slim a column may be before a given stress makes it bend sideways. It is the reverse of `euler_stress`.

Inputs: `e` (F/L²), `stress` (F/L²). Result: the slenderness (1).

### stepped_column_factor

Tells you by how much the loads on a column of two parts must grow before it buckles. The column is fixed at the base and free at the
top, or is a symmetric column with pinned ends. Inputs: `e` (F/L²), `i1` (L⁴), `l1` (L), `n1` (F), `i2` (L⁴), `l2` (L), `n2` (F), for
segments 1 and 2. Result: the load factor (1).

### euler_load_foundation

Tells you the buckling force of a pinned column that rests on an elastic foundation. Inputs: `e` (F/L²), `i` (L⁴), `l` (L), `k_f`
foundation stiffness per length (F/L²). Results: the critical force (F) and the number of half waves (1).

## Column stress with load offset or yielding

### secant_max_stress

**In plain words:** Tells you the largest stress in a column when the load does not push exactly on the centre line. Use it to see how much a small offset adds to the stress.

Inputs: `sigma` average stress (F/L²), `e` (F/L²), `slenderness` (1), `ecc` eccentricity ratio (1). Result: the largest stress (F/L²).

### secant_yield_stress

**In plain words:** Tells you the average stress at which an offset column first starts to yield (the material starts to deform for good). It is the reverse of `secant_max_stress`.

Inputs: `yield_stress` (F/L²), `e` (F/L²), `slenderness` (1), `ecc` (1). Result: the average stress at first yield (F/L²).

### secant_max_stress_unequal

Like `secant_max_stress`, with a different offset at each end. Inputs: `sigma` (F/L²), `e` (F/L²), `slenderness` (1), `ecc_a` and
`ecc_b` (1); the size of `ecc_a` is not more than `ecc_b`. Result: the largest stress (F/L²).

### secant_yield_stress_unequal

The average stress at first yield, with a different offset at each end. Inputs: `yield_stress` (F/L²), `e` (F/L²), `slenderness` (1),
`ecc_a` and `ecc_b` (1). Result: the stress (F/L²).

### johnson_transition

**In plain words:** Tells you the slenderness where two column rules meet. Below it the column fails by yielding. Above it the column bends sideways.

Inputs: `yield_stress` (F/L²), `e` (F/L²). Result: the transition slenderness (1).

### johnson_stress

**In plain words:** Tells you the failure stress of a column of a given slenderness, for short and long columns with one rule. Use it when a column may yield before it bends.

Inputs: `yield_stress` (F/L²), `e` (F/L²), `slenderness` (1). Result: the stress (F/L²).

### rankine_stress

**In plain words:** Tells you the failure stress of a column by a second rule. This rule blends yielding and sideways bending in one smooth curve.

Inputs: `yield_stress` (F/L²), `e` (F/L²), `slenderness` (1). Result: the stress (F/L²).

### tangent_modulus

The slope of the Ramberg-Osgood stress-strain curve at a stress. Inputs: `e` (F/L²), `sigma_02` 0.2 % proof stress (F/L²), `n`
exponent above 1 (1), `sigma` (F/L²). Result: the tangent modulus (F/L²).

### tangent_modulus_stress

The buckling stress of a column whose material yields gradually. Inputs: `e` (F/L²), `sigma_02` (F/L²), `n` (1), `slenderness` (1).
Result: the stress (F/L²).

## Frame columns (effective length)

### k_braced

**In plain words:** Tells you how long a column behaves, as a share of its real length, when the frame cannot sway. Use the answer with `euler_load`.

Inputs: `ga`, `gb` stiffness ratios at the two ends (1). Result: the effective length factor K (1).

### k_sway

**In plain words:** Tells you how long a column behaves, as a share of its real length, when the frame can sway. The answer is more than 1.

Inputs: `ga`, `gb` (1). Result: the effective length factor K (1).

### g_for_k_braced

The reverse of `k_braced`: the end ratio `ga` that gives a wanted K. Inputs: `k` between 0.5 and 1 (1), `gb` (1). Result: `ga` (1).

### g_for_k_sway

The reverse of `k_sway`. Inputs: `k` above 1 (1), `gb` (1). Result: `ga` (1).

### stability_functions

The two end stiffness factors of a member under a push. Input: `p`, the load over the Euler load of the member, from 0 to below 4 (1).
Results: two factors (1), which are 4 and 2 with no load.

## Twisting, and bending with twisting

### torsional_load

**In plain words:** Tells you the force at which a thin open section, such as an angle or a channel, starts to twist along its length.

Inputs: `e`, `g` (F/L²), `j` (L⁴), `cw` (L⁶), `l_z` effective length for twist (L), `r0` polar radius (L). Result: the force (F).

### flexural_torsional_symmetric

**In plain words:** Tells you the buckling force of a column that bends and twists together, when the section has one line of symmetry.

Inputs: `py`, `pz` single buckling forces (F), `h` (1). Result: the force (F).

### flexural_torsional_load

**In plain words:** Tells you the buckling force of a column that bends and twists together, when the section has no line of symmetry.

Inputs: `px`, `py`, `pz` (F), `x0`, `y0` offsets of the shear centre (L), `r0` (L). Result: the force (F).

## Beam sideways buckling

### ltb_moment

**In plain words:** Tells you the bending moment at which a deep, narrow beam twists and falls sideways. You need it when a beam has no side support along its span.

Inputs: `e`, `g` (F/L²), `iy` (L⁴), `j` (L⁴), `cw` (L⁶), `l` span (L), `k`, `kw` end factors (1). Result: the critical moment (F·L).

### ltb_length

**In plain words:** Tells you how long a beam may span between side supports before a given moment makes it fall sideways. It is the reverse of `ltb_moment` with both factors at 1.

Inputs: `e`, `g` (F/L²), `iy`, `j` (L⁴), `cw` (L⁶), `m` moment (F·L). Result: the span (L).

### ltb_moment_monosymmetric

The critical moment of a beam whose two flanges differ, under equal end moments. Inputs: `e`, `g` (F/L²), `iy`, `j` (L⁴), `cw` (L⁶),
`beta_x` asymmetry value (L), `l` (L). Result: the critical moment (F·L).

## Plate buckling

### plate_k_compression

**In plain words:** Tells you the buckling coefficient of a flat rectangular plate that is pushed along its length. Use it before `plate_critical_stress`.

Input: `alpha` aspect ratio (1). Results: `k` (1) and the number of half waves `m` (1).

### plate_k_biaxial

**In plain words:** Tells you the buckling coefficient of a flat plate that is pushed along its length and also pushed or pulled across its width.

Inputs: `alpha` (1), `phi` cross stress over length stress (1). Results: `k` (1) and `m` (1).

### plate_critical_stress

**In plain words:** Tells you the stress at which a flat plate starts to buckle, when you know its coefficient, material, thickness and width.

Inputs: `k` (1), `e` (F/L²), `nu` Poisson's ratio (1), `t` thickness (L), `b` width (L). Result: the critical stress (F/L²).

### plate_k_compression_clamped

The buckling coefficient of a pushed plate whose long edges are held fixed. Input: `alpha` (1). Results: `k` (1) and `m` (1).

### plate_k_compression_free_edge

The buckling coefficient of a pushed plate with one long edge simply supported and the other free. Inputs: `alpha` (1), `nu` (1).
Result: `k` (1).

## Beam-columns (bending and compression together)

In these functions `p` is the compression force over the Euler load of the member (1). Each result is a factor (1).

### amplification_uniform_load

**In plain words:** Tells you by how much a compression force makes the bending of a column grow, when the sideways load is spread along the column.

Input: `p`, from 0 to below 1.

### amplification_point_load

**In plain words:** Tells you by how much a compression force makes the bending of a column grow, when one sideways load acts at mid-span.

Input: `p`, from 0 to below 1.

### amplification_end_moments

**In plain words:** Tells you by how much a compression force makes the bending of a column grow, when moments act at the two ends.

Inputs: `p`, from 0 to below 1, and `beta`, the ratio of the end moments from -1 to 1.

### amplification_fixed_uniform_end

Growth of the end moment of a member with fixed ends and a spread load. Input: `p`, from 0 to below 4.

### amplification_fixed_uniform_mid

Growth of the mid-span moment of a member with fixed ends and a spread load. Input: `p`, from 0 to below 4.

### amplification_fixed_point_load

Growth of the moments of a member with fixed ends and one load at mid-span. Input: `p`, from 0 to below 4.

### deflection_amplification_uniform_load

Growth of the mid-span deflection, pinned ends and a spread load. Input: `p`, from 0 to below 1.

### deflection_amplification_point_load

Growth of the mid-span deflection, pinned ends and one load at mid-span. Input: `p`, from 0 to below 1.

### deflection_amplification_fixed_uniform_load

Growth of the mid-span deflection, fixed ends and a spread load. Input: `p`, from 0 to below 4.

### deflection_amplification_fixed_point_load

Growth of the mid-span deflection, fixed ends and one load at mid-span. Input: `p`, from 0 to below 4.

Not in this language: euler_load_batch, euler_stress_batch, euler_slenderness_batch, batch_kernel, batch_force_scalar

## Numbers with an uncertainty

The [guide on numbers with an uncertainty](https://github.com/ricemath/ricemath-stability/blob/main/docs/guide/numbers-with-an-uncertainty.md) shows the plain call and the uncertain call side by side. The plain call does not change.

This section is optional. Plain calls do not change: same names, same arguments, same results. You do not need it to use the library.

Every function that has a `_propagate` form in the C library also takes numbers with a standard deviation. Use the module `ricemath_stability_uncertain` instead of `ricemath_stability`; it has everything that the plain module has. The generic name is the same as the plain name. Give one `type(measured)` (value, std_dev) for each input, in the order of the plain function. The standard deviation has the unit of its input. A function with two outputs, such as `plate_k_compression`, takes two `type(measured_result)` arguments, one for each output, in the order of the plain outputs. The module is written by `python3 -I fortran/gen_fortran.py` from the C header, so no function is left out.

```fortran
! Plain call:
code = rm_stability_euler_load(e, i, l_eff, load)

! Uncertain call: one measured number for each input.
type(measured_result) :: r
code = rm_stability_euler_load(measured(e, 0.0_c_double), measured(i, 2.0e-8_c_double), &
    rm_stability_exact(l_eff), r)
print '(a,es12.4,a,es12.4)', 'load ', r%value, ' +/- ', r%std_dev
```

`r%value` has the same bits as the plain result. `r%gradient(k)` is the partial derivative for input k. The optional last argument `corr` is the correlation matrix of the inputs (symmetric, n by n). Without it the identity matrix applies, and the inputs are independent. A `std_dev` of 0 is an exact input; `rm_stability_exact(x)` gives it.

### How to read the note

`rm_stability_note_image(r)` gives the text of the note of an output: an empty text, `near_limit: <input name>` or `unavailable: <reason>`.

- `near_limit` means that the nominal value plus or minus 2 standard deviations of that input leaves its range. The result is complete and the status is `RM_STABILITY_OK`. It is a warning, not an error.
- `unavailable` means that the output has no valid uncertainty at a jump of the formula. The other outputs are normal.

A nominal value outside its range, or a `std_dev` that is negative, infinite or not a number, gives an error code. The `field` of the detail names `std_dev` for a bad standard deviation.

Plain calls do not change.

## Source

[The Fortran source folder](https://github.com/ricemath/ricemath-stability/tree/main/fortran)

## Release notes

### 0.1.0

First version: the module `ricemath_stability` with each numeric function of the C library, in `real(c_double)` and `real(c_float)`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-stability/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-stability/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
