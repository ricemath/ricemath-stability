# ricemath-stability for PHP

**Languages:** [Rust](https://github.com/ricemath/ricemath-stability/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-stability/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-stability/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-stability/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-stability/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-stability/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-stability/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-stability/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-stability/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-stability/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-stability/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-stability/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-stability/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-stability/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-stability/blob/main/docs/excel-xll.md) | [PHP](https://github.com/ricemath/ricemath-stability/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-stability/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-stability/blob/main/vb/README.md)

ricemath-stability is a library of small calculations for slim parts that can bend, twist or buckle. Buckling means that a part under push suddenly bends away, even when the material is still strong. The PHP package calls the C library of this project with the FFI extension of PHP. It has one static method for each C function.

## Install

Use PHP 8.2 or later with the `ffi` extension. The package has no other dependency.

Install the package with Composer:

```sh
composer require ricemath/stability
```

If the registry does not have this version, build it from the source. Run these steps in a copy of this repository:

1. Build the C library with cargo:

```sh
cargo build --release -p ricemath-stability-capi
```

2. Copy the `php/` folder to your project, for example to `libs/ricemath-stability`. Put the C library from `target/release/` in the `lib/` folder of the copy, or set the variable `RICEMATH_STABILITY_LIB` to the full path of the C library.

3. Add a Composer path repository to the `composer.json` of your project, and ask for the package:

```json
{
    "repositories": [
        { "type": "path", "url": "libs/ricemath-stability" }
    ],
    "require": {
        "ricemath/stability": "*"
    }
}
```

4. Run `composer update ricemath/stability`.

The loader looks for the C library in this order: the variable `RICEMATH_STABILITY_LIB`, the `lib/` folder of the package, and then the system search path. When none of them works, the exception names each place that it tried.

### FFI settings

The FFI extension must be on, and `ffi.enable` must allow it:

- On the command line, `ffi.enable` is `true` by default, and the extension works at once.
- On a web server, the default value of `ffi.enable` is `preload`. In this mode, FFI works only in a script that PHP loads at start. Set `ffi.enable=1` in `php.ini` to use FFI in all scripts. Or keep `preload` and put a preload script in `opcache.preload`. The preload script calls `FFI::load` or loads the classes of this package.
- Set `ffi.enable=1` only for code that you trust. FFI lets a PHP script call any function of a C library.

Run a program on the command line with `php -d ffi.enable=1 example.php`.

## Example

Save this complete program as `example.php` next to the `vendor` folder of Composer:

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use RiceMath\Stability\Measured;
use RiceMath\Stability\Stability;
use RiceMath\Stability\StabilityException;

$load = Stability::eulerLoad(200000.0, 1e6, 3000.0);
printf("Euler load: %.6f N\n", $load);

$measured = Stability::eulerLoadU(
    new Measured(200000.0, 20.0),
    new Measured(8.0, 0.0008),
    new Measured(4.0, 0.0004),
);
printf("Measured: %.4f +- %.4f, note %d\n", $measured->value, $measured->stdDev, $measured->note);

try {
    Stability::eulerLoad(200000.0, 1e6, 0.0);
} catch (StabilityException $error) {
    echo $error->kind->name, ': ', $error->field, ': ', $error->reason, "\n";
}
```

Run it:

```sh
RICEMATH_STABILITY_LIB=/path/to/libricemath_stability_capi.so php -d ffi.enable=1 example.php
```

Output:

```text
Euler load: 219324.542246 N
Measured: 986960.4401 +- 241.7549, note 0
InvalidInput: l_eff: must be finite and greater than 0
```

Use one set of units for all inputs. Angles are in radians. The results are elastic values of mechanics, not design strengths.

## How to read an error

A call that fails throws `RiceMath\Stability\StabilityException`. It has these read-only fields:

- `kind`: a value of the enum `ErrorKind`: `InvalidInput`, `NotFinite`, `NotConverged`, `NullPointer`, `Panic`, `UnknownError`, `Jump` or `LibraryNotFound` (the loader did not find the C library).
- `field`: the name of the input that is wrong, for example `l_eff`.
- `reason`: the text of the problem.
- `position`: the zero-based position of the input in the C call, or -1 when there is none.
- `set`: a bit mask of the optional fields: 1 for `expected`, 2 for `found`, 4 for `index`, 8 for `expectedValue` and 16 for `foundValue`.
- `expected`, `found`, `index`, `expectedValue`, `foundValue` and `status`: the other fields of the C error detail and the C status code.

No result is given when a call fails. The package keeps no error state between calls.

## Numbers with an uncertainty

The [guide on numbers with an uncertainty](https://github.com/ricemath/ricemath-stability/blob/main/docs/guide/numbers-with-an-uncertainty.md) shows the plain call and the uncertain call side by side. The plain call does not change.

For each plain method there is a method with the suffix `U`. It takes one `Measured` (value and standard deviation) for each input, in the order of the plain call. A standard deviation of 0 means an exact input: use `Measured::exact($x)`. The result is a `MeasuredResult` with the fields `value`, `stdDev` and `note`. A call with two outputs gives an object with one `MeasuredResult` for each output, for example `$result->k` and `$result->m`.

The note is a number. 0 means that there is nothing to report. A note of the kind 1 (`near_limit`) means that an input is near a limit: the result is correct, but the standard deviation is not safe. A note of the kind 2 (`unavailable`) means that the result has no value (`NaN`). `$result->noteText()` gives the text of the note, or `null`. The note number is kind + 256 * (position of the input + 1).

The `Propagate` methods take the list of values, the list of standard deviations, and an optional correlation matrix. With `$gradient = true`, they also give the partial derivatives, one row for each output. They give a `PropagateResult`. Each method has a `F32` form for `float` numbers (the name has `F32` before the suffix).

## Functions

Call static methods on `RiceMath\Stability\Stability`. Each function has a `double` form, a `float` form (`F32`) and the uncertain forms (`U`, `Propagate`). The table gives one line for each function: the inputs with their units, and the result with its unit. A function with two results gives an object with two fields, for example `KMResult` with `k` and `m`. `Stability::version()` gives the version of the loaded C library.

<!-- BEGIN GENERATED FUNCTIONS: python3 -I tools/gen_php.py -->

| Function | Inputs (unit) | Result (unit) | Methods |
|---|---|---|---|
| `eulerLoad` | `e` (for example Pa), `i` (length to the power 4), `l_eff` (length) | value: The critical force, in the force unit that fits `e` and the lengths. | `eulerLoad`, `eulerLoadF32`, `eulerLoadPropagate`, `eulerLoadPropagateF32`, `eulerLoadU`, `eulerLoadF32U` |
| `eulerStress` | `e` (stress), `slenderness` (no unit) | value: The critical stress, in the unit of `e`. | `eulerStress`, `eulerStressF32`, `eulerStressPropagate`, `eulerStressPropagateF32`, `eulerStressU`, `eulerStressF32U` |
| `eulerSlenderness` | `e` (stress), `stress` (none) | value: The slenderness (no unit). | `eulerSlenderness`, `eulerSlendernessF32`, `eulerSlendernessPropagate`, `eulerSlendernessPropagateF32`, `eulerSlendernessU`, `eulerSlendernessF32U` |
| `secantMaxStress` | `sigma` (stress), `e` (none), `slenderness` (no unit), `ecc` (no unit) | value: The largest stress, in the unit of `sigma`. | `secantMaxStress`, `secantMaxStressF32`, `secantMaxStressPropagate`, `secantMaxStressPropagateF32`, `secantMaxStressU`, `secantMaxStressF32U` |
| `secantYieldStress` | `yield_stress` (stress), `e` (none), `slenderness` (none), `ecc` (no unit) | value: The average stress at first yield, in the unit of `yield_stress`. | `secantYieldStress`, `secantYieldStressF32`, `secantYieldStressPropagate`, `secantYieldStressPropagateF32`, `secantYieldStressU`, `secantYieldStressF32U` |
| `johnsonTransition` | `yield_stress` (stress), `e` (none) | value: The transition slenderness (no unit). | `johnsonTransition`, `johnsonTransitionF32`, `johnsonTransitionPropagate`, `johnsonTransitionPropagateF32`, `johnsonTransitionU`, `johnsonTransitionF32U` |
| `johnsonStress` | `yield_stress` (stress), `e` (none), `slenderness` (none) | value: The stress, in the unit of `yield_stress`. A slenderness of 0 gives the yield stress. | `johnsonStress`, `johnsonStressF32`, `johnsonStressPropagate`, `johnsonStressPropagateF32`, `johnsonStressU`, `johnsonStressF32U` |
| `rankineStress` | `yield_stress` (stress), `e` (none), `slenderness` (none) | value: The stress, in the unit of `yield_stress`. A slenderness of 0 gives the yield stress. | `rankineStress`, `rankineStressF32`, `rankineStressPropagate`, `rankineStressPropagateF32`, `rankineStressU`, `rankineStressF32U` |
| `kBraced` | `ga` (no unit), `gb` (none) | value: The effective length factor K (no unit). | `kBraced`, `kBracedF32`, `kBracedPropagate`, `kBracedPropagateF32`, `kBracedU`, `kBracedF32U` |
| `kSway` | `ga` (no unit), `gb` (none) | value: The effective length factor K (no unit), above 1. | `kSway`, `kSwayF32`, `kSwayPropagate`, `kSwayPropagateF32`, `kSwayU`, `kSwayF32U` |
| `torsionalLoad` | `e` (stress), `g` (stress), `j` (length to the power 4), `cw` (length to the power 6), `l_z` (length), `r0` (length) | value: The force at which twisting starts. | `torsionalLoad`, `torsionalLoadF32`, `torsionalLoadPropagate`, `torsionalLoadPropagateF32`, `torsionalLoadU`, `torsionalLoadF32U` |
| `flexuralTorsionalSymmetric` | `py` (force), `pz` (force), `h` (no unit) | value: The smaller force at which bending and twisting buckle together. | `flexuralTorsionalSymmetric`, `flexuralTorsionalSymmetricF32`, `flexuralTorsionalSymmetricPropagate`, `flexuralTorsionalSymmetricPropagateF32`, `flexuralTorsionalSymmetricU`, `flexuralTorsionalSymmetricF32U` |
| `flexuralTorsionalLoad` | `px` (force), `py` (force), `pz` (force), `x0` (length), `y0` (length), `r0` (length) | value: The smallest force at which bending and twisting buckle together. | `flexuralTorsionalLoad`, `flexuralTorsionalLoadF32`, `flexuralTorsionalLoadPropagate`, `flexuralTorsionalLoadPropagateF32`, `flexuralTorsionalLoadU`, `flexuralTorsionalLoadF32U` |
| `ltbMoment` | `e` (stress), `g` (stress), `iy` (length to the power 4), `j` (length to the power 4), `cw` (length to the power 6), `l` (length), `k` (no unit), `kw` (no unit) | value: The critical moment (force times length). | `ltbMoment`, `ltbMomentF32`, `ltbMomentPropagate`, `ltbMomentPropagateF32`, `ltbMomentU`, `ltbMomentF32U` |
| `ltbLength` | `e` (stress), `g` (stress), `iy` (length to the power 4), `j` (length to the power 4), `cw` (length to the power 6), `m` (force times length) | value: The span (length). | `ltbLength`, `ltbLengthF32`, `ltbLengthPropagate`, `ltbLengthPropagateF32`, `ltbLengthU`, `ltbLengthF32U` |
| `plateKCompression` | `alpha` (no unit) | k, m: A `PlateResult` with two fields: `k`, the coefficient (no unit), and `m`, the number of half waves of the buckled shape (as a float). | `plateKCompression`, `plateKCompressionF32`, `plateKCompressionPropagate`, `plateKCompressionPropagateF32`, `plateKCompressionU`, `plateKCompressionF32U` |
| `plateKBiaxial` | `alpha` (no unit), `phi` (no unit) | k, m: A `PlateResult` with two fields: `k`, the coefficient (no unit), and `m`, the number of half waves (as a float). | `plateKBiaxial`, `plateKBiaxialF32`, `plateKBiaxialPropagate`, `plateKBiaxialPropagateF32`, `plateKBiaxialU`, `plateKBiaxialF32U` |
| `plateCriticalStress` | `k` (no unit), `e` (stress), `nu` (no unit), `t` (length), `b` (length, same unit as `t`) | value: The critical stress, in the unit of `e`. | `plateCriticalStress`, `plateCriticalStressF32`, `plateCriticalStressPropagate`, `plateCriticalStressPropagateF32`, `plateCriticalStressU`, `plateCriticalStressF32U` |
| `amplificationUniformLoad` | `p` (no unit) | value: The factor by which the bending grows (no unit). | `amplificationUniformLoad`, `amplificationUniformLoadF32`, `amplificationUniformLoadPropagate`, `amplificationUniformLoadPropagateF32`, `amplificationUniformLoadU`, `amplificationUniformLoadF32U` |
| `amplificationPointLoad` | `p` (no unit) | value: The factor by which the bending grows (no unit). | `amplificationPointLoad`, `amplificationPointLoadF32`, `amplificationPointLoadPropagate`, `amplificationPointLoadPropagateF32`, `amplificationPointLoadU`, `amplificationPointLoadF32U` |
| `amplificationEndMoments` | `p` (no unit), `beta` (no unit) | value: The factor by which the bending grows (no unit). | `amplificationEndMoments`, `amplificationEndMomentsF32`, `amplificationEndMomentsPropagate`, `amplificationEndMomentsPropagateF32`, `amplificationEndMomentsU`, `amplificationEndMomentsF32U` |
| `steppedColumnFactor` | `e` (stress, for example N/mm²), `i1` (length⁴), `l1` (length), `n1` (force), `i2` (length⁴), `l2` (length), `n2` (force) | value: The smallest positive buckling load factor. Multiply it with the two reference forces to get the buckling forces. With reference forces of 1 it is the buckling load itself. | `steppedColumnFactor`, `steppedColumnFactorF32`, `steppedColumnFactorPropagate`, `steppedColumnFactorPropagateF32`, `steppedColumnFactorU`, `steppedColumnFactorF32U` |
| `eulerLoadFoundation` | `e` (stress, for example N/mm²), `i` (length⁴), `l` (length), `k_f` (force/length²) | k, m: A `FoundationResult` with two fields: `load` is the critical force (in the force unit of the inputs), and `mode` is the number of half waves of the buckled shape (a float). With `k_f = 0` the load is the Euler load and `mode` is 1. | `eulerLoadFoundation`, `eulerLoadFoundationF32`, `eulerLoadFoundationPropagate`, `eulerLoadFoundationPropagateF32`, `eulerLoadFoundationU`, `eulerLoadFoundationF32U` |
| `secantMaxStressUnequal` | `sigma` (stress), `e` (stress), `slenderness` (none), `ecc_a` (none), `ecc_b` (none) | value: The largest compressive stress, in the unit of `sigma`. | `secantMaxStressUnequal`, `secantMaxStressUnequalF32`, `secantMaxStressUnequalPropagate`, `secantMaxStressUnequalPropagateF32`, `secantMaxStressUnequalU`, `secantMaxStressUnequalF32U` |
| `secantYieldStressUnequal` | `yield_stress` (stress), `e` (stress), `slenderness` (none), `ecc_a` (none), `ecc_b` (none) | value: The average stress at first yield, in the unit of `yield_stress`. It is between 0 and the smaller of the yield stress and the Euler stress. | `secantYieldStressUnequal`, `secantYieldStressUnequalF32`, `secantYieldStressUnequalPropagate`, `secantYieldStressUnequalPropagateF32`, `secantYieldStressUnequalU`, `secantYieldStressUnequalF32U` |
| `gForKBraced` | `k` (none), `gb` (none) | value: The end restraint factor of the first end (no unit). | `gForKBraced`, `gForKBracedF32`, `gForKBracedPropagate`, `gForKBracedPropagateF32`, `gForKBracedU`, `gForKBracedF32U` |
| `gForKSway` | `k` (none), `gb` (none) | value: The end restraint factor of the first end (no unit). | `gForKSway`, `gForKSwayF32`, `gForKSwayPropagate`, `gForKSwayPropagateF32`, `gForKSwayU`, `gForKSwayF32U` |
| `stabilityFunctions` | `p` (none) | k, m: A `StabilityFunctions` with two fields: `s` and `c` (no unit). At `p = 0`, `s` is 4 and `c` is 0.5. | `stabilityFunctions`, `stabilityFunctionsF32`, `stabilityFunctionsPropagate`, `stabilityFunctionsPropagateF32`, `stabilityFunctionsU`, `stabilityFunctionsF32U` |
| `amplificationFixedUniformEnd` | `p` (none) | value: The amplification factor (no unit). It is 1 when `p` is 0 and it grows with `p`. | `amplificationFixedUniformEnd`, `amplificationFixedUniformEndF32`, `amplificationFixedUniformEndPropagate`, `amplificationFixedUniformEndPropagateF32`, `amplificationFixedUniformEndU`, `amplificationFixedUniformEndF32U` |
| `amplificationFixedUniformMid` | `p` (none) | value: The amplification factor (no unit). It is 1 when `p` is 0 and it grows with `p`. | `amplificationFixedUniformMid`, `amplificationFixedUniformMidF32`, `amplificationFixedUniformMidPropagate`, `amplificationFixedUniformMidPropagateF32`, `amplificationFixedUniformMidU`, `amplificationFixedUniformMidF32U` |
| `amplificationFixedPointLoad` | `p` (none) | value: The amplification factor (no unit). It is 1 when `p` is 0 and it grows with `p`. | `amplificationFixedPointLoad`, `amplificationFixedPointLoadF32`, `amplificationFixedPointLoadPropagate`, `amplificationFixedPointLoadPropagateF32`, `amplificationFixedPointLoadU`, `amplificationFixedPointLoadF32U` |
| `deflectionAmplificationUniformLoad` | `p` (none) | value: The deflection amplification factor (no unit). It is 1 when `p` is 0 and it grows with `p`. | `deflectionAmplificationUniformLoad`, `deflectionAmplificationUniformLoadF32`, `deflectionAmplificationUniformLoadPropagate`, `deflectionAmplificationUniformLoadPropagateF32`, `deflectionAmplificationUniformLoadU`, `deflectionAmplificationUniformLoadF32U` |
| `deflectionAmplificationPointLoad` | `p` (none) | value: The deflection amplification factor (no unit). It is 1 when `p` is 0 and it grows with `p`. | `deflectionAmplificationPointLoad`, `deflectionAmplificationPointLoadF32`, `deflectionAmplificationPointLoadPropagate`, `deflectionAmplificationPointLoadPropagateF32`, `deflectionAmplificationPointLoadU`, `deflectionAmplificationPointLoadF32U` |
| `deflectionAmplificationFixedUniformLoad` | `p` (none) | value: The deflection amplification factor (no unit). It is 1 when `p` is 0 and it grows with `p`. | `deflectionAmplificationFixedUniformLoad`, `deflectionAmplificationFixedUniformLoadF32`, `deflectionAmplificationFixedUniformLoadPropagate`, `deflectionAmplificationFixedUniformLoadPropagateF32`, `deflectionAmplificationFixedUniformLoadU`, `deflectionAmplificationFixedUniformLoadF32U` |
| `deflectionAmplificationFixedPointLoad` | `p` (none) | value: The deflection amplification factor (no unit). It is 1 when `p` is 0 and it grows with `p`. | `deflectionAmplificationFixedPointLoad`, `deflectionAmplificationFixedPointLoadF32`, `deflectionAmplificationFixedPointLoadPropagate`, `deflectionAmplificationFixedPointLoadPropagateF32`, `deflectionAmplificationFixedPointLoadU`, `deflectionAmplificationFixedPointLoadF32U` |
| `tangentModulus` | `e` (stress), `sigma_02` (stress), `n` (none), `sigma` (stress) | value: The tangent modulus, in the unit of `e`. It equals `e` at zero stress. | `tangentModulus`, `tangentModulusF32`, `tangentModulusPropagate`, `tangentModulusPropagateF32`, `tangentModulusU`, `tangentModulusF32U` |
| `tangentModulusStress` | `e` (stress), `sigma_02` (stress), `n` (none), `slenderness` (none) | value: The buckling stress, in the unit of `e`. It is below the Euler stress. | `tangentModulusStress`, `tangentModulusStressF32`, `tangentModulusStressPropagate`, `tangentModulusStressPropagateF32`, `tangentModulusStressU`, `tangentModulusStressF32U` |
| `ltbMomentMonosymmetric` | `e` (stress), `g` (stress), `iy` (length⁴), `j` (length⁴), `cw` (length⁶), `beta_x` (length), `l` (length) | value: The critical moment, in the force unit of `e` times the length unit. | `ltbMomentMonosymmetric`, `ltbMomentMonosymmetricF32`, `ltbMomentMonosymmetricPropagate`, `ltbMomentMonosymmetricPropagateF32`, `ltbMomentMonosymmetricU`, `ltbMomentMonosymmetricF32U` |
| `plateKCompressionClamped` | `alpha` (none) | k, m: A `PlateResult` with two fields: `k` is the coefficient (no unit) and `m` is the number of half waves of the buckled shape (a float). | `plateKCompressionClamped`, `plateKCompressionClampedF32`, `plateKCompressionClampedPropagate`, `plateKCompressionClampedPropagateF32`, `plateKCompressionClampedU`, `plateKCompressionClampedF32U` |
| `plateKCompressionFreeEdge` | `alpha` (none), `nu` (none) | value: The coefficient `k` (a float, no unit). | `plateKCompressionFreeEdge`, `plateKCompressionFreeEdgeF32`, `plateKCompressionFreeEdgePropagate`, `plateKCompressionFreeEdgePropagateF32`, `plateKCompressionFreeEdgeU`, `plateKCompressionFreeEdgeF32U` |

### `eulerLoad`

**In plain words:** Tells you the force at which a long, thin, straight column starts to bend sideways. You need it when you check that a column is not too slim for its load.

**Call:** `Stability::eulerLoad($e, $i, $lEff)`.

**Result:** The critical force, in the force unit that fits `e` and the lengths.

### `eulerStress`

**In plain words:** Tells you the stress at which a column of a given slenderness starts to bend sideways. Use it when you know the slenderness and not the section.

**Call:** `Stability::eulerStress($e, $slenderness)`.

**Result:** The critical stress, in the unit of `e`.

### `eulerSlenderness`

**In plain words:** Tells you how slim a column may be before a given stress makes it bend sideways. It is the reverse of `euler_stress`.

**Call:** `Stability::eulerSlenderness($e, $stress)`.

**Result:** The slenderness (no unit).

### `secantMaxStress`

**In plain words:** Tells you the largest stress in a column when the load does not push exactly on the centre line. Use it to see how much a small offset adds to the stress.

**Call:** `Stability::secantMaxStress($sigma, $e, $slenderness, $ecc)`.

**Result:** The largest stress, in the unit of `sigma`.

### `secantYieldStress`

**In plain words:** Tells you the average stress at which an offset column first starts to yield (the material starts to deform for good). It is the reverse of `secant_max_stress`.

**Call:** `Stability::secantYieldStress($yieldStress, $e, $slenderness, $ecc)`.

**Result:** The average stress at first yield, in the unit of `yield_stress`.

### `johnsonTransition`

**In plain words:** Tells you the slenderness where two column rules meet. Below it the column fails by yielding. Above it the column bends sideways.

**Call:** `Stability::johnsonTransition($yieldStress, $e)`.

**Result:** The transition slenderness (no unit).

### `johnsonStress`

**In plain words:** Tells you the failure stress of a column of a given slenderness, for short and long columns with one rule. Use it when a column may yield before it bends.

**Call:** `Stability::johnsonStress($yieldStress, $e, $slenderness)`.

**Result:** The stress, in the unit of `yield_stress`. A slenderness of 0 gives the yield stress.

### `rankineStress`

**In plain words:** Tells you the failure stress of a column by a second rule. This rule blends yielding and sideways bending in one smooth curve.

**Call:** `Stability::rankineStress($yieldStress, $e, $slenderness)`.

**Result:** The stress, in the unit of `yield_stress`. A slenderness of 0 gives the yield stress.

### `kBraced`

**In plain words:** Tells you how long a column behaves, as a share of its real length, when the frame cannot sway. Use the answer with `euler_load`.

**Call:** `Stability::kBraced($ga, $gb)`.

**Result:** The effective length factor K (no unit).

### `kSway`

**In plain words:** Tells you how long a column behaves, as a share of its real length, when the frame can sway. The answer is more than 1.

**Call:** `Stability::kSway($ga, $gb)`.

**Result:** The effective length factor K (no unit), above 1.

### `torsionalLoad`

**In plain words:** Tells you the force at which a thin open section, such as an angle or a channel, starts to twist along its length.

**Call:** `Stability::torsionalLoad($e, $g, $j, $cw, $lZ, $r0)`.

**Result:** The force at which twisting starts.

### `flexuralTorsionalSymmetric`

**In plain words:** Tells you the buckling force of a column that bends and twists together, when the section has one line of symmetry.

**Call:** `Stability::flexuralTorsionalSymmetric($py, $pz, $h)`.

**Result:** The smaller force at which bending and twisting buckle together.

### `flexuralTorsionalLoad`

**In plain words:** Tells you the buckling force of a column that bends and twists together, when the section has no line of symmetry.

**Call:** `Stability::flexuralTorsionalLoad($px, $py, $pz, $x0, $y0, $r0)`.

**Result:** The smallest force at which bending and twisting buckle together.

### `ltbMoment`

**In plain words:** Tells you the bending moment at which a deep, narrow beam twists and falls sideways. You need it when a beam has no side support along its span.

**Call:** `Stability::ltbMoment($e, $g, $iy, $j, $cw, $l, $k, $kw)`.

**Result:** The critical moment (force times length).

### `ltbLength`

**In plain words:** Tells you how long a beam may span between side supports before a given moment makes it fall sideways. It is the reverse of `ltb_moment` with both factors at 1.

**Call:** `Stability::ltbLength($e, $g, $iy, $j, $cw, $m)`.

**Result:** The span (length).

### `plateKCompression`

**In plain words:** Tells you the buckling coefficient of a flat rectangular plate that is pushed along its length. Use it before `plate_critical_stress`.

**Call:** `Stability::plateKCompression($alpha)`.

**Result:** A `PlateResult` with two fields: `k`, the coefficient (no unit), and `m`, the number of half waves of the buckled shape (as a float).

### `plateKBiaxial`

**In plain words:** Tells you the buckling coefficient of a flat plate that is pushed along its length and also pushed or pulled across its width.

**Call:** `Stability::plateKBiaxial($alpha, $phi)`.

**Result:** A `PlateResult` with two fields: `k`, the coefficient (no unit), and `m`, the number of half waves (as a float).

### `plateCriticalStress`

**In plain words:** Tells you the stress at which a flat plate starts to buckle, when you know its coefficient, material, thickness and width.

**Call:** `Stability::plateCriticalStress($k, $e, $nu, $t, $b)`.

**Result:** The critical stress, in the unit of `e`.

### `amplificationUniformLoad`

**In plain words:** Tells you by how much a compression force makes the bending of a column grow, when the sideways load is spread along the column.

**Call:** `Stability::amplificationUniformLoad($p)`.

**Result:** The factor by which the bending grows (no unit).

### `amplificationPointLoad`

**In plain words:** Tells you by how much a compression force makes the bending of a column grow, when one sideways load acts at mid-span.

**Call:** `Stability::amplificationPointLoad($p)`.

**Result:** The factor by which the bending grows (no unit).

### `amplificationEndMoments`

**In plain words:** Tells you by how much a compression force makes the bending of a column grow, when moments act at the two ends.

**Call:** `Stability::amplificationEndMoments($p, $beta)`.

**Result:** The factor by which the bending grows (no unit).

### `steppedColumnFactor`

**In plain words:** Tells you the buckling load of a column that has two parts with different sections. The base is fixed and the top is free. Use it for a stepped column.

**Call:** `Stability::steppedColumnFactor($e, $i1, $l1, $n1, $i2, $l2, $n2)`.

**Result:** The smallest positive buckling load factor. Multiply it with the two reference forces to get the buckling forces. With reference forces of 1 it is the buckling load itself.

### `eulerLoadFoundation`

**In plain words:** Tells you the buckling load of a pinned column that rests on a continuous elastic support, such as soil. It also tells you how many half waves the buckled shape has.

**Call:** `Stability::eulerLoadFoundation($e, $i, $l, $kF)`.

**Result:** A `FoundationResult` with two fields: `load` is the critical force (in the force unit of the inputs), and `mode` is the number of half waves of the buckled shape (a float). With `k_f = 0` the load is the Euler load and `mode` is 1.

### `secantMaxStressUnequal`

**In plain words:** Tells you the largest stress in a column when the load is off the centre line by different amounts at the two ends. A negative `ecc_a` means that the column bends in a double curve.

**Call:** `Stability::secantMaxStressUnequal($sigma, $e, $slenderness, $eccA, $eccB)`.

**Result:** The largest compressive stress, in the unit of `sigma`.

### `secantYieldStressUnequal`

**In plain words:** Tells you the average stress at which a column first yields when the load is off the centre line by different amounts at the two ends. It never gives more than the Euler stress.

**Call:** `Stability::secantYieldStressUnequal($yieldStress, $e, $slenderness, $eccA, $eccB)`.

**Result:** The average stress at first yield, in the unit of `yield_stress`. It is between 0 and the smaller of the yield stress and the Euler stress.

### `gForKBraced`

**In plain words:** Tells you the end restraint factor `G` of one end of a braced column when you know the effective length factor `K` that you want and the factor of the other end.

**Call:** `Stability::gForKBraced($k, $gb)`.

**Result:** The end restraint factor of the first end (no unit).

### `gForKSway`

**In plain words:** Tells you the end restraint factor `G` of one end of a sway column when you know the effective length factor `K` that you want and the factor of the other end.

**Call:** `Stability::gForKSway($k, $gb)`.

**Result:** The end restraint factor of the first end (no unit).

### `stabilityFunctions`

**In plain words:** Tells you the two stability functions `s` and `c` of a member that is pushed along its length. A frame analysis uses them for the end stiffness of the member.

**Call:** `Stability::stabilityFunctions($p)`.

**Result:** A `StabilityFunctions` with two fields: `s` and `c` (no unit). At `p = 0`, `s` is 4 and `c` is 0.5.

### `amplificationFixedUniformEnd`

**In plain words:** Tells you by how much the bending moment at the ends of a beam-column with fixed ends grows under an even load, when it also carries a push along its length.

**Call:** `Stability::amplificationFixedUniformEnd($p)`.

**Result:** The amplification factor (no unit). It is 1 when `p` is 0 and it grows with `p`.

### `amplificationFixedUniformMid`

**In plain words:** Tells you by how much the bending moment at mid-span of a beam-column with fixed ends grows under an even load, when it also carries a push along its length.

**Call:** `Stability::amplificationFixedUniformMid($p)`.

**Result:** The amplification factor (no unit). It is 1 when `p` is 0 and it grows with `p`.

### `amplificationFixedPointLoad`

**In plain words:** Tells you by how much the bending moments of a beam-column with fixed ends grow under a point load at mid-span, when it also carries a push along its length. The ends and the mid-span have the same factor.

**Call:** `Stability::amplificationFixedPointLoad($p)`.

**Result:** The amplification factor (no unit). It is 1 when `p` is 0 and it grows with `p`.

### `deflectionAmplificationUniformLoad`

**In plain words:** Tells you by how much the mid-span deflection of a pinned beam-column grows under an even load, when it also carries a push along its length.

**Call:** `Stability::deflectionAmplificationUniformLoad($p)`.

**Result:** The deflection amplification factor (no unit). It is 1 when `p` is 0 and it grows with `p`.

### `deflectionAmplificationPointLoad`

**In plain words:** Tells you by how much the mid-span deflection of a pinned beam-column grows under a point load at mid-span, when it also carries a push along its length.

**Call:** `Stability::deflectionAmplificationPointLoad($p)`.

**Result:** The deflection amplification factor (no unit). It is 1 when `p` is 0 and it grows with `p`.

### `deflectionAmplificationFixedUniformLoad`

**In plain words:** Tells you by how much the mid-span deflection of a beam-column with fixed ends grows under an even load, when it also carries a push along its length.

**Call:** `Stability::deflectionAmplificationFixedUniformLoad($p)`.

**Result:** The deflection amplification factor (no unit). It is 1 when `p` is 0 and it grows with `p`.

### `deflectionAmplificationFixedPointLoad`

**In plain words:** Tells you by how much the mid-span deflection of a beam-column with fixed ends grows under a point load at mid-span, when it also carries a push along its length.

**Call:** `Stability::deflectionAmplificationFixedPointLoad($p)`.

**Result:** The deflection amplification factor (no unit). It is 1 when `p` is 0 and it grows with `p`.

### `tangentModulus`

**In plain words:** Tells you the tangent modulus of a material at a given stress. This is the slope of its stress-strain curve, which gets smaller as the stress rises.

**Call:** `Stability::tangentModulus($e, $sigma02, $n, $sigma)`.

**Result:** The tangent modulus, in the unit of `e`. It equals `e` at zero stress.

### `tangentModulusStress`

**In plain words:** Tells you the buckling stress of a column in the plastic range, when you know the material curve. It uses the tangent modulus in place of the elastic modulus.

**Call:** `Stability::tangentModulusStress($e, $sigma02, $n, $slenderness)`.

**Result:** The buckling stress, in the unit of `e`. It is below the Euler stress.

### `ltbMomentMonosymmetric`

**In plain words:** Tells you the bending moment at which an I-beam with unequal flanges starts to buckle sideways. Set `beta_x` to 0 for a beam with equal flanges.

**Call:** `Stability::ltbMomentMonosymmetric($e, $g, $iy, $j, $cw, $betaX, $l)`.

**Result:** The critical moment, in the force unit of `e` times the length unit.

### `plateKCompressionClamped`

**In plain words:** Tells you the buckling coefficient of a flat plate that is pushed along its length, when the two long edges are clamped. Use it before `plate_critical_stress`.

**Call:** `Stability::plateKCompressionClamped($alpha)`.

**Result:** A `PlateResult` with two fields: `k` is the coefficient (no unit) and `m` is the number of half waves of the buckled shape (a float).

### `plateKCompressionFreeEdge`

**In plain words:** Tells you the buckling coefficient of a flat plate that is pushed along its length, when one long edge is free and the other is simply supported. Use it before `plate_critical_stress`.

**Call:** `Stability::plateKCompressionFreeEdge($alpha, $nu)`.

**Result:** The coefficient `k` (a float, no unit).

Not in this language: batch_force_scalar, batch_kernel, euler_load_batch, euler_slenderness_batch, euler_stress_batch

These Rust batch functions have no entry in the C header.

<!-- END GENERATED FUNCTIONS -->

## Release notes

0.1.2: PHP 8.2 or later package over the C library with FFI. It has a method for every function in the C header, in both precisions, with uncertain forms and detailed errors.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-stability/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-stability/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
