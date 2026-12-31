# ricemath-stability for Visual Basic

**Languages:** [Rust](https://github.com/ricemath/ricemath-stability/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-stability/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-stability/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-stability/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-stability/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-stability/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-stability/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-stability/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-stability/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-stability/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-stability/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-stability/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-stability/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-stability/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-stability/blob/main/docs/excel-xll.md) | [PHP](https://github.com/ricemath/ricemath-stability/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-stability/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-stability/blob/main/vb/README.md)

ricemath-stability gives you the elastic stability functions of mechanics for columns, beams and plates:
Euler loads, secant and Johnson stresses, effective length factors, torsional and lateral-torsional
loads, plate buckling and beam-column amplification. Buckling means that a part under push suddenly bends away.
This page is for VB.NET on .NET 10 or newer. A Visual Basic program calls the C# assembly `RiceMath.Stability`,
which calls the C library. Results are elastic values, not design strengths.
Use one unit system for all inputs. Angles are in radians.

VBA in Office (Excel macros) is not covered by this page. Use the [Excel page](https://github.com/ricemath/ricemath-stability/blob/main/docs/excel-xll.md).

## Install

You need the .NET SDK 10 or newer. Add the package:

```sh
dotnet add package RiceMath.Stability --version 0.1.2
```

If the registry does not have this version, build it from the source. You need Rust with `cargo` and a copy of this repository. Build the C library, then add a project reference to the assembly project:

```sh
cargo build --release -p ricemath-stability-capi
dotnet add reference /path/to/ricemath-stability/csharp/src/RiceMath.Stability.csproj
export RICEMATH_STABILITY_LIB=/path/to/ricemath-stability/target/release/libricemath_stability_capi.so
```

The project reference is a `ProjectReference` to `csharp/src/RiceMath.Stability.csproj`.
The variable `RICEMATH_STABILITY_LIB` names the built C library. On macOS the file ends in `.dylib`.
On Windows it is `ricemath_stability_capi.dll`.

## Example

Save this complete program as `Program.vb` in a project with that reference:

```vb
Imports System
Imports System.Globalization
Imports RiceMath.Stability

Module Example
    Sub Main()
        Dim load As Double = Stability.EulerLoad(200000.0, 1000000.0, 3000.0)
        Console.WriteLine("Euler load: " & load.ToString("F6", CultureInfo.InvariantCulture) & " N")
        Try
            Stability.EulerLoad(200000.0, 1000000.0, 0.0)
        Catch problem As StabilityException
            Console.WriteLine(problem.Kind.ToString() & ": " & problem.Field & ": " & problem.Reason)
        End Try
        Dim measured As UncertainResult = Stability.EulerLoad(
            New Measured(200000.0, 20.0), New Measured(8.0, 0.0008), New Measured(4.0, 0.0004))
        Console.WriteLine("Value: " & measured.Value.ToString("F3", CultureInfo.InvariantCulture) &
            " +/- " & measured.StdDev.ToString("F3", CultureInfo.InvariantCulture))
        Dim near As UncertainResult = Stability.EulerLoad(
            New Measured(200000.0, 20.0), New Measured(8.0, 0.0008), New Measured(4.0, 2.5))
        Console.WriteLine("Warning: " & near.Warnings(0))
    End Sub
End Module
```

Run it with `dotnet run`. Output:

<!-- expected output of the example -->
```text
Euler load: 219324.542246 N
InvalidInput: l_eff: must be finite and greater than 0
Value: 986960.440 +/- 241.755
Warning: near_limit: lEff
```

## Errors

Every function gives a result or throws `StabilityException`. Catch it with `Try` and `Catch`.
The exception has these properties:

- `Kind`: the kind of error, from `StabilityErrorKind`, for example `InvalidInput` or `NotFinite`.
- `Field`: the name of the input at fault, such as `l_eff`.
- `Reason`: the plain text of the problem.
- `Position`: the zero-based argument position, or -1 if there is none.

A bad input does not stop the process. Catch the exception and go on.

## Numbers with a standard deviation

A call can take `Measured` numbers. A `Measured` number is `New Measured(value, standardDeviation)`.
`Measured.Exact(x)` has a standard deviation of 0. The result is an `UncertainResult`:
`Value` is the same number as the plain call, `StdDev` is its standard deviation, and `Gradient` holds
the partial derivatives in the order of the inputs.

When two standard deviations of an input reach a limit of its range, the call still gives the full result.
`Warnings` holds a note such as `near_limit: lEff`. A result that is a jump at a seam is not available:
`IsAvailable` is false, and a read of `Value` throws `StabilityException` of kind `Unavailable`.
A standard deviation that is negative, infinite or NaN throws with `Field` `std_dev`.
`Stability.Propagate(function, outputs, values, stdDevs, correlation)` takes arrays and gives one result for each output.

## Functions

Call the shared functions of the class `Stability`. Each function has a `Double` overload and a `Single` overload.
Write `1.0`, not `1`, for a `Double`. A paired result is a structure: `PlateResult(Of Double)` has `K` and `M`,
`FoundationResult(Of Double)` has `Load` and `Mode`, and `StabilityFunctionsResult(Of Double)` has `S` and `C`.

| Function | What it does |
|---|---|
| `EulerLoad` | Tells you the force at which a long, thin, straight column starts to bend sideways. |
| `EulerStress` | Tells you the stress at which a column of a given slenderness starts to bend sideways. |
| `EulerSlenderness` | Tells you how slim a column may be before a given stress makes it bend sideways. |
| `SecantMaxStress` | Tells you the largest stress in a column when the load does not push exactly on the centre line. |
| `SecantYieldStress` | Tells you the average stress at which an offset column first starts to yield (the material starts to deform for good). |
| `JohnsonTransition` | Tells you the slenderness where two column rules meet. |
| `JohnsonStress` | Tells you the failure stress of a column of a given slenderness, for short and long columns with one rule. |
| `RankineStress` | Tells you the failure stress of a column by a second rule. |
| `KBraced` | Tells you how long a column behaves, as a share of its real length, when the frame cannot sway. |
| `KSway` | Tells you how long a column behaves, as a share of its real length, when the frame can sway. |
| `TorsionalLoad` | Tells you the force at which a thin open section, such as an angle or a channel, starts to twist along its length. |
| `FlexuralTorsionalSymmetric` | Tells you the buckling force of a column that bends and twists together, when the section has one line of symmetry. |
| `FlexuralTorsionalLoad` | Tells you the buckling force of a column that bends and twists together, when the section has no line of symmetry. |
| `LtbMoment` | Tells you the bending moment at which a deep, narrow beam twists and falls sideways. |
| `LtbLength` | Tells you how long a beam may span between side supports before a given moment makes it fall sideways. |
| `PlateKCompression` | Tells you the buckling coefficient of a flat rectangular plate that is pushed along its length. |
| `PlateKBiaxial` | Tells you the buckling coefficient of a flat plate that is pushed along its length and also pushed or pulled across its width. |
| `PlateCriticalStress` | Tells you the stress at which a flat plate starts to buckle, when you know its coefficient, material, thickness and width. |
| `AmplificationUniformLoad` | Tells you by how much a compression force makes the bending of a column grow, when the sideways load is spread along the column. |
| `AmplificationPointLoad` | Tells you by how much a compression force makes the bending of a column grow, when one sideways load acts at mid-span. |
| `AmplificationEndMoments` | Tells you by how much a compression force makes the bending of a column grow, when moments act at the two ends. |
| `SteppedColumnFactor` | Tells you the buckling load of a column that has two parts with different sections. |
| `EulerLoadFoundation` | Tells you the buckling load of a pinned column that rests on a continuous elastic support, such as soil. |
| `SecantMaxStressUnequal` | Tells you the largest stress in a column when the load is off the centre line by different amounts at the two ends. |
| `SecantYieldStressUnequal` | Tells you the average stress at which a column first yields when the load is off the centre line by different amounts at the two ends. |
| `GForKBraced` | Tells you the end restraint factor `G` of one end of a braced column when you know the effective length factor `K` that you want and the factor of the other end. |
| `GForKSway` | Tells you the end restraint factor `G` of one end of a sway column when you know the effective length factor `K` that you want and the factor of the other end. |
| `StabilityFunctions` | Tells you the two stability functions `s` and `c` of a member that is pushed along its length. |
| `AmplificationFixedUniformEnd` | Tells you by how much the bending moment at the ends of a beam-column with fixed ends grows under an even load, when it also carries a push along its length. |
| `AmplificationFixedUniformMid` | Tells you by how much the bending moment at mid-span of a beam-column with fixed ends grows under an even load, when it also carries a push along its length. |
| `AmplificationFixedPointLoad` | Tells you by how much the bending moments of a beam-column with fixed ends grow under a point load at mid-span, when it also carries a push along its length. |
| `DeflectionAmplificationUniformLoad` | Tells you by how much the mid-span deflection of a pinned beam-column grows under an even load, when it also carries a push along its length. |
| `DeflectionAmplificationPointLoad` | Tells you by how much the mid-span deflection of a pinned beam-column grows under a point load at mid-span, when it also carries a push along its length. |
| `DeflectionAmplificationFixedUniformLoad` | Tells you by how much the mid-span deflection of a beam-column with fixed ends grows under an even load, when it also carries a push along its length. |
| `DeflectionAmplificationFixedPointLoad` | Tells you by how much the mid-span deflection of a beam-column with fixed ends grows under a point load at mid-span, when it also carries a push along its length. |
| `TangentModulus` | Tells you the tangent modulus of a material at a given stress. |
| `TangentModulusStress` | Tells you the buckling stress of a column in the plastic range, when you know the material curve. |
| `LtbMomentMonosymmetric` | Tells you the bending moment at which an I-beam with unequal flanges starts to buckle sideways. |
| `PlateKCompressionClamped` | Tells you the buckling coefficient of a flat plate that is pushed along its length, when the two long edges are clamped. |
| `PlateKCompressionFreeEdge` | Tells you the buckling coefficient of a flat plate that is pushed along its length, when one long edge is free and the other is simply supported. |
| `Version` | See the section below. |
| `ErrorKindName` | See the section below. |

### `EulerLoad`

**In plain words:** Tells you the force at which a long, thin, straight column starts to bend sideways. You need it when you check that a column is not too slim for its load.

**Call:** `Stability.EulerLoad(e, i, lEff)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | `Double` or `Single` | for example Pa | elastic modulus of the material, a stress | Finite, above 0 |
| `i` | `Double` or `Single` | length to the power 4 | second moment of area of the cross-section | Finite, above 0 |
| `l_eff` | `Double` or `Single` | length | effective length of the column | Finite, above 0 |


**Result:** The critical force, in the force unit that fits `e` and the lengths.

### `EulerStress`

**In plain words:** Tells you the stress at which a column of a given slenderness starts to bend sideways. Use it when you know the slenderness and not the section.

**Call:** `Stability.EulerStress(e, slenderness)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | `Double` or `Single` | stress | elastic modulus | Finite, above 0 |
| `slenderness` | `Double` or `Single` | no unit | effective length divided by radius of gyration | Finite, above 0 |


**Result:** The critical stress, in the unit of `e`.

### `EulerSlenderness`

**In plain words:** Tells you how slim a column may be before a given stress makes it bend sideways. It is the reverse of `euler_stress`.

**Call:** `Stability.EulerSlenderness(e, stress)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | `Double` or `Single` | stress | elastic modulus | Finite, above 0 |
| `stress` | `Double` or `Single` | none | target stress, same unit as `e` | Finite, above 0 |


**Result:** The slenderness (no unit).

### `SecantMaxStress`

**In plain words:** Tells you the largest stress in a column when the load does not push exactly on the centre line. Use it to see how much a small offset adds to the stress.

**Call:** `Stability.SecantMaxStress(sigma, e, slenderness, ecc)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sigma` | `Double` or `Single` | stress | average stress, force over area | Finite, 0 or more, and below the Euler stress of the column |
| `e` | `Double` or `Single` | none | elastic modulus, same unit | Finite, above 0 |
| `slenderness` | `Double` or `Single` | no unit | effective length over radius of gyration | Finite, above 0 |
| `ecc` | `Double` or `Single` | no unit | offset ratio, offset times distance to the edge over radius of gyration squared | Finite, 0 or more |


**Result:** The largest stress, in the unit of `sigma`.

### `SecantYieldStress`

**In plain words:** Tells you the average stress at which an offset column first starts to yield (the material starts to deform for good). It is the reverse of `secant_max_stress`.

**Call:** `Stability.SecantYieldStress(yieldStress, e, slenderness, ecc)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `yield_stress` | `Double` or `Single` | stress | yield stress of the material | Finite, above 0 |
| `e` | `Double` or `Single` | none | elastic modulus, same unit | Finite, above 0 |
| `slenderness` | `Double` or `Single` | none | no unit | Finite, above 0 |
| `ecc` | `Double` or `Single` | no unit | offset ratio, as for `secant_max_stress` | Finite, above 0 |


**Result:** The average stress at first yield, in the unit of `yield_stress`.

### `JohnsonTransition`

**In plain words:** Tells you the slenderness where two column rules meet. Below it the column fails by yielding. Above it the column bends sideways.

**Call:** `Stability.JohnsonTransition(yieldStress, e)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `yield_stress` | `Double` or `Single` | stress | yield stress | Finite, above 0 |
| `e` | `Double` or `Single` | none | elastic modulus, same unit | Finite, above 0 |


**Result:** The transition slenderness (no unit).

### `JohnsonStress`

**In plain words:** Tells you the failure stress of a column of a given slenderness, for short and long columns with one rule. Use it when a column may yield before it bends.

**Call:** `Stability.JohnsonStress(yieldStress, e, slenderness)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `yield_stress` | `Double` or `Single` | stress | yield stress | Finite, above 0 |
| `e` | `Double` or `Single` | none | elastic modulus, same unit | Finite, above 0 |
| `slenderness` | `Double` or `Single` | none | no unit | Finite, 0 or more |


**Result:** The stress, in the unit of `yield_stress`. A slenderness of 0 gives the yield stress.

### `RankineStress`

**In plain words:** Tells you the failure stress of a column by a second rule. This rule blends yielding and sideways bending in one smooth curve.

**Call:** `Stability.RankineStress(yieldStress, e, slenderness)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `yield_stress` | `Double` or `Single` | stress | yield stress | Finite, above 0 |
| `e` | `Double` or `Single` | none | elastic modulus, same unit | Finite, above 0 |
| `slenderness` | `Double` or `Single` | none | no unit | Finite, 0 or more |


**Result:** The stress, in the unit of `yield_stress`. A slenderness of 0 gives the yield stress.

### `KBraced`

**In plain words:** Tells you how long a column behaves, as a share of its real length, when the frame cannot sway. Use the answer with `euler_load`.

**Call:** `Stability.KBraced(ga, gb)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ga` | `Double` or `Single` | no unit | stiffness ratio at one end, the sum of column stiffness over the sum of beam stiffness | Finite, above 0. Tested from 0.000001 to 1000000 |
| `gb` | `Double` or `Single` | none | same ratio at the other end | Finite, above 0 |


**Result:** The effective length factor K (no unit).

### `KSway`

**In plain words:** Tells you how long a column behaves, as a share of its real length, when the frame can sway. The answer is more than 1.

**Call:** `Stability.KSway(ga, gb)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ga` | `Double` or `Single` | no unit | stiffness ratio at one end | Finite, above 0. Tested from 0.000001 to 1000000 |
| `gb` | `Double` or `Single` | none | same ratio at the other end | Finite, above 0 |


**Result:** The effective length factor K (no unit), above 1.

### `TorsionalLoad`

**In plain words:** Tells you the force at which a thin open section, such as an angle or a channel, starts to twist along its length.

**Call:** `Stability.TorsionalLoad(e, g, j, cw, lZ, r0)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | `Double` or `Single` | stress | elastic modulus | Finite, above 0 |
| `g` | `Double` or `Single` | stress | shear modulus | Finite, above 0 |
| `j` | `Double` or `Single` | length to the power 4 | torsion constant | Finite, above 0 |
| `cw` | `Double` or `Single` | length to the power 6 | warping constant | Finite, 0 or more |
| `l_z` | `Double` or `Single` | length | effective length for twisting | Finite, above 0 |
| `r0` | `Double` or `Single` | length | polar radius of gyration about the shear centre | Finite, above 0 |


**Result:** The force at which twisting starts.

### `FlexuralTorsionalSymmetric`

**In plain words:** Tells you the buckling force of a column that bends and twists together, when the section has one line of symmetry.

**Call:** `Stability.FlexuralTorsionalSymmetric(py, pz, h)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `py` | `Double` or `Single` | force | Euler force for bending | Finite, above 0 |
| `pz` | `Double` or `Single` | force | force for pure twisting | Finite, above 0 |
| `h` | `Double` or `Single` | no unit | shape factor | Above 0 and at most 1 |


**Result:** The smaller force at which bending and twisting buckle together.

### `FlexuralTorsionalLoad`

**In plain words:** Tells you the buckling force of a column that bends and twists together, when the section has no line of symmetry.

**Call:** `Stability.FlexuralTorsionalLoad(px, py, pz, x0, y0, r0)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `px` | `Double` or `Single` | force | Euler force about the first axis | Finite, above 0 |
| `py` | `Double` or `Single` | force | Euler force about the second axis | Finite, above 0 |
| `pz` | `Double` or `Single` | force | force for pure twisting | Finite, above 0 |
| `x0` | `Double` or `Single` | length | shear centre offset in the first direction | Finite; it may be negative |
| `y0` | `Double` or `Single` | length | shear centre offset in the second direction | Finite; it may be negative |
| `r0` | `Double` or `Single` | length | polar radius about the shear centre | Finite, above 0. Its square must be above `x0` squared plus `y0` squared |


**Result:** The smallest force at which bending and twisting buckle together.

### `LtbMoment`

**In plain words:** Tells you the bending moment at which a deep, narrow beam twists and falls sideways. You need it when a beam has no side support along its span.

**Call:** `Stability.LtbMoment(e, g, iy, j, cw, l, k, kw)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | `Double` or `Single` | stress | elastic modulus | Finite, above 0 |
| `g` | `Double` or `Single` | stress | shear modulus | Finite, above 0 |
| `iy` | `Double` or `Single` | length to the power 4 | second moment of area about the weak axis | Finite, above 0 |
| `j` | `Double` or `Single` | length to the power 4 | torsion constant | Finite, above 0 |
| `cw` | `Double` or `Single` | length to the power 6 | warping constant | Finite, 0 or more |
| `l` | `Double` or `Single` | length | span between side supports | Finite, above 0 |
| `k` | `Double` or `Single` | no unit | effective length factor for sideways bending | Finite, above 0 |
| `kw` | `Double` or `Single` | no unit | effective length factor for warping | Finite, above 0 |


**Result:** The critical moment (force times length).

### `LtbLength`

**In plain words:** Tells you how long a beam may span between side supports before a given moment makes it fall sideways. It is the reverse of `ltb_moment` with both factors at 1.

**Call:** `Stability.LtbLength(e, g, iy, j, cw, m)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | `Double` or `Single` | stress | elastic modulus | Finite, above 0 |
| `g` | `Double` or `Single` | stress | shear modulus | Finite, above 0 |
| `iy` | `Double` or `Single` | length to the power 4 | weak axis second moment of area | Finite, above 0 |
| `j` | `Double` or `Single` | length to the power 4 | torsion constant | Finite, above 0 |
| `cw` | `Double` or `Single` | length to the power 6 | warping constant | Finite, 0 or more |
| `m` | `Double` or `Single` | force times length | target moment | Finite, above 0 |


**Result:** The span (length).

### `PlateKCompression`

**In plain words:** Tells you the buckling coefficient of a flat rectangular plate that is pushed along its length. Use it before `plate_critical_stress`.

**Call:** `Stability.PlateKCompression(alpha)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `alpha` | `Double` or `Single` | no unit | length over width of the plate | Finite, above 0. Tested from 0.1 to 1000000 |


**Result:** A `PlateResult<double>` with two fields: `K`, the coefficient (no unit), and `M`, the number of half waves of the buckled shape (as a float).

### `PlateKBiaxial`

**In plain words:** Tells you the buckling coefficient of a flat plate that is pushed along its length and also pushed or pulled across its width.

**Call:** `Stability.PlateKBiaxial(alpha, phi)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `alpha` | `Double` or `Single` | no unit | length over width | Finite, above 0. Tested from 0.1 to 1000000 |
| `phi` | `Double` or `Single` | no unit | cross stress over length stress | Finite, at most 2. A negative value means a pull |


**Result:** A `PlateResult<double>` with two fields: `K`, the coefficient (no unit), and `M`, the number of half waves (as a float).

### `PlateCriticalStress`

**In plain words:** Tells you the stress at which a flat plate starts to buckle, when you know its coefficient, material, thickness and width.

**Call:** `Stability.PlateCriticalStress(k, e, nu, t, b)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | `Double` or `Single` | no unit | buckling coefficient | Finite, above 0 |
| `e` | `Double` or `Single` | stress | elastic modulus | Finite, above 0 |
| `nu` | `Double` or `Single` | no unit | Poisson's ratio of the material, how much it gets thinner when you stretch it | Finite, above -1 and at most 0.5 |
| `t` | `Double` or `Single` | length | plate thickness | Finite, above 0 |
| `b` | `Double` or `Single` | length, same unit as `t` | plate width | Finite, above 0 |


**Result:** The critical stress, in the unit of `e`.

### `AmplificationUniformLoad`

**In plain words:** Tells you by how much a compression force makes the bending of a column grow, when the sideways load is spread along the column.

**Call:** `Stability.AmplificationUniformLoad(p)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `Double` or `Single` | no unit | compression force over the Euler force of the column | Finite, 0 or more, and below 1 |


**Result:** The factor by which the bending grows (no unit).

### `AmplificationPointLoad`

**In plain words:** Tells you by how much a compression force makes the bending of a column grow, when one sideways load acts at mid-span.

**Call:** `Stability.AmplificationPointLoad(p)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `Double` or `Single` | no unit | compression force over the Euler force | Finite, 0 or more, and below 1 |


**Result:** The factor by which the bending grows (no unit).

### `AmplificationEndMoments`

**In plain words:** Tells you by how much a compression force makes the bending of a column grow, when moments act at the two ends.

**Call:** `Stability.AmplificationEndMoments(p, beta)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `Double` or `Single` | no unit | compression force over the Euler force | Finite, 0 or more, and below 1 |
| `beta` | `Double` or `Single` | no unit | ratio of the two end moments | Finite, from -1 to 1 |


**Result:** The factor by which the bending grows (no unit).

### `SteppedColumnFactor`

**In plain words:** Tells you the buckling load of a column that has two parts with different sections. The base is fixed and the top is free. Use it for a stepped column.

**Call:** `Stability.SteppedColumnFactor(e, i1, l1, n1, i2, l2, n2)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | `Double` or `Single` | stress, for example N/mm² | elastic modulus | finite, above 0 |
| `i1` | `Double` or `Single` | length⁴ | second moment of area of the base part | finite, above 0 |
| `l1` | `Double` or `Single` | length | length of the base part | finite, above 0 |
| `n1` | `Double` or `Single` | force | reference force on the base part: the top load plus the step load | finite, above 0 |
| `i2` | `Double` or `Single` | length⁴ | second moment of area of the top part | finite, above 0 |
| `l2` | `Double` or `Single` | length | length of the top part | finite, above 0 |
| `n2` | `Double` or `Single` | force | reference force on the top part: the top load | finite, above 0 |


**Result:** The smallest positive buckling load factor. Multiply it with the two reference forces to get the buckling forces. With reference forces of 1 it is the buckling load itself.

### `EulerLoadFoundation`

**In plain words:** Tells you the buckling load of a pinned column that rests on a continuous elastic support, such as soil. It also tells you how many half waves the buckled shape has.

**Call:** `Stability.EulerLoadFoundation(e, i, l, kF)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | `Double` or `Single` | stress, for example N/mm² | elastic modulus | finite, above 0 |
| `i` | `Double` or `Single` | length⁴ | second moment of area | finite, above 0 |
| `l` | `Double` or `Single` | length | column length | finite, above 0 |
| `k_f` | `Double` or `Single` | force/length² | foundation stiffness: force per length per deflection | finite, 0 or more |


**Result:** A `FoundationResult<double>` with two fields: `Load` is the critical force (in the force unit of the inputs), and `Mode` is the number of half waves of the buckled shape (a float). With `k_f = 0` the load is the Euler load and `Mode` is 1.

### `SecantMaxStressUnequal`

**In plain words:** Tells you the largest stress in a column when the load is off the centre line by different amounts at the two ends. A negative `ecc_a` means that the column bends in a double curve.

**Call:** `Stability.SecantMaxStressUnequal(sigma, e, slenderness, eccA, eccB)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sigma` | `Double` or `Single` | stress | average stress from the load | finite, 0 or more, below the Euler stress |
| `e` | `Double` or `Single` | stress | elastic modulus | finite, above 0 |
| `slenderness` | `Double` or `Single` | none | effective length over radius of gyration | finite, above 0 |
| `ecc_a` | `Double` or `Single` | none | end ratio at end a: offset times distance to the outer fibre over radius of gyration squared | finite, absolute value at most `ecc_b` |
| `ecc_b` | `Double` or `Single` | none | same ratio at end b | finite, at least the absolute value of `ecc_a` |


**Result:** The largest compressive stress, in the unit of `sigma`.

### `SecantYieldStressUnequal`

**In plain words:** Tells you the average stress at which a column first yields when the load is off the centre line by different amounts at the two ends. It never gives more than the Euler stress.

**Call:** `Stability.SecantYieldStressUnequal(yieldStress, e, slenderness, eccA, eccB)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `yield_stress` | `Double` or `Single` | stress | yield stress of the material | finite, above 0 |
| `e` | `Double` or `Single` | stress | elastic modulus | finite, above 0 |
| `slenderness` | `Double` or `Single` | none | effective length over radius of gyration | finite, above 0 |
| `ecc_a` | `Double` or `Single` | none | end ratio at end a (see `secant_max_stress_unequal`) | finite, absolute value at most `ecc_b` |
| `ecc_b` | `Double` or `Single` | none | end ratio at end b | finite, 0 or more |


**Result:** The average stress at first yield, in the unit of `yield_stress`. It is between 0 and the smaller of the yield stress and the Euler stress.

### `GForKBraced`

**In plain words:** Tells you the end restraint factor `G` of one end of a braced column when you know the effective length factor `K` that you want and the factor of the other end.

**Call:** `Stability.GForKBraced(k, gb)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | `Double` or `Single` | none | target effective length factor | finite, above 0.5 and below 1 |
| `gb` | `Double` or `Single` | none | end restraint factor of the other end | finite, above 0 |


**Result:** The end restraint factor of the first end (no unit).

### `GForKSway`

**In plain words:** Tells you the end restraint factor `G` of one end of a sway column when you know the effective length factor `K` that you want and the factor of the other end.

**Call:** `Stability.GForKSway(k, gb)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | `Double` or `Single` | none | target effective length factor | finite, above 1 |
| `gb` | `Double` or `Single` | none | end restraint factor of the other end | finite, above 0 |


**Result:** The end restraint factor of the first end (no unit).

### `StabilityFunctions`

**In plain words:** Tells you the two stability functions `s` and `c` of a member that is pushed along its length. A frame analysis uses them for the end stiffness of the member.

**Call:** `Stability.StabilityFunctions(p)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `Double` or `Single` | none | load over the Euler load of the member | finite, 0 or more, below 4 |


**Result:** A `StabilityFunctionsResult<double>` with two fields: `S` and `C` (no unit). At `p = 0`, `S` is 4 and `C` is 0.5.

### `AmplificationFixedUniformEnd`

**In plain words:** Tells you by how much the bending moment at the ends of a beam-column with fixed ends grows under an even load, when it also carries a push along its length.

**Call:** `Stability.AmplificationFixedUniformEnd(p)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `Double` or `Single` | none | load over the Euler load of the pinned member | finite, 0 or more, below 4 |


**Result:** The amplification factor (no unit). It is 1 when `p` is 0 and it grows with `p`.

### `AmplificationFixedUniformMid`

**In plain words:** Tells you by how much the bending moment at mid-span of a beam-column with fixed ends grows under an even load, when it also carries a push along its length.

**Call:** `Stability.AmplificationFixedUniformMid(p)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `Double` or `Single` | none | load over the Euler load of the pinned member | finite, 0 or more, below 4 |


**Result:** The amplification factor (no unit). It is 1 when `p` is 0 and it grows with `p`.

### `AmplificationFixedPointLoad`

**In plain words:** Tells you by how much the bending moments of a beam-column with fixed ends grow under a point load at mid-span, when it also carries a push along its length. The ends and the mid-span have the same factor.

**Call:** `Stability.AmplificationFixedPointLoad(p)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `Double` or `Single` | none | load over the Euler load of the pinned member | finite, 0 or more, below 4 |


**Result:** The amplification factor (no unit). It is 1 when `p` is 0 and it grows with `p`.

### `DeflectionAmplificationUniformLoad`

**In plain words:** Tells you by how much the mid-span deflection of a pinned beam-column grows under an even load, when it also carries a push along its length.

**Call:** `Stability.DeflectionAmplificationUniformLoad(p)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `Double` or `Single` | none | load over the Euler load of the pinned member | finite, 0 or more, below 1 |


**Result:** The deflection amplification factor (no unit). It is 1 when `p` is 0 and it grows with `p`.

### `DeflectionAmplificationPointLoad`

**In plain words:** Tells you by how much the mid-span deflection of a pinned beam-column grows under a point load at mid-span, when it also carries a push along its length.

**Call:** `Stability.DeflectionAmplificationPointLoad(p)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `Double` or `Single` | none | load over the Euler load of the pinned member | finite, 0 or more, below 1 |


**Result:** The deflection amplification factor (no unit). It is 1 when `p` is 0 and it grows with `p`.

### `DeflectionAmplificationFixedUniformLoad`

**In plain words:** Tells you by how much the mid-span deflection of a beam-column with fixed ends grows under an even load, when it also carries a push along its length.

**Call:** `Stability.DeflectionAmplificationFixedUniformLoad(p)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `Double` or `Single` | none | load over the Euler load of the pinned member | finite, 0 or more, below 4 |


**Result:** The deflection amplification factor (no unit). It is 1 when `p` is 0 and it grows with `p`.

### `DeflectionAmplificationFixedPointLoad`

**In plain words:** Tells you by how much the mid-span deflection of a beam-column with fixed ends grows under a point load at mid-span, when it also carries a push along its length.

**Call:** `Stability.DeflectionAmplificationFixedPointLoad(p)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `Double` or `Single` | none | load over the Euler load of the pinned member | finite, 0 or more, below 4 |


**Result:** The deflection amplification factor (no unit). It is 1 when `p` is 0 and it grows with `p`.

### `TangentModulus`

**In plain words:** Tells you the tangent modulus of a material at a given stress. This is the slope of its stress-strain curve, which gets smaller as the stress rises.

**Call:** `Stability.TangentModulus(e, sigma02, n, sigma)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | `Double` or `Single` | stress | elastic modulus | finite, above 0 |
| `sigma_02` | `Double` or `Single` | stress | stress at 0.2 % permanent strain | finite, above 0 |
| `n` | `Double` or `Single` | none | Ramberg-Osgood exponent: how sharply the curve bends | finite, above 1 |
| `sigma` | `Double` or `Single` | stress | stress at which you want the modulus | finite, 0 or more |


**Result:** The tangent modulus, in the unit of `e`. It equals `e` at zero stress.

### `TangentModulusStress`

**In plain words:** Tells you the buckling stress of a column in the plastic range, when you know the material curve. It uses the tangent modulus in place of the elastic modulus.

**Call:** `Stability.TangentModulusStress(e, sigma02, n, slenderness)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | `Double` or `Single` | stress | elastic modulus | finite, above 0 |
| `sigma_02` | `Double` or `Single` | stress | stress at 0.2 % permanent strain | finite, above 0 |
| `n` | `Double` or `Single` | none | Ramberg-Osgood exponent: how sharply the curve bends | finite, above 1 |
| `slenderness` | `Double` or `Single` | none | effective length over radius of gyration | finite, above 0 |


**Result:** The buckling stress, in the unit of `e`. It is below the Euler stress.

### `LtbMomentMonosymmetric`

**In plain words:** Tells you the bending moment at which an I-beam with unequal flanges starts to buckle sideways. Set `beta_x` to 0 for a beam with equal flanges.

**Call:** `Stability.LtbMomentMonosymmetric(e, g, iy, j, cw, betaX, l)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | `Double` or `Single` | stress | elastic modulus | finite, above 0 |
| `g` | `Double` or `Single` | stress | shear modulus | finite, above 0 |
| `iy` | `Double` or `Single` | length⁴ | second moment of area about the weak axis | finite, above 0 |
| `j` | `Double` or `Single` | length⁴ | torsion constant | finite, above 0 |
| `cw` | `Double` or `Single` | length⁶ | warping constant | finite, 0 or more |
| `beta_x` | `Double` or `Single` | length | asymmetry of the section; positive when the larger flange is in compression | finite |
| `l` | `Double` or `Single` | length | unbraced length | finite, above 0 |


**Result:** The critical moment, in the force unit of `e` times the length unit.

### `PlateKCompressionClamped`

**In plain words:** Tells you the buckling coefficient of a flat plate that is pushed along its length, when the two long edges are clamped. Use it before `plate_critical_stress`.

**Call:** `Stability.PlateKCompressionClamped(alpha)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `alpha` | `Double` or `Single` | none | length over width of the plate | finite, above 0 |


**Result:** A `PlateResult<double>` with two fields: `K` is the coefficient (no unit) and `M` is the number of half waves of the buckled shape (a float).

### `PlateKCompressionFreeEdge`

**In plain words:** Tells you the buckling coefficient of a flat plate that is pushed along its length, when one long edge is free and the other is simply supported. Use it before `plate_critical_stress`.

**Call:** `Stability.PlateKCompressionFreeEdge(alpha, nu)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `alpha` | `Double` or `Single` | none | length over width of the plate | finite, above 0 |
| `nu` | `Double` or `Single` | none | Poisson's ratio | finite, from 0 to 0.5 |


**Result:** The coefficient `k` (a float, no unit).


### `Version`

`Stability.Version()` returns the version of the loaded C library as a string.

### `ErrorKindName`

`Stability.ErrorKindName(int code)` returns the name of the error category of a C status, such as `invalid_input`.

Not in this language: euler_load_batch, euler_stress_batch, euler_slenderness_batch, batch_kernel, batch_force_scalar

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-stability/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-stability/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
