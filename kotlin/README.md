# ricemath-stability for Kotlin

**Languages:** [Rust](https://github.com/ricemath/ricemath-stability/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-stability/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-stability/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-stability/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-stability/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-stability/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-stability/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-stability/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-stability/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-stability/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-stability/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-stability/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-stability/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-stability/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-stability/blob/main/docs/excel-xll.md) | [PHP](https://github.com/ricemath/ricemath-stability/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-stability/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-stability/blob/main/vb/README.md)

ricemath-stability is a library of small calculations for slim parts that can bend, twist or buckle. Buckling means that a part under push suddenly bends away, even when the material is still strong. This Kotlin package is a thin layer over the [Java package](https://github.com/ricemath/ricemath-stability/blob/main/java/README.md). It gives you named arguments, default arguments and results with field names. It does no calculation: each call goes to the C library through the Java classes.

It runs on the desktop and server JVM, Java 22 or later. It does not run on Android.

## Install

Build the package from the source folder. You need JDK 22 or later, `kotlinc` and a Rust toolchain. Run these commands in a copy of this repository:

```sh
cargo build --release -p ricemath-stability-capi
mkdir -p build/java build/kotlin
javac --release 22 -d build/java $(find java/src/main/java -name '*.java')
kotlinc -jvm-target 22 -cp build/java -d build/kotlin kotlin/src/main/kotlin
```

Run your program with `build/kotlin`, `build/java` and `kotlin-stdlib.jar` on the class path. Add the option `--enable-native-access=ALL-UNNAMED`. Add the system property `-Dricemath.stability.lib=<path of the C library>`. The C library is `target/release/libricemath_stability_capi.so` on Linux.

## Example

Save this complete program as `Example.kt`:

```kotlin
import com.ricemath.stability.kotlin.Measured
import com.ricemath.stability.kotlin.StabilityException
import com.ricemath.stability.kotlin.eulerLoad
import java.util.Locale

fun main() {
    val load = eulerLoad(e = 200000.0, i = 1e6, lEff = 3000.0)
    println(String.format(Locale.ROOT, "Euler load: %.6f N", load))
    val measured = eulerLoad(Measured(200000.0, 20.0), Measured(8.0, 0.0008), Measured(4.0, 0.0004))
    println(String.format(Locale.ROOT, "With uncertainty: %.4f +- %.4f", measured.value, measured.stdDev))
    println("Warnings: " + measured.warnings())
    try {
        eulerLoad(e = 200000.0, i = 1e6, lEff = 0.0)
    } catch (error: StabilityException) {
        println("${error.kind()}: ${error.field()}: ${error.reason()}")
    }
}
```

Compile it and run it on Linux:

```sh
kotlinc -jvm-target 22 -cp build/kotlin:build/java Example.kt -d build/example
java --enable-native-access=ALL-UNNAMED -Dricemath.stability.lib=target/release/libricemath_stability_capi.so \
  -cp build/example:build/kotlin:build/java:kotlin-stdlib.jar ExampleKt
```

Output:

```text
Euler load: 219324.542246 N
With uncertainty: 986960.4401 +- 241.7549
Warnings: []
INVALID_INPUT: l_eff: must be finite and greater than 0
```

## How to read an error

A call that the C library rejects throws `StabilityException`. It is an unchecked exception. `kind()` gives `INVALID_INPUT`, `NOT_FINITE`, `NOT_CONVERGED`, `NULL_POINTER`, `PANIC` or `UNKNOWN_ERROR`. `field()` names the input and `reason()` tells the problem. `position()` is the position of the input, counted from 0, or -1 when there is none. In the example the last line shows an error: the input `l_eff` must be above 0.

## Numbers with an uncertainty

Each function that has a `Double` and a `Float` form has also a form with `Measured` numbers. A `Measured` number has a `value` and a `stdDev`, the standard uncertainty. `stdDev` is 0 by default, so `Measured(5.0)` is an exact number. The call gives an `UncertainResult` with these fields:

- `value`: the result. It has the same bits as the plain call.
- `stdDev`: the standard uncertainty of the result.
- `gradient`: the partial derivatives of the result, one for each input.
- `note` and `warnings()`: the note of the C library. `near_limit: input 1` means that two standard deviations reach a limit of input 1. The call still gives a result. When an output is not available, reading `value`, `stdDev` or `gradient` throws `StabilityException`.

A function with two results (`plateKCompression`, `plateKBiaxial`, `plateKCompressionClamped`, `eulerLoadFoundation` and `stabilityFunctions`) gives an `Array<UncertainResult>` in the `Measured` form.

## Functions

Each function is a top-level function of the package `com.ricemath.stability.kotlin`. Use consistent units. Angles are in radians. The `Float` form gives a `Float`. A function with two results gives a record with named fields: `PlateResult(k, m)`, `FoundationResult(load, mode)` or `StabilityFunctions(s, c)`; the `Float` records have the suffix `F32`. The file `kotlin/not-in-this-package.tsv` lists each C function that this package does not call, with the reason: the forms with plain argument lists of the uncertain calls, and the float forms of the propagate calls. The package has no `bulk` or `batch` call, because the C library has none.

<!-- functions:begin (written by tools/gen_kotlin.py) -->

| Call | Argument forms | Inputs with units | Result with unit |
|---|---|---|---|
| `eulerLoad(e, i, lEff)` | Double, Float, Measured | e (for example Pa), i (length to the power 4), l_eff (length) | The critical force, in the force unit that fits `e` and the lengths. |
| `eulerStress(e, slenderness)` | Double, Float, Measured | e (stress), slenderness (no unit) | The critical stress, in the unit of `e`. |
| `eulerSlenderness(e, stress)` | Double, Float, Measured | e (stress), stress (target stress, same unit as e) | The slenderness (no unit). |
| `secantMaxStress(sigma, e, slenderness, ecc)` | Double, Float, Measured | sigma (stress), e (elastic modulus, same unit), slenderness (no unit), ecc (no unit) | The largest stress, in the unit of `sigma`. |
| `secantYieldStress(yieldStress, e, slenderness, ecc)` | Double, Float, Measured | yield_stress (stress), e (elastic modulus, same unit), slenderness (no unit), ecc (no unit) | The average stress at first yield, in the unit of `yield_stress`. |
| `johnsonTransition(yieldStress, e)` | Double, Float, Measured | yield_stress (stress), e (elastic modulus, same unit) | The transition slenderness (no unit). |
| `johnsonStress(yieldStress, e, slenderness)` | Double, Float, Measured | yield_stress (stress), e (elastic modulus, same unit), slenderness (no unit) | The stress, in the unit of `yield_stress`. A slenderness of 0 gives the yield stress. |
| `rankineStress(yieldStress, e, slenderness)` | Double, Float, Measured | yield_stress (stress), e (elastic modulus, same unit), slenderness (no unit) | The stress, in the unit of `yield_stress`. A slenderness of 0 gives the yield stress. |
| `kBraced(ga, gb)` | Double, Float, Measured | ga (no unit), gb (same ratio at the other end) | The effective length factor K (no unit). |
| `kSway(ga, gb)` | Double, Float, Measured | ga (no unit), gb (same ratio at the other end) | The effective length factor K (no unit), above 1. |
| `torsionalLoad(e, g, j, cw, lZ, r0)` | Double, Float, Measured | e (stress), g (stress), j (length to the power 4), cw (length to the power 6), l_z (length), r0 (length) | The force at which twisting starts. |
| `flexuralTorsionalSymmetric(py, pz, h)` | Double, Float, Measured | py (force), pz (force), h (no unit) | The smaller force at which bending and twisting buckle together. |
| `flexuralTorsionalLoad(px, py, pz, x0, y0, r0)` | Double, Float, Measured | px (force), py (force), pz (force), x0 (length), y0 (length), r0 (length) | The smallest force at which bending and twisting buckle together. |
| `ltbMoment(e, g, iy, j, cw, l, k, kw)` | Double, Float, Measured | e (stress), g (stress), iy (length to the power 4), j (length to the power 4), cw (length to the power 6), l (length), k (no unit), kw (no unit) | The critical moment (force times length). |
| `ltbLength(e, g, iy, j, cw, m)` | Double, Float, Measured | e (stress), g (stress), iy (length to the power 4), j (length to the power 4), cw (length to the power 6), m (force times length) | The span (length). |
| `plateKCompression(alpha)` | Double, Float, Measured | alpha (no unit) | A `PlateResult` with two fields: `k`, the coefficient (no unit), and `m`, the number of half waves of the buckled shape (as a float). |
| `plateKBiaxial(alpha, phi)` | Double, Float, Measured | alpha (no unit), phi (no unit) | A `PlateResult` with two fields: `k`, the coefficient (no unit), and `m`, the number of half waves (as a float). |
| `plateCriticalStress(k, e, nu, t, b)` | Double, Float, Measured | k (no unit), e (stress), nu (no unit), t (length), b (length, same unit as t) | The critical stress, in the unit of `e`. |
| `amplificationUniformLoad(p)` | Double, Float, Measured | p (no unit) | The factor by which the bending grows (no unit). |
| `amplificationPointLoad(p)` | Double, Float, Measured | p (no unit) | The factor by which the bending grows (no unit). |
| `amplificationEndMoments(p, beta)` | Double, Float, Measured | p (no unit), beta (no unit) | The factor by which the bending grows (no unit). |
| `steppedColumnFactor(e, i1, l1, n1, i2, l2, n2)` | Double, Float, Measured | e (stress, for example N/mm²), i1 (length⁴), l1 (length), n1 (force), i2 (length⁴), l2 (length), n2 (force) | The smallest positive buckling load factor. Multiply it with the two reference forces to get the buckling forces. With reference forces of 1 it is the buckling load itself. |
| `eulerLoadFoundation(e, i, l, kF)` | Double, Float, Measured | e (stress, for example N/mm²), i (length⁴), l (length), k_f (force/length²) | A `FoundationResult` with two fields: `load` is the critical force (in the force unit of the inputs), and `mode` is the number of half waves of the buckled shape (a float). With `k_f = 0` the load is the Euler load and `mode` is 1. |
| `secantMaxStressUnequal(sigma, e, slenderness, eccA, eccB)` | Double, Float, Measured | sigma (stress), e (stress), slenderness (effective length over radius of gyration), ecc_a (end ratio at end a: offset times distance to the outer fibre over radius of gyration squared), ecc_b (same ratio at end b) | The largest compressive stress, in the unit of `sigma`. |
| `secantYieldStressUnequal(yieldStress, e, slenderness, eccA, eccB)` | Double, Float, Measured | yield_stress (stress), e (stress), slenderness (effective length over radius of gyration), ecc_a (end ratio at end a (see secant_max_stress_unequal)), ecc_b (end ratio at end b) | The average stress at first yield, in the unit of `yield_stress`. It is between 0 and the smaller of the yield stress and the Euler stress. |
| `gForKBraced(k, gb)` | Double, Float, Measured | k (target effective length factor), gb (end restraint factor of the other end) | The end restraint factor of the first end (no unit). |
| `gForKSway(k, gb)` | Double, Float, Measured | k (target effective length factor), gb (end restraint factor of the other end) | The end restraint factor of the first end (no unit). |
| `stabilityFunctions(p)` | Double, Float, Measured | p (load over the Euler load of the member) | A `StabilityFunctions` with two fields: `s` and `c` (no unit). At `p = 0`, `s` is 4 and `c` is 0.5. |
| `amplificationFixedUniformEnd(p)` | Double, Float, Measured | p (load over the Euler load of the pinned member) | The amplification factor (no unit). It is 1 when `p` is 0 and it grows with `p`. |
| `amplificationFixedUniformMid(p)` | Double, Float, Measured | p (load over the Euler load of the pinned member) | The amplification factor (no unit). It is 1 when `p` is 0 and it grows with `p`. |
| `amplificationFixedPointLoad(p)` | Double, Float, Measured | p (load over the Euler load of the pinned member) | The amplification factor (no unit). It is 1 when `p` is 0 and it grows with `p`. |
| `deflectionAmplificationUniformLoad(p)` | Double, Float, Measured | p (load over the Euler load of the pinned member) | The deflection amplification factor (no unit). It is 1 when `p` is 0 and it grows with `p`. |
| `deflectionAmplificationPointLoad(p)` | Double, Float, Measured | p (load over the Euler load of the pinned member) | The deflection amplification factor (no unit). It is 1 when `p` is 0 and it grows with `p`. |
| `deflectionAmplificationFixedUniformLoad(p)` | Double, Float, Measured | p (load over the Euler load of the pinned member) | The deflection amplification factor (no unit). It is 1 when `p` is 0 and it grows with `p`. |
| `deflectionAmplificationFixedPointLoad(p)` | Double, Float, Measured | p (load over the Euler load of the pinned member) | The deflection amplification factor (no unit). It is 1 when `p` is 0 and it grows with `p`. |
| `tangentModulus(e, sigma02, n, sigma)` | Double, Float, Measured | e (stress), sigma_02 (stress), n (Ramberg-Osgood exponent: how sharply the curve bends), sigma (stress) | The tangent modulus, in the unit of `e`. It equals `e` at zero stress. |
| `tangentModulusStress(e, sigma02, n, slenderness)` | Double, Float, Measured | e (stress), sigma_02 (stress), n (Ramberg-Osgood exponent: how sharply the curve bends), slenderness (effective length over radius of gyration) | The buckling stress, in the unit of `e`. It is below the Euler stress. |
| `ltbMomentMonosymmetric(e, g, iy, j, cw, betaX, l)` | Double, Float, Measured | e (stress), g (stress), iy (length⁴), j (length⁴), cw (length⁶), beta_x (length), l (length) | The critical moment, in the force unit of `e` times the length unit. |
| `plateKCompressionClamped(alpha)` | Double, Float, Measured | alpha (length over width of the plate) | A `PlateResult` with two fields: `k` is the coefficient (no unit) and `m` is the number of half waves of the buckled shape (a float). |
| `plateKCompressionFreeEdge(alpha, nu)` | Double, Float, Measured | alpha (length over width of the plate), nu (Poisson's ratio) | The coefficient `k` (a float, no unit). |
| `errorKind(code)` | - | code (the C status, a whole number) | The error kind of the status. |
| `errorKindName(code)` | - | code (the C status, a whole number) | The C name of the kind, a text. |
| `version()` | - | none | The version of the C library, a text. |

### `eulerLoad`

**In plain words:** Tells you the force at which a long, thin, straight column starts to bend sideways. You need it when you check that a column is not too slim for its load.

**Call:** `eulerLoad(e, i, lEff)`.

### `eulerStress`

**In plain words:** Tells you the stress at which a column of a given slenderness starts to bend sideways. Use it when you know the slenderness and not the section.

**Call:** `eulerStress(e, slenderness)`.

### `eulerSlenderness`

**In plain words:** Tells you how slim a column may be before a given stress makes it bend sideways. It is the reverse of `euler_stress`.

**Call:** `eulerSlenderness(e, stress)`.

### `secantMaxStress`

**In plain words:** Tells you the largest stress in a column when the load does not push exactly on the centre line. Use it to see how much a small offset adds to the stress.

**Call:** `secantMaxStress(sigma, e, slenderness, ecc)`.

### `secantYieldStress`

**In plain words:** Tells you the average stress at which an offset column first starts to yield (the material starts to deform for good). It is the reverse of `secant_max_stress`.

**Call:** `secantYieldStress(yieldStress, e, slenderness, ecc)`.

### `johnsonTransition`

**In plain words:** Tells you the slenderness where two column rules meet. Below it the column fails by yielding. Above it the column bends sideways.

**Call:** `johnsonTransition(yieldStress, e)`.

### `johnsonStress`

**In plain words:** Tells you the failure stress of a column of a given slenderness, for short and long columns with one rule. Use it when a column may yield before it bends.

**Call:** `johnsonStress(yieldStress, e, slenderness)`.

### `rankineStress`

**In plain words:** Tells you the failure stress of a column by a second rule. This rule blends yielding and sideways bending in one smooth curve.

**Call:** `rankineStress(yieldStress, e, slenderness)`.

### `kBraced`

**In plain words:** Tells you how long a column behaves, as a share of its real length, when the frame cannot sway. Use the answer with `euler_load`.

**Call:** `kBraced(ga, gb)`.

### `kSway`

**In plain words:** Tells you how long a column behaves, as a share of its real length, when the frame can sway. The answer is more than 1.

**Call:** `kSway(ga, gb)`.

### `torsionalLoad`

**In plain words:** Tells you the force at which a thin open section, such as an angle or a channel, starts to twist along its length.

**Call:** `torsionalLoad(e, g, j, cw, lZ, r0)`.

### `flexuralTorsionalSymmetric`

**In plain words:** Tells you the buckling force of a column that bends and twists together, when the section has one line of symmetry.

**Call:** `flexuralTorsionalSymmetric(py, pz, h)`.

### `flexuralTorsionalLoad`

**In plain words:** Tells you the buckling force of a column that bends and twists together, when the section has no line of symmetry.

**Call:** `flexuralTorsionalLoad(px, py, pz, x0, y0, r0)`.

### `ltbMoment`

**In plain words:** Tells you the bending moment at which a deep, narrow beam twists and falls sideways. You need it when a beam has no side support along its span.

**Call:** `ltbMoment(e, g, iy, j, cw, l, k, kw)`.

### `ltbLength`

**In plain words:** Tells you how long a beam may span between side supports before a given moment makes it fall sideways. It is the reverse of `ltb_moment` with both factors at 1.

**Call:** `ltbLength(e, g, iy, j, cw, m)`.

### `plateKCompression`

**In plain words:** Tells you the buckling coefficient of a flat rectangular plate that is pushed along its length. Use it before `plate_critical_stress`.

**Call:** `plateKCompression(alpha)`.

### `plateKBiaxial`

**In plain words:** Tells you the buckling coefficient of a flat plate that is pushed along its length and also pushed or pulled across its width.

**Call:** `plateKBiaxial(alpha, phi)`.

### `plateCriticalStress`

**In plain words:** Tells you the stress at which a flat plate starts to buckle, when you know its coefficient, material, thickness and width.

**Call:** `plateCriticalStress(k, e, nu, t, b)`.

### `amplificationUniformLoad`

**In plain words:** Tells you by how much a compression force makes the bending of a column grow, when the sideways load is spread along the column.

**Call:** `amplificationUniformLoad(p)`.

### `amplificationPointLoad`

**In plain words:** Tells you by how much a compression force makes the bending of a column grow, when one sideways load acts at mid-span.

**Call:** `amplificationPointLoad(p)`.

### `amplificationEndMoments`

**In plain words:** Tells you by how much a compression force makes the bending of a column grow, when moments act at the two ends.

**Call:** `amplificationEndMoments(p, beta)`.

### `steppedColumnFactor`

**In plain words:** Tells you the buckling load of a column that has two parts with different sections. The base is fixed and the top is free. Use it for a stepped column.

**Call:** `steppedColumnFactor(e, i1, l1, n1, i2, l2, n2)`.

### `eulerLoadFoundation`

**In plain words:** Tells you the buckling load of a pinned column that rests on a continuous elastic support, such as soil. It also tells you how many half waves the buckled shape has.

**Call:** `eulerLoadFoundation(e, i, l, kF)`.

### `secantMaxStressUnequal`

**In plain words:** Tells you the largest stress in a column when the load is off the centre line by different amounts at the two ends. A negative `ecc_a` means that the column bends in a double curve.

**Call:** `secantMaxStressUnequal(sigma, e, slenderness, eccA, eccB)`.

### `secantYieldStressUnequal`

**In plain words:** Tells you the average stress at which a column first yields when the load is off the centre line by different amounts at the two ends. It never gives more than the Euler stress.

**Call:** `secantYieldStressUnequal(yieldStress, e, slenderness, eccA, eccB)`.

### `gForKBraced`

**In plain words:** Tells you the end restraint factor `G` of one end of a braced column when you know the effective length factor `K` that you want and the factor of the other end.

**Call:** `gForKBraced(k, gb)`.

### `gForKSway`

**In plain words:** Tells you the end restraint factor `G` of one end of a sway column when you know the effective length factor `K` that you want and the factor of the other end.

**Call:** `gForKSway(k, gb)`.

### `stabilityFunctions`

**In plain words:** Tells you the two stability functions `s` and `c` of a member that is pushed along its length. A frame analysis uses them for the end stiffness of the member.

**Call:** `stabilityFunctions(p)`.

### `amplificationFixedUniformEnd`

**In plain words:** Tells you by how much the bending moment at the ends of a beam-column with fixed ends grows under an even load, when it also carries a push along its length.

**Call:** `amplificationFixedUniformEnd(p)`.

### `amplificationFixedUniformMid`

**In plain words:** Tells you by how much the bending moment at mid-span of a beam-column with fixed ends grows under an even load, when it also carries a push along its length.

**Call:** `amplificationFixedUniformMid(p)`.

### `amplificationFixedPointLoad`

**In plain words:** Tells you by how much the bending moments of a beam-column with fixed ends grow under a point load at mid-span, when it also carries a push along its length. The ends and the mid-span have the same factor.

**Call:** `amplificationFixedPointLoad(p)`.

### `deflectionAmplificationUniformLoad`

**In plain words:** Tells you by how much the mid-span deflection of a pinned beam-column grows under an even load, when it also carries a push along its length.

**Call:** `deflectionAmplificationUniformLoad(p)`.

### `deflectionAmplificationPointLoad`

**In plain words:** Tells you by how much the mid-span deflection of a pinned beam-column grows under a point load at mid-span, when it also carries a push along its length.

**Call:** `deflectionAmplificationPointLoad(p)`.

### `deflectionAmplificationFixedUniformLoad`

**In plain words:** Tells you by how much the mid-span deflection of a beam-column with fixed ends grows under an even load, when it also carries a push along its length.

**Call:** `deflectionAmplificationFixedUniformLoad(p)`.

### `deflectionAmplificationFixedPointLoad`

**In plain words:** Tells you by how much the mid-span deflection of a beam-column with fixed ends grows under a point load at mid-span, when it also carries a push along its length.

**Call:** `deflectionAmplificationFixedPointLoad(p)`.

### `tangentModulus`

**In plain words:** Tells you the tangent modulus of a material at a given stress. This is the slope of its stress-strain curve, which gets smaller as the stress rises.

**Call:** `tangentModulus(e, sigma02, n, sigma)`.

### `tangentModulusStress`

**In plain words:** Tells you the buckling stress of a column in the plastic range, when you know the material curve. It uses the tangent modulus in place of the elastic modulus.

**Call:** `tangentModulusStress(e, sigma02, n, slenderness)`.

### `ltbMomentMonosymmetric`

**In plain words:** Tells you the bending moment at which an I-beam with unequal flanges starts to buckle sideways. Set `beta_x` to 0 for a beam with equal flanges.

**Call:** `ltbMomentMonosymmetric(e, g, iy, j, cw, betaX, l)`.

### `plateKCompressionClamped`

**In plain words:** Tells you the buckling coefficient of a flat plate that is pushed along its length, when the two long edges are clamped. Use it before `plate_critical_stress`.

**Call:** `plateKCompressionClamped(alpha)`.

### `plateKCompressionFreeEdge`

**In plain words:** Tells you the buckling coefficient of a flat plate that is pushed along its length, when one long edge is free and the other is simply supported. Use it before `plate_critical_stress`.

**Call:** `plateKCompressionFreeEdge(alpha, nu)`.

Not in this language: amplification_end_moments_ratio, amplification_fixed_point_load_ratio, amplification_fixed_uniform_end_ratio, amplification_fixed_uniform_mid_ratio, amplification_point_load_ratio, amplification_uniform_load_ratio, batch_force_scalar, batch_kernel, deflection_amplification_fixed_point_load_ratio, deflection_amplification_fixed_uniform_load_ratio, deflection_amplification_point_load_ratio, deflection_amplification_uniform_load_ratio, euler_load_batch, euler_load_foundation_ratio, euler_load_ratio, euler_slenderness_batch, euler_slenderness_ratio, euler_stress_batch, euler_stress_ratio, flexural_torsional_load_ratio, flexural_torsional_symmetric_ratio, g_for_k_braced_ratio, g_for_k_sway_ratio, johnson_stress_ratio, johnson_transition_ratio, k_braced_ratio, k_sway_ratio, ltb_length_ratio, ltb_moment_monosymmetric_ratio, ltb_moment_ratio, plate_critical_stress_ratio, plate_k_biaxial_ratio, plate_k_compression_clamped_ratio, plate_k_compression_free_edge_ratio, plate_k_compression_ratio, rankine_stress_ratio, secant_max_stress_ratio, secant_max_stress_unequal_ratio, secant_yield_stress_ratio, secant_yield_stress_unequal_ratio, stability_functions_ratio, stepped_column_factor_ratio, tangent_modulus_ratio, tangent_modulus_stress_ratio, torsional_load_ratio

<!-- functions:end -->

## Release notes

0.1.2: Kotlin layer over the Java package, with named and default arguments, `Double`, `Float` and `Measured` forms and results with field names.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-stability/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-stability/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
