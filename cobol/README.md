# COBOL library

**Languages:** [Rust](https://github.com/ricemath/ricemath-stability/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-stability/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-stability/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-stability/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-stability/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-stability/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-stability/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-stability/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-stability/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-stability/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-stability/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-stability/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-stability/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-stability/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-stability/blob/main/docs/excel-xll.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-stability/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-stability/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-stability/blob/main/docs/pages/under-construction.md#vb)

## What the library does

ricemath-stability calculates when slim parts bend, twist or buckle: columns, beams and flat plates. You give sizes, material values
and loads, and it gives back a force, a stress, a length or a factor. The results describe mechanics. They are not design strengths:
no safety factor and no design rule is applied.

The COBOL package is a set of copybooks and a test folder. A COBOL program calls the C library of ricemath-stability directly. It
needs no wrapper code.

## Install

You need GnuCOBOL 3 or later (`cobc`) and Rust with cargo to build the C library.

1. Get the source and build the C library:

```sh
git clone https://github.com/ricemath/ricemath-stability
cd ricemath-stability
cargo build --release -p ricemath-stability-capi
```

2. In your program, copy the copybooks of `cobol/copy/` (`COPY "ricemath-stability-codes.cpy".` and the others that you need). Give
`cobc` the copybook folder and the library:

```sh
cobc -x -free -I /path/to/ricemath-stability/cobol/copy -o column column.cob \
    -L /path/to/ricemath-stability/target/release -l ricemath_stability_capi -Q "-Wl,--no-as-needed"
export LD_LIBRARY_PATH=/path/to/ricemath-stability/target/release
./column
```

## Example

This program is the file `cobol/example/column.cob`. Run it from the source folder with `bash cobol/run.sh example`.

```cobol
      *> A steel column in newtons and metres: the Euler load, then a length that is not accepted.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. COLUMN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY "ricemath-stability-codes.cpy".
       01 E COMP-2 VALUE 200000000000.
       01 I COMP-2 VALUE 0.000008.
       01 L-EFF COMP-2 VALUE 3.
       01 ZERO-L COMP-2 VALUE 0.
       01 LOAD COMP-2.
       01 LOAD-KN PIC Z(5)9.9.
       01 RM-CODE USAGE SIGNED-INT.
       01 RM-DETAIL.
          COPY "ricemath-stability-detail.cpy".
       PROCEDURE DIVISION.
       MAIN.
           CALL "rm_stability_euler_load" USING BY VALUE E I L-EFF
               BY REFERENCE LOAD RM-DETAIL RETURNING RM-CODE
           END-CALL
           IF RM-CODE NOT = RM-STABILITY-OK
               DISPLAY "unexpected error"
               MOVE 1 TO RETURN-CODE
               STOP RUN
           END-IF
           COMPUTE LOAD-KN ROUNDED = LOAD / 1000
           DISPLAY "Euler load: " FUNCTION TRIM(LOAD-KN) " kN"
      *> A length of zero is a status, and the program goes on.
           CALL "rm_stability_euler_load" USING BY VALUE E I ZERO-L
               BY REFERENCE LOAD RM-DETAIL RETURNING RM-CODE
           END-CALL
           IF RM-CODE NOT = RM-STABILITY-OK
      *> The C library ends the texts of the detail with a zero byte.
               INSPECT RM-DETAIL-FIELD REPLACING ALL X"00" BY SPACE
               INSPECT RM-DETAIL-REASON REPLACING ALL X"00" BY SPACE
               DISPLAY "Error: " FUNCTION TRIM(RM-DETAIL-REASON)
                   " in " FUNCTION TRIM(RM-DETAIL-FIELD)
           END-IF
           STOP RUN.
```

Output:

<!-- expected output of cobol/example/column.cob -->
```text
Euler load: 1754.6 kN
Error: must be finite and greater than 0 in l_eff
```

## How to read an error

Each function returns a status as `RETURNING` value of type `USAGE SIGNED-INT`. The status 0 (`RM-STABILITY-OK` in
`ricemath-stability-codes.cpy`) means success. The program never stops because of bad input. When the status is not 0, the output
variables keep their old values.

- `CALL "rm_stability_error_kind" USING BY VALUE RM-CODE RETURNING RM-KIND` gives the kind: `RM-STABILITY-INVALID-INPUT` (an input is
  outside its range), `RM-STABILITY-NOT-FINITE` (the result is too large), `RM-STABILITY-NOT-CONVERGED` (a search found no answer),
  `RM-STABILITY-NULL-POINTER`, `RM-STABILITY-PANIC` or `RM-STABILITY-UNKNOWN-ERROR`.
- The last argument, `RM-DETAIL`, is a group item with the copybook `ricemath-stability-detail.cpy`. `RM-DETAIL-FIELD` is the name of
  the bad input and `RM-DETAIL-REASON` is the reason. The C library ends these texts with a zero byte, so replace it with a space
  before you show or compare them: `INSPECT RM-DETAIL-FIELD REPLACING ALL X"00" BY SPACE`.

## Rules for all functions

Call a function as `CALL "rm_stability_NAME" USING BY VALUE inputs... BY REFERENCE outputs... RM-DETAIL RETURNING RM-CODE`. All
inputs and outputs are `COMP-2`. Each function also has a form with the suffix `_f32` for `COMP-1`. The list of the names is in
`ricemath-stability-names.cpy`.

GnuCOBOL does not accept a literal program name of more than 31 characters. A name such as `rm_stability_secant_max_stress` is
longer. For such a name, look up the address with the C function `dlsym` (as `cobol/test/dispatch.cob` does) and call the address.
A call by address passes each `COMP-1` input as a double, so put the four bytes of the single value in the first four bytes of a
`COMP-2` item and pass that item. `cobol/gen_cobol.py` writes this code for every function.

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

The calls with the ending `-U` (for example `RM-EULER-LOAD-U`) take one value and one standard deviation for each input, in the order
of the plain function. The standard deviation has the unit of the input; 0 means that the input is exact. Copy
`ricemath-stability-uncertain.cpy` and `ricemath-stability-result.cpy`, and compile `cobol/src/uncertain.cob` with your program.
Section "Uncertainty in COBOL" of [functions.md](https://github.com/ricemath/ricemath-stability/blob/main/docs/pages/functions.md)
shows the plain call and the uncertain call side by side. The example `cobol/example/uncertain.cob` (run it with
`bash cobol/run.sh uncertain-example`) gives:

```text
Euler load: 0.09869604401089357 std_dev 0.05921762640653614
Note: near_limit: e
```

### How to read the note

`RM-STABILITY-NOTE-TEXT` gives the text of the note of an output: an empty text, `near_limit: <input name>` or
`unavailable: <reason>`.

- `near_limit` means that the nominal value plus or minus 2 standard deviations of that input leaves its range. The result is complete
  and the status is `RM-STABILITY-OK`. It is a warning, not an error.
- `unavailable` means that the output has no valid uncertainty at a jump of the formula. The other outputs are normal.

A nominal value outside its range, or a standard deviation that is negative, infinite or not a number, gives a status that is not 0.

## Source

[The COBOL source folder](https://github.com/ricemath/ricemath-stability/tree/main/cobol)

## Release notes

### 0.1.2

First version: copybooks, an example and tests for each numeric function of the C library, in `COMP-2` and `COMP-1`, and the `-U`
calls for numbers with an uncertainty.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-stability/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-stability/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
