# ricemath-stability for C# and .NET

**Languages:** [Rust](https://github.com/ricemath/ricemath-stability/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-stability/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-stability/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-stability/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-stability/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-stability/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-stability/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-stability/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-stability/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-stability/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-stability/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-stability/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-stability/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-stability/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-stability/blob/main/docs/excel-xll.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-stability/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-stability/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-stability/blob/main/docs/pages/under-construction.md#vb)

ricemath-stability gives you the elastic stability functions of mechanics for columns, beams and plates:
Euler loads, secant and Johnson stresses, effective length factors, torsional and lateral-torsional
loads, plate buckling and beam-column amplification. This package calls the same C library as the
other languages, so you get the same numbers. Results are elastic values, not design strengths.
Use one unit system for all inputs. Angles are in radians.

## Install

You need the .NET 10 SDK or later. The assembly is `RiceMath.Stability`. Build it from the source (steps below), or add it from NuGet when the package is there.

When the package is on NuGet, this command installs it:

```sh
dotnet add package RiceMath.Stability --version 0.1.2
```

Until then, build it from the source. Run these commands in a copy of this repository:

```sh
cargo build --release -p ricemath-stability-capi
dotnet build csharp/src/RiceMath.Stability.csproj
dotnet add reference /path/to/ricemath-stability/csharp/src/RiceMath.Stability.csproj
export RICEMATH_STABILITY_LIB=/path/to/ricemath-stability/target/release/libricemath_stability_capi.so
```

The environment variable `RICEMATH_STABILITY_LIB` names the C library. On macOS the file ends in `.dylib`. On Windows it is `ricemath_stability_capi.dll`.

The NuGet package holds the C library for these platforms, built by `.github/workflows/nuget.yml` on real runners:

| rid | Platform |
| --- | --- |
| `linux-x64` | Linux, x86-64 |
| `linux-arm64` | Linux, ARM64 |
| `osx-x64` | macOS, Intel |
| `osx-arm64` | macOS, Apple silicon |
| `win-x64` | Windows, x86-64 |
| `win-arm64` | Windows, ARM64 |

Every platform of this list is built. For any other platform, build the C library yourself and set `RICEMATH_STABILITY_LIB`.

The assembly calls the C library `ricemath_stability_capi`. The loader looks for it in this order:

1. The file that the environment variable `RICEMATH_STABILITY_LIB` names (a full path).
2. The library that the package holds, in `runtimes/<rid>/native/` next to your program.
3. The system search path.

The file name is `libricemath_stability_capi.so` on Linux, `libricemath_stability_capi.dylib` on macOS
and `ricemath_stability_capi.dll` on Windows. If none works, the error names the variable
`RICEMATH_STABILITY_LIB` and the file name that it expected.

## Example

Save this complete program as `Program.cs` in a project that uses the package:

```csharp
using System;
using System.Globalization;
using RiceMath.Stability;

double load = Stability.EulerLoad(200000.0, 1e6, 3000.0);
Console.WriteLine("Euler load: " + load.ToString("F6", CultureInfo.InvariantCulture) + " N");
try
{
    Stability.EulerLoad(200000.0, 1e6, 0.0);
}
catch (StabilityException error)
{
    Console.WriteLine(error.Kind + ": " + error.Field + ": " + error.Reason);
}
```

Run it with `dotnet run`. Output:

```text
Euler load: 219324.542246 N
InvalidInput: l_eff: must be finite and greater than 0
```

### F#

```fsharp
open RiceMath.Stability

let load = Stability.EulerLoad(200000.0, 1e6, 3000.0)
printfn "Euler load: %.6f N" load
```

### Visual Basic

```vb
Imports RiceMath.Stability

Module Example
    Sub Main()
        Dim load As Double = Stability.EulerLoad(200000.0, 1000000.0, 3000.0)
        Console.WriteLine("Euler load: " & load.ToString("F6", Globalization.CultureInfo.InvariantCulture) & " N")
    End Sub
End Module
```

## Numbers with an uncertainty

The [guide on numbers with an uncertainty](https://github.com/ricemath/ricemath-stability/blob/main/docs/guide/numbers-with-an-uncertainty.md) shows the plain call and the uncertain call side by side. Plain calls do not change: same signature, same result bits, no new argument and no new package.

Every in-scope method has one more overload with the same name. Each real argument is a `Measured` number `(Value, StdDev)`, in the order of the plain method. `Measured.Exact(x)` has a `StdDev` of 0.

```csharp
double plain = Stability.EulerLoad(200000.0, 8.0, 4.0);
UncertainResult result = Stability.EulerLoad(
    new Measured(200000.0, 20.0), new Measured(8.0, 0.0008), new Measured(4.0, 0.0004));
Console.WriteLine("Plain: " + plain.ToString("F3", CultureInfo.InvariantCulture));
Console.WriteLine("Uncertain: " + result.Value.ToString("F3", CultureInfo.InvariantCulture)
    + " +/- " + result.StdDev.ToString("F3", CultureInfo.InvariantCulture));
```

When two standard deviations of an input reach a limit of its range, the call still gives the full result. `Warnings` names the input and `ToString` shows it:

```csharp
UncertainResult near = Stability.EulerLoad(
    new Measured(200000.0, 20.0), new Measured(8.0, 0.0008), new Measured(4.0, 2.5));
Console.WriteLine("Warning: " + near.Warnings[0]);
```

<!-- expected output of the uncertain example -->
```text
Plain: 986960.440
Uncertain: 986960.440 +/- 241.755
Warning: near_limit: lEff
```

`Value` has the same bits as the plain result. `Gradient` holds the partial derivatives in the order of the inputs.
A method with two outputs gives `PlateUncertain`, `FoundationUncertain` or `StabilityFunctionsUncertain`.
An output that is a jump at a seam is not available: `IsAvailable` is false, `Reason` says why, and to read
`Value`, `StdDev` or `Gradient` throws `StabilityException` of kind `Unavailable`. When every output is a jump,
the call throws kind `Jump`. A `StdDev` that is negative, infinite or NaN throws with `Field` `std_dev`.

`Stability.Propagate(function, outputs, values, stdDevs, correlation)` is the lower-level method. It takes spans, and a
row-major correlation matrix (an empty span means the identity matrix), and calls the C function `rm_stability_<function>_propagate`.

## Errors

Every method either returns a result or throws `StabilityException`. The C status code never reaches you
as a number. The exception has these properties:

- `Kind`: an enum `StabilityErrorKind` with `InvalidInput`, `NotFinite`, `NotConverged`, `NullPointer`,
  `Panic`, `UnknownError`, `Jump` and `Unavailable`.
- `Field`: the name of the input at fault, such as `l_eff`. `Reason`: the plain text of the problem.
- `Position`: the zero-based argument position, or -1 if there is none.
- `Set`: a bit mask of the optional fields that hold a value: 1 `Expected`, 2 `Found`, 4 `Index`,
  8 `ExpectedValue` and 16 `FoundValue`.

A bad input does not stop the process. Catch the exception and go on. Calls may run on several threads
at the same time.

## Functions

Call the static methods of `Stability` in the namespace `RiceMath.Stability`.
Each method has a `double` overload and a `float` overload; pass all arguments as `float` to use the
second. Write `1.0` (not `1`) for a `double`, because the integer `1` selects the `float` overload.
A paired result is a `readonly record struct`: `PlateResult<T>(K, M)`, `FoundationResult<T>(Load, Mode)`
or `StabilityFunctionsResult<T>(S, C)`, with `T` as `double` or `float`.
The C header has no slice, callback or struct return, so no method needs a span or a delegate.

Functions of the C header with no method: `rm_stability_error_kind`. The exception reads the kind
of a status by itself, and a status code never goes back to you as a number.

### `EulerLoad`

**In plain words:** Tells you the force at which a long, thin, straight column starts to bend sideways. You need it when you check that a column is not too slim for its load.

**Call:** `Stability.EulerLoad(e, i, lEff)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | `double` or `float` | for example Pa | elastic modulus of the material, a stress | Finite, above 0 |
| `i` | `double` or `float` | length to the power 4 | second moment of area of the cross-section | Finite, above 0 |
| `l_eff` | `double` or `float` | length | effective length of the column | Finite, above 0 |


**Result:** The critical force, in the force unit that fits `e` and the lengths.

### `EulerStress`

**In plain words:** Tells you the stress at which a column of a given slenderness starts to bend sideways. Use it when you know the slenderness and not the section.

**Call:** `Stability.EulerStress(e, slenderness)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | `double` or `float` | stress | elastic modulus | Finite, above 0 |
| `slenderness` | `double` or `float` | no unit | effective length divided by radius of gyration | Finite, above 0 |


**Result:** The critical stress, in the unit of `e`.

### `EulerSlenderness`

**In plain words:** Tells you how slim a column may be before a given stress makes it bend sideways. It is the reverse of `euler_stress`.

**Call:** `Stability.EulerSlenderness(e, stress)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | `double` or `float` | stress | elastic modulus | Finite, above 0 |
| `stress` | `double` or `float` | none | target stress, same unit as `e` | Finite, above 0 |


**Result:** The slenderness (no unit).

### `SecantMaxStress`

**In plain words:** Tells you the largest stress in a column when the load does not push exactly on the centre line. Use it to see how much a small offset adds to the stress.

**Call:** `Stability.SecantMaxStress(sigma, e, slenderness, ecc)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sigma` | `double` or `float` | stress | average stress, force over area | Finite, 0 or more, and below the Euler stress of the column |
| `e` | `double` or `float` | none | elastic modulus, same unit | Finite, above 0 |
| `slenderness` | `double` or `float` | no unit | effective length over radius of gyration | Finite, above 0 |
| `ecc` | `double` or `float` | no unit | offset ratio, offset times distance to the edge over radius of gyration squared | Finite, 0 or more |


**Result:** The largest stress, in the unit of `sigma`.

### `SecantYieldStress`

**In plain words:** Tells you the average stress at which an offset column first starts to yield (the material starts to deform for good). It is the reverse of `secant_max_stress`.

**Call:** `Stability.SecantYieldStress(yieldStress, e, slenderness, ecc)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `yield_stress` | `double` or `float` | stress | yield stress of the material | Finite, above 0 |
| `e` | `double` or `float` | none | elastic modulus, same unit | Finite, above 0 |
| `slenderness` | `double` or `float` | none | no unit | Finite, above 0 |
| `ecc` | `double` or `float` | no unit | offset ratio, as for `secant_max_stress` | Finite, above 0 |


**Result:** The average stress at first yield, in the unit of `yield_stress`.

### `JohnsonTransition`

**In plain words:** Tells you the slenderness where two column rules meet. Below it the column fails by yielding. Above it the column bends sideways.

**Call:** `Stability.JohnsonTransition(yieldStress, e)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `yield_stress` | `double` or `float` | stress | yield stress | Finite, above 0 |
| `e` | `double` or `float` | none | elastic modulus, same unit | Finite, above 0 |


**Result:** The transition slenderness (no unit).

### `JohnsonStress`

**In plain words:** Tells you the failure stress of a column of a given slenderness, for short and long columns with one rule. Use it when a column may yield before it bends.

**Call:** `Stability.JohnsonStress(yieldStress, e, slenderness)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `yield_stress` | `double` or `float` | stress | yield stress | Finite, above 0 |
| `e` | `double` or `float` | none | elastic modulus, same unit | Finite, above 0 |
| `slenderness` | `double` or `float` | none | no unit | Finite, 0 or more |


**Result:** The stress, in the unit of `yield_stress`. A slenderness of 0 gives the yield stress.

### `RankineStress`

**In plain words:** Tells you the failure stress of a column by a second rule. This rule blends yielding and sideways bending in one smooth curve.

**Call:** `Stability.RankineStress(yieldStress, e, slenderness)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `yield_stress` | `double` or `float` | stress | yield stress | Finite, above 0 |
| `e` | `double` or `float` | none | elastic modulus, same unit | Finite, above 0 |
| `slenderness` | `double` or `float` | none | no unit | Finite, 0 or more |


**Result:** The stress, in the unit of `yield_stress`. A slenderness of 0 gives the yield stress.

### `KBraced`

**In plain words:** Tells you how long a column behaves, as a share of its real length, when the frame cannot sway. Use the answer with `euler_load`.

**Call:** `Stability.KBraced(ga, gb)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ga` | `double` or `float` | no unit | stiffness ratio at one end, the sum of column stiffness over the sum of beam stiffness | Finite, above 0. Tested from 0.000001 to 1000000 |
| `gb` | `double` or `float` | none | same ratio at the other end | Finite, above 0 |


**Result:** The effective length factor K (no unit).

### `KSway`

**In plain words:** Tells you how long a column behaves, as a share of its real length, when the frame can sway. The answer is more than 1.

**Call:** `Stability.KSway(ga, gb)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ga` | `double` or `float` | no unit | stiffness ratio at one end | Finite, above 0. Tested from 0.000001 to 1000000 |
| `gb` | `double` or `float` | none | same ratio at the other end | Finite, above 0 |


**Result:** The effective length factor K (no unit), above 1.

### `TorsionalLoad`

**In plain words:** Tells you the force at which a thin open section, such as an angle or a channel, starts to twist along its length.

**Call:** `Stability.TorsionalLoad(e, g, j, cw, lZ, r0)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | `double` or `float` | stress | elastic modulus | Finite, above 0 |
| `g` | `double` or `float` | stress | shear modulus | Finite, above 0 |
| `j` | `double` or `float` | length to the power 4 | torsion constant | Finite, above 0 |
| `cw` | `double` or `float` | length to the power 6 | warping constant | Finite, 0 or more |
| `l_z` | `double` or `float` | length | effective length for twisting | Finite, above 0 |
| `r0` | `double` or `float` | length | polar radius of gyration about the shear centre | Finite, above 0 |


**Result:** The force at which twisting starts.

### `FlexuralTorsionalSymmetric`

**In plain words:** Tells you the buckling force of a column that bends and twists together, when the section has one line of symmetry.

**Call:** `Stability.FlexuralTorsionalSymmetric(py, pz, h)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `py` | `double` or `float` | force | Euler force for bending | Finite, above 0 |
| `pz` | `double` or `float` | force | force for pure twisting | Finite, above 0 |
| `h` | `double` or `float` | no unit | shape factor | Above 0 and at most 1 |


**Result:** The smaller force at which bending and twisting buckle together.

### `FlexuralTorsionalLoad`

**In plain words:** Tells you the buckling force of a column that bends and twists together, when the section has no line of symmetry.

**Call:** `Stability.FlexuralTorsionalLoad(px, py, pz, x0, y0, r0)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `px` | `double` or `float` | force | Euler force about the first axis | Finite, above 0 |
| `py` | `double` or `float` | force | Euler force about the second axis | Finite, above 0 |
| `pz` | `double` or `float` | force | force for pure twisting | Finite, above 0 |
| `x0` | `double` or `float` | length | shear centre offset in the first direction | Finite; it may be negative |
| `y0` | `double` or `float` | length | shear centre offset in the second direction | Finite; it may be negative |
| `r0` | `double` or `float` | length | polar radius about the shear centre | Finite, above 0. Its square must be above `x0` squared plus `y0` squared |


**Result:** The smallest force at which bending and twisting buckle together.

### `LtbMoment`

**In plain words:** Tells you the bending moment at which a deep, narrow beam twists and falls sideways. You need it when a beam has no side support along its span.

**Call:** `Stability.LtbMoment(e, g, iy, j, cw, l, k, kw)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | `double` or `float` | stress | elastic modulus | Finite, above 0 |
| `g` | `double` or `float` | stress | shear modulus | Finite, above 0 |
| `iy` | `double` or `float` | length to the power 4 | second moment of area about the weak axis | Finite, above 0 |
| `j` | `double` or `float` | length to the power 4 | torsion constant | Finite, above 0 |
| `cw` | `double` or `float` | length to the power 6 | warping constant | Finite, 0 or more |
| `l` | `double` or `float` | length | span between side supports | Finite, above 0 |
| `k` | `double` or `float` | no unit | effective length factor for sideways bending | Finite, above 0 |
| `kw` | `double` or `float` | no unit | effective length factor for warping | Finite, above 0 |


**Result:** The critical moment (force times length).

### `LtbLength`

**In plain words:** Tells you how long a beam may span between side supports before a given moment makes it fall sideways. It is the reverse of `ltb_moment` with both factors at 1.

**Call:** `Stability.LtbLength(e, g, iy, j, cw, m)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | `double` or `float` | stress | elastic modulus | Finite, above 0 |
| `g` | `double` or `float` | stress | shear modulus | Finite, above 0 |
| `iy` | `double` or `float` | length to the power 4 | weak axis second moment of area | Finite, above 0 |
| `j` | `double` or `float` | length to the power 4 | torsion constant | Finite, above 0 |
| `cw` | `double` or `float` | length to the power 6 | warping constant | Finite, 0 or more |
| `m` | `double` or `float` | force times length | target moment | Finite, above 0 |


**Result:** The span (length).

### `PlateKCompression`

**In plain words:** Tells you the buckling coefficient of a flat rectangular plate that is pushed along its length. Use it before `plate_critical_stress`.

**Call:** `Stability.PlateKCompression(alpha)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `alpha` | `double` or `float` | no unit | length over width of the plate | Finite, above 0. Tested from 0.1 to 1000000 |


**Result:** A `PlateResult<double>` with two fields: `K`, the coefficient (no unit), and `M`, the number of half waves of the buckled shape (as a float).

### `PlateKBiaxial`

**In plain words:** Tells you the buckling coefficient of a flat plate that is pushed along its length and also pushed or pulled across its width.

**Call:** `Stability.PlateKBiaxial(alpha, phi)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `alpha` | `double` or `float` | no unit | length over width | Finite, above 0. Tested from 0.1 to 1000000 |
| `phi` | `double` or `float` | no unit | cross stress over length stress | Finite, at most 2. A negative value means a pull |


**Result:** A `PlateResult<double>` with two fields: `K`, the coefficient (no unit), and `M`, the number of half waves (as a float).

### `PlateCriticalStress`

**In plain words:** Tells you the stress at which a flat plate starts to buckle, when you know its coefficient, material, thickness and width.

**Call:** `Stability.PlateCriticalStress(k, e, nu, t, b)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | `double` or `float` | no unit | buckling coefficient | Finite, above 0 |
| `e` | `double` or `float` | stress | elastic modulus | Finite, above 0 |
| `nu` | `double` or `float` | no unit | Poisson's ratio of the material, how much it gets thinner when you stretch it | Finite, above -1 and at most 0.5 |
| `t` | `double` or `float` | length | plate thickness | Finite, above 0 |
| `b` | `double` or `float` | length, same unit as `t` | plate width | Finite, above 0 |


**Result:** The critical stress, in the unit of `e`.

### `AmplificationUniformLoad`

**In plain words:** Tells you by how much a compression force makes the bending of a column grow, when the sideways load is spread along the column.

**Call:** `Stability.AmplificationUniformLoad(p)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `double` or `float` | no unit | compression force over the Euler force of the column | Finite, 0 or more, and below 1 |


**Result:** The factor by which the bending grows (no unit).

### `AmplificationPointLoad`

**In plain words:** Tells you by how much a compression force makes the bending of a column grow, when one sideways load acts at mid-span.

**Call:** `Stability.AmplificationPointLoad(p)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `double` or `float` | no unit | compression force over the Euler force | Finite, 0 or more, and below 1 |


**Result:** The factor by which the bending grows (no unit).

### `AmplificationEndMoments`

**In plain words:** Tells you by how much a compression force makes the bending of a column grow, when moments act at the two ends.

**Call:** `Stability.AmplificationEndMoments(p, beta)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `double` or `float` | no unit | compression force over the Euler force | Finite, 0 or more, and below 1 |
| `beta` | `double` or `float` | no unit | ratio of the two end moments | Finite, from -1 to 1 |


**Result:** The factor by which the bending grows (no unit).

### `SteppedColumnFactor`

**In plain words:** Tells you the buckling load of a column that has two parts with different sections. The base is fixed and the top is free. Use it for a stepped column.

**Call:** `Stability.SteppedColumnFactor(e, i1, l1, n1, i2, l2, n2)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | `double` or `float` | stress, for example N/mm² | elastic modulus | finite, above 0 |
| `i1` | `double` or `float` | length⁴ | second moment of area of the base part | finite, above 0 |
| `l1` | `double` or `float` | length | length of the base part | finite, above 0 |
| `n1` | `double` or `float` | force | reference force on the base part: the top load plus the step load | finite, above 0 |
| `i2` | `double` or `float` | length⁴ | second moment of area of the top part | finite, above 0 |
| `l2` | `double` or `float` | length | length of the top part | finite, above 0 |
| `n2` | `double` or `float` | force | reference force on the top part: the top load | finite, above 0 |


**Result:** The smallest positive buckling load factor. Multiply it with the two reference forces to get the buckling forces. With reference forces of 1 it is the buckling load itself.

### `EulerLoadFoundation`

**In plain words:** Tells you the buckling load of a pinned column that rests on a continuous elastic support, such as soil. It also tells you how many half waves the buckled shape has.

**Call:** `Stability.EulerLoadFoundation(e, i, l, kF)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | `double` or `float` | stress, for example N/mm² | elastic modulus | finite, above 0 |
| `i` | `double` or `float` | length⁴ | second moment of area | finite, above 0 |
| `l` | `double` or `float` | length | column length | finite, above 0 |
| `k_f` | `double` or `float` | force/length² | foundation stiffness: force per length per deflection | finite, 0 or more |


**Result:** A `FoundationResult<double>` with two fields: `Load` is the critical force (in the force unit of the inputs), and `Mode` is the number of half waves of the buckled shape (a float). With `k_f = 0` the load is the Euler load and `Mode` is 1.

### `SecantMaxStressUnequal`

**In plain words:** Tells you the largest stress in a column when the load is off the centre line by different amounts at the two ends. A negative `ecc_a` means that the column bends in a double curve.

**Call:** `Stability.SecantMaxStressUnequal(sigma, e, slenderness, eccA, eccB)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sigma` | `double` or `float` | stress | average stress from the load | finite, 0 or more, below the Euler stress |
| `e` | `double` or `float` | stress | elastic modulus | finite, above 0 |
| `slenderness` | `double` or `float` | none | effective length over radius of gyration | finite, above 0 |
| `ecc_a` | `double` or `float` | none | end ratio at end a: offset times distance to the outer fibre over radius of gyration squared | finite, absolute value at most `ecc_b` |
| `ecc_b` | `double` or `float` | none | same ratio at end b | finite, at least the absolute value of `ecc_a` |


**Result:** The largest compressive stress, in the unit of `sigma`.

### `SecantYieldStressUnequal`

**In plain words:** Tells you the average stress at which a column first yields when the load is off the centre line by different amounts at the two ends. It never gives more than the Euler stress.

**Call:** `Stability.SecantYieldStressUnequal(yieldStress, e, slenderness, eccA, eccB)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `yield_stress` | `double` or `float` | stress | yield stress of the material | finite, above 0 |
| `e` | `double` or `float` | stress | elastic modulus | finite, above 0 |
| `slenderness` | `double` or `float` | none | effective length over radius of gyration | finite, above 0 |
| `ecc_a` | `double` or `float` | none | end ratio at end a (see `secant_max_stress_unequal`) | finite, absolute value at most `ecc_b` |
| `ecc_b` | `double` or `float` | none | end ratio at end b | finite, 0 or more |


**Result:** The average stress at first yield, in the unit of `yield_stress`. It is between 0 and the smaller of the yield stress and the Euler stress.

### `GForKBraced`

**In plain words:** Tells you the end restraint factor `G` of one end of a braced column when you know the effective length factor `K` that you want and the factor of the other end.

**Call:** `Stability.GForKBraced(k, gb)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | `double` or `float` | none | target effective length factor | finite, above 0.5 and below 1 |
| `gb` | `double` or `float` | none | end restraint factor of the other end | finite, above 0 |


**Result:** The end restraint factor of the first end (no unit).

### `GForKSway`

**In plain words:** Tells you the end restraint factor `G` of one end of a sway column when you know the effective length factor `K` that you want and the factor of the other end.

**Call:** `Stability.GForKSway(k, gb)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | `double` or `float` | none | target effective length factor | finite, above 1 |
| `gb` | `double` or `float` | none | end restraint factor of the other end | finite, above 0 |


**Result:** The end restraint factor of the first end (no unit).

### `StabilityFunctions`

**In plain words:** Tells you the two stability functions `s` and `c` of a member that is pushed along its length. A frame analysis uses them for the end stiffness of the member.

**Call:** `Stability.StabilityFunctions(p)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `double` or `float` | none | load over the Euler load of the member | finite, 0 or more, below 4 |


**Result:** A `StabilityFunctionsResult<double>` with two fields: `S` and `C` (no unit). At `p = 0`, `S` is 4 and `C` is 0.5.

### `AmplificationFixedUniformEnd`

**In plain words:** Tells you by how much the bending moment at the ends of a beam-column with fixed ends grows under an even load, when it also carries a push along its length.

**Call:** `Stability.AmplificationFixedUniformEnd(p)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `double` or `float` | none | load over the Euler load of the pinned member | finite, 0 or more, below 4 |


**Result:** The amplification factor (no unit). It is 1 when `p` is 0 and it grows with `p`.

### `AmplificationFixedUniformMid`

**In plain words:** Tells you by how much the bending moment at mid-span of a beam-column with fixed ends grows under an even load, when it also carries a push along its length.

**Call:** `Stability.AmplificationFixedUniformMid(p)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `double` or `float` | none | load over the Euler load of the pinned member | finite, 0 or more, below 4 |


**Result:** The amplification factor (no unit). It is 1 when `p` is 0 and it grows with `p`.

### `AmplificationFixedPointLoad`

**In plain words:** Tells you by how much the bending moments of a beam-column with fixed ends grow under a point load at mid-span, when it also carries a push along its length. The ends and the mid-span have the same factor.

**Call:** `Stability.AmplificationFixedPointLoad(p)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `double` or `float` | none | load over the Euler load of the pinned member | finite, 0 or more, below 4 |


**Result:** The amplification factor (no unit). It is 1 when `p` is 0 and it grows with `p`.

### `DeflectionAmplificationUniformLoad`

**In plain words:** Tells you by how much the mid-span deflection of a pinned beam-column grows under an even load, when it also carries a push along its length.

**Call:** `Stability.DeflectionAmplificationUniformLoad(p)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `double` or `float` | none | load over the Euler load of the pinned member | finite, 0 or more, below 1 |


**Result:** The deflection amplification factor (no unit). It is 1 when `p` is 0 and it grows with `p`.

### `DeflectionAmplificationPointLoad`

**In plain words:** Tells you by how much the mid-span deflection of a pinned beam-column grows under a point load at mid-span, when it also carries a push along its length.

**Call:** `Stability.DeflectionAmplificationPointLoad(p)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `double` or `float` | none | load over the Euler load of the pinned member | finite, 0 or more, below 1 |


**Result:** The deflection amplification factor (no unit). It is 1 when `p` is 0 and it grows with `p`.

### `DeflectionAmplificationFixedUniformLoad`

**In plain words:** Tells you by how much the mid-span deflection of a beam-column with fixed ends grows under an even load, when it also carries a push along its length.

**Call:** `Stability.DeflectionAmplificationFixedUniformLoad(p)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `double` or `float` | none | load over the Euler load of the pinned member | finite, 0 or more, below 4 |


**Result:** The deflection amplification factor (no unit). It is 1 when `p` is 0 and it grows with `p`.

### `DeflectionAmplificationFixedPointLoad`

**In plain words:** Tells you by how much the mid-span deflection of a beam-column with fixed ends grows under a point load at mid-span, when it also carries a push along its length.

**Call:** `Stability.DeflectionAmplificationFixedPointLoad(p)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `double` or `float` | none | load over the Euler load of the pinned member | finite, 0 or more, below 4 |


**Result:** The deflection amplification factor (no unit). It is 1 when `p` is 0 and it grows with `p`.

### `TangentModulus`

**In plain words:** Tells you the tangent modulus of a material at a given stress. This is the slope of its stress-strain curve, which gets smaller as the stress rises.

**Call:** `Stability.TangentModulus(e, sigma02, n, sigma)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | `double` or `float` | stress | elastic modulus | finite, above 0 |
| `sigma_02` | `double` or `float` | stress | stress at 0.2 % permanent strain | finite, above 0 |
| `n` | `double` or `float` | none | Ramberg-Osgood exponent: how sharply the curve bends | finite, above 1 |
| `sigma` | `double` or `float` | stress | stress at which you want the modulus | finite, 0 or more |


**Result:** The tangent modulus, in the unit of `e`. It equals `e` at zero stress.

### `TangentModulusStress`

**In plain words:** Tells you the buckling stress of a column in the plastic range, when you know the material curve. It uses the tangent modulus in place of the elastic modulus.

**Call:** `Stability.TangentModulusStress(e, sigma02, n, slenderness)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | `double` or `float` | stress | elastic modulus | finite, above 0 |
| `sigma_02` | `double` or `float` | stress | stress at 0.2 % permanent strain | finite, above 0 |
| `n` | `double` or `float` | none | Ramberg-Osgood exponent: how sharply the curve bends | finite, above 1 |
| `slenderness` | `double` or `float` | none | effective length over radius of gyration | finite, above 0 |


**Result:** The buckling stress, in the unit of `e`. It is below the Euler stress.

### `LtbMomentMonosymmetric`

**In plain words:** Tells you the bending moment at which an I-beam with unequal flanges starts to buckle sideways. Set `beta_x` to 0 for a beam with equal flanges.

**Call:** `Stability.LtbMomentMonosymmetric(e, g, iy, j, cw, betaX, l)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | `double` or `float` | stress | elastic modulus | finite, above 0 |
| `g` | `double` or `float` | stress | shear modulus | finite, above 0 |
| `iy` | `double` or `float` | length⁴ | second moment of area about the weak axis | finite, above 0 |
| `j` | `double` or `float` | length⁴ | torsion constant | finite, above 0 |
| `cw` | `double` or `float` | length⁶ | warping constant | finite, 0 or more |
| `beta_x` | `double` or `float` | length | asymmetry of the section; positive when the larger flange is in compression | finite |
| `l` | `double` or `float` | length | unbraced length | finite, above 0 |


**Result:** The critical moment, in the force unit of `e` times the length unit.

### `PlateKCompressionClamped`

**In plain words:** Tells you the buckling coefficient of a flat plate that is pushed along its length, when the two long edges are clamped. Use it before `plate_critical_stress`.

**Call:** `Stability.PlateKCompressionClamped(alpha)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `alpha` | `double` or `float` | none | length over width of the plate | finite, above 0 |


**Result:** A `PlateResult<double>` with two fields: `K` is the coefficient (no unit) and `M` is the number of half waves of the buckled shape (a float).

### `PlateKCompressionFreeEdge`

**In plain words:** Tells you the buckling coefficient of a flat plate that is pushed along its length, when one long edge is free and the other is simply supported. Use it before `plate_critical_stress`.

**Call:** `Stability.PlateKCompressionFreeEdge(alpha, nu)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `alpha` | `double` or `float` | none | length over width of the plate | finite, above 0 |
| `nu` | `double` or `float` | none | Poisson's ratio | finite, from 0 to 0.5 |


**Result:** The coefficient `k` (a float, no unit).


### `Version`

`Stability.Version()` returns the version of the loaded C library as a string.

### `ErrorKindName`

`Stability.ErrorKindName(int code)` returns the name of the error category of a C status, such as `invalid_input`.

Not in this language: euler_load_batch, euler_stress_batch, euler_slenderness_batch, batch_kernel, batch_force_scalar

## Release notes

0.1.2: C# and .NET binding with source-generated P/Invoke for every function of the C header.
Both precisions, paired records and one exception type with the C error detail are supported.

More about the library: https://github.com/ricemath/ricemath-stability/tree/main/csharp

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-stability/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-stability/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
