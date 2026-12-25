# ricemath-stability for Java

**Languages:** [Rust](https://github.com/ricemath/ricemath-stability/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-stability/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-stability/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-stability/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-stability/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-stability/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-stability/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-stability/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-stability/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-stability/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-stability/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-stability/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-stability/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-stability/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-stability/blob/main/docs/excel-xll.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-stability/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-stability/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-stability/blob/main/docs/pages/under-construction.md#vb)

ricemath-stability is a library of small calculations for slim parts that can bend, twist or buckle. Buckling means that a part under push suddenly bends away, even when the material is still strong. A thin ruler that you push on its ends does this. Engineers who design columns, beams, steel frames and thin plates need these numbers. So do students and people who write tools for them. You give the library sizes, material values and loads, and it gives back a force, a stress or a length. For example, you give the stiffness of a steel column and its length, and `euler_load` tells you the force at which the column starts to bend sideways. The library has no design rules and no safety factors: it gives the pure physical values.

## Install

Use JDK 22 or later.

Until then, build it from the source. Run these commands in a copy of this repository:

```sh
cargo build --release -p ricemath-stability-capi
mkdir -p build/classes
javac --release 22 -d build/classes $(find java/src/main/java -name '*.java')
jar --create --file ricemath-stability.jar -C build/classes .
```

Run your program with the jar on the class path, `--enable-native-access=ALL-UNNAMED`, and the system property that names the C library:

```sh
java --enable-native-access=ALL-UNNAMED -Dricemath.stability.lib=/path/to/ricemath-stability/target/release/libricemath_stability_capi.so -cp ricemath-stability.jar:. Example
```

The package is not on Maven Central yet. When the package is on Maven Central, this command installs it. The jar then holds the C library for each platform, so you install no C library.

Maven:

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-stability</artifactId>
  <version>0.1.2</version>
</dependency>
```

Gradle (Groovy):

```groovy
implementation 'com.ricemath:ricemath-stability:0.1.2'
```

Gradle (Kotlin):

```kotlin
implementation("com.ricemath:ricemath-stability:0.1.2")
```

Run Java with `--enable-native-access=ALL-UNNAMED`.

Platforms in the jar:

| Platform | Jar entry |
|---|---|
| Linux, x86_64 | `native/linux-x86_64/libricemath_stability_capi.so` |
| Linux, aarch64 | `native/linux-aarch64/libricemath_stability_capi.so` |
| macOS, x86_64 | `native/macos-x86_64/libricemath_stability_capi.dylib` |
| macOS, aarch64 | `native/macos-aarch64/libricemath_stability_capi.dylib` |
| Windows, x86_64 | `native/windows-x86_64/ricemath_stability_capi.dll` |

The loader tries the property `-Dricemath.stability.lib` (an absolute path), then
`RICEMATH_STABILITY_LIB`, then the jar entry `native/<os>-<arch>/<file>`, then
`java.library.path` and the system library path.
A jar entry is written to a private temporary folder of the process, loaded, and removed at the end.
If the jar holds no library for your platform, the error names the platform and the property
`ricemath.stability.lib`. Then set the property to a C library of the same architecture as the JVM.

## Example

Save this complete program as `Example.java`:

```java
import com.ricemath.stability.Stability;
import com.ricemath.stability.StabilityException;
import java.util.Locale;

public class Example {
    public static void main(String[] args) {
        double load = Stability.eulerLoad(200000.0, 1e6, 3000.0);
        System.out.printf(Locale.ROOT, "Euler load: %.6f N%n", load);
        try {
            Stability.eulerLoad(200000.0, 1e6, 0.0);
        } catch (StabilityException error) {
            System.out.println(error.kind() + ": " + error.field() + ": " + error.reason());
        }
    }
}
```

Compile and run it on Linux:

```sh
javac --release 22 -cp ricemath-stability.jar Example.java
java --enable-native-access=ALL-UNNAMED -cp ricemath-stability.jar:. Example
```

On Windows, use `;` instead of `:` in the class path.

Output:

```text
Euler load: 219324.542246 N
INVALID_INPUT: l_eff: must be finite and greater than 0
```

## Numbers with an uncertainty

The [guide on numbers with an uncertainty](https://github.com/ricemath/ricemath-stability/blob/main/docs/guide/numbers-with-an-uncertainty.md) shows the plain call and the uncertain call side by side. The plain call does not change.

Every in-scope method also takes one `Measured` number `(value, stdDev)` for each input, in the order of the plain method.
`Measured.exact(x)` has a `stdDev` of 0.

```java
double plain = Stability.eulerLoad(200000.0, 8.0, 4.0);
UncertainResult uncertain = Stability.eulerLoad(
    new Measured(200000.0, 20.0), new Measured(8.0, 0.0008), new Measured(4.0, 0.0004));
System.out.println(uncertain.value() + " +- " + uncertain.stdDev());
```

`uncertain.value()` has the same bits as the plain result. `gradient()` holds the partial derivatives in the order of the
inputs. `warnings()` holds `near_limit: input <n>` when two standard deviations reach an input limit or a corner; the call
still gives the result. A point where the C function gives an error raises `StabilityException` with the reason and the input.

Plain calls do not change: same signature, same result bits, no new argument.

## Errors and memory

`StabilityException` is unchecked. `kind()` gives an enum: `INVALID_INPUT`,
`NOT_FINITE`, `NOT_CONVERGED`, `NULL_POINTER`, `PANIC` or `UNKNOWN_ERROR`.
`field()` and `reason()` name the input and the problem. `position()` gives the
zero-based C argument position, or -1 if none is supplied.
The C status is consumed by the binding, so callers receive a result or an exception.
`set()` is the bit mask for optional detail fields: 1 for `expected()`, 2 for
`found()`, 4 for `index()`, 8 for `expectedValue()` and 16 for `foundValue()`.
The count fields keep the unsigned C bits in Java `long`; use `Long.toUnsignedString`
if a value exceeds the signed range. The kind and position carry the information
from the C `code` field.
Each numeric call uses a confined arena. Results and error text are copied before
it closes. The library stays loaded for the JVM lifetime. Calls may run on several
threads at once.

## Functions

Call static methods on `Stability` in `com.ricemath.stability`.
Each numerical method has a `double` overload and a `float` overload. Pass all
arguments as `float` to select the latter. The return precision follows the inputs.
Use consistent units; angles are radians. These are elastic mechanics values.
A paired result is an immutable record: `PlateResult(k, m)`,
`FoundationResult(load, mode)` or `StabilityFunctions(s, c)`. The float records
have an `F32` suffix and float components.
The C header exposes no slices, callbacks or struct return values.
No header function is excluded from this Java package.

### `eulerLoad`

**In plain words:** Tells you the force at which a long, thin, straight column starts to bend sideways. You need it when you check that a column is not too slim for its load.

**Call:** `eulerLoad(e, i, lEff)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | `double` or `float` | for example Pa | elastic modulus of the material, a stress | Finite, above 0 |
| `i` | `double` or `float` | length to the power 4 | second moment of area of the cross-section | Finite, above 0 |
| `l_eff` | `double` or `float` | length | effective length of the column | Finite, above 0 |


**Result:** The critical force, in the force unit that fits `e` and the lengths.

### `eulerStress`

**In plain words:** Tells you the stress at which a column of a given slenderness starts to bend sideways. Use it when you know the slenderness and not the section.

**Call:** `eulerStress(e, slenderness)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | `double` or `float` | stress | elastic modulus | Finite, above 0 |
| `slenderness` | `double` or `float` | no unit | effective length divided by radius of gyration | Finite, above 0 |


**Result:** The critical stress, in the unit of `e`.

### `eulerSlenderness`

**In plain words:** Tells you how slim a column may be before a given stress makes it bend sideways. It is the reverse of `euler_stress`.

**Call:** `eulerSlenderness(e, stress)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | `double` or `float` | stress | elastic modulus | Finite, above 0 |
| `stress` | `double` or `float` | none | target stress, same unit as `e` | Finite, above 0 |


**Result:** The slenderness (no unit).

### `secantMaxStress`

**In plain words:** Tells you the largest stress in a column when the load does not push exactly on the centre line. Use it to see how much a small offset adds to the stress.

**Call:** `secantMaxStress(sigma, e, slenderness, ecc)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sigma` | `double` or `float` | stress | average stress, force over area | Finite, 0 or more, and below the Euler stress of the column |
| `e` | `double` or `float` | none | elastic modulus, same unit | Finite, above 0 |
| `slenderness` | `double` or `float` | no unit | effective length over radius of gyration | Finite, above 0 |
| `ecc` | `double` or `float` | no unit | offset ratio, offset times distance to the edge over radius of gyration squared | Finite, 0 or more |


**Result:** The largest stress, in the unit of `sigma`.

### `secantYieldStress`

**In plain words:** Tells you the average stress at which an offset column first starts to yield (the material starts to deform for good). It is the reverse of `secant_max_stress`.

**Call:** `secantYieldStress(yieldStress, e, slenderness, ecc)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `yield_stress` | `double` or `float` | stress | yield stress of the material | Finite, above 0 |
| `e` | `double` or `float` | none | elastic modulus, same unit | Finite, above 0 |
| `slenderness` | `double` or `float` | none | no unit | Finite, above 0 |
| `ecc` | `double` or `float` | no unit | offset ratio, as for `secant_max_stress` | Finite, above 0 |


**Result:** The average stress at first yield, in the unit of `yield_stress`.

### `johnsonTransition`

**In plain words:** Tells you the slenderness where two column rules meet. Below it the column fails by yielding. Above it the column bends sideways.

**Call:** `johnsonTransition(yieldStress, e)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `yield_stress` | `double` or `float` | stress | yield stress | Finite, above 0 |
| `e` | `double` or `float` | none | elastic modulus, same unit | Finite, above 0 |


**Result:** The transition slenderness (no unit).

### `johnsonStress`

**In plain words:** Tells you the failure stress of a column of a given slenderness, for short and long columns with one rule. Use it when a column may yield before it bends.

**Call:** `johnsonStress(yieldStress, e, slenderness)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `yield_stress` | `double` or `float` | stress | yield stress | Finite, above 0 |
| `e` | `double` or `float` | none | elastic modulus, same unit | Finite, above 0 |
| `slenderness` | `double` or `float` | none | no unit | Finite, 0 or more |


**Result:** The stress, in the unit of `yield_stress`. A slenderness of 0 gives the yield stress.

### `rankineStress`

**In plain words:** Tells you the failure stress of a column by a second rule. This rule blends yielding and sideways bending in one smooth curve.

**Call:** `rankineStress(yieldStress, e, slenderness)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `yield_stress` | `double` or `float` | stress | yield stress | Finite, above 0 |
| `e` | `double` or `float` | none | elastic modulus, same unit | Finite, above 0 |
| `slenderness` | `double` or `float` | none | no unit | Finite, 0 or more |


**Result:** The stress, in the unit of `yield_stress`. A slenderness of 0 gives the yield stress.

### `kBraced`

**In plain words:** Tells you how long a column behaves, as a share of its real length, when the frame cannot sway. Use the answer with `euler_load`.

**Call:** `kBraced(ga, gb)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ga` | `double` or `float` | no unit | stiffness ratio at one end, the sum of column stiffness over the sum of beam stiffness | Finite, above 0. Tested from 0.000001 to 1000000 |
| `gb` | `double` or `float` | none | same ratio at the other end | Finite, above 0 |


**Result:** The effective length factor K (no unit).

### `kSway`

**In plain words:** Tells you how long a column behaves, as a share of its real length, when the frame can sway. The answer is more than 1.

**Call:** `kSway(ga, gb)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ga` | `double` or `float` | no unit | stiffness ratio at one end | Finite, above 0. Tested from 0.000001 to 1000000 |
| `gb` | `double` or `float` | none | same ratio at the other end | Finite, above 0 |


**Result:** The effective length factor K (no unit), above 1.

### `torsionalLoad`

**In plain words:** Tells you the force at which a thin open section, such as an angle or a channel, starts to twist along its length.

**Call:** `torsionalLoad(e, g, j, cw, lZ, r0)`.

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

### `flexuralTorsionalSymmetric`

**In plain words:** Tells you the buckling force of a column that bends and twists together, when the section has one line of symmetry.

**Call:** `flexuralTorsionalSymmetric(py, pz, h)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `py` | `double` or `float` | force | Euler force for bending | Finite, above 0 |
| `pz` | `double` or `float` | force | force for pure twisting | Finite, above 0 |
| `h` | `double` or `float` | no unit | shape factor | Above 0 and at most 1 |


**Result:** The smaller force at which bending and twisting buckle together.

### `flexuralTorsionalLoad`

**In plain words:** Tells you the buckling force of a column that bends and twists together, when the section has no line of symmetry.

**Call:** `flexuralTorsionalLoad(px, py, pz, x0, y0, r0)`.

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

### `ltbMoment`

**In plain words:** Tells you the bending moment at which a deep, narrow beam twists and falls sideways. You need it when a beam has no side support along its span.

**Call:** `ltbMoment(e, g, iy, j, cw, l, k, kw)`.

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

### `ltbLength`

**In plain words:** Tells you how long a beam may span between side supports before a given moment makes it fall sideways. It is the reverse of `ltb_moment` with both factors at 1.

**Call:** `ltbLength(e, g, iy, j, cw, m)`.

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

### `plateKCompression`

**In plain words:** Tells you the buckling coefficient of a flat rectangular plate that is pushed along its length. Use it before `plate_critical_stress`.

**Call:** `plateKCompression(alpha)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `alpha` | `double` or `float` | no unit | length over width of the plate | Finite, above 0. Tested from 0.1 to 1000000 |


**Result:** A `PlateResult` with two fields: `k`, the coefficient (no unit), and `m`, the number of half waves of the buckled shape (as a float).

### `plateKBiaxial`

**In plain words:** Tells you the buckling coefficient of a flat plate that is pushed along its length and also pushed or pulled across its width.

**Call:** `plateKBiaxial(alpha, phi)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `alpha` | `double` or `float` | no unit | length over width | Finite, above 0. Tested from 0.1 to 1000000 |
| `phi` | `double` or `float` | no unit | cross stress over length stress | Finite, at most 2. A negative value means a pull |


**Result:** A `PlateResult` with two fields: `k`, the coefficient (no unit), and `m`, the number of half waves (as a float).

### `plateCriticalStress`

**In plain words:** Tells you the stress at which a flat plate starts to buckle, when you know its coefficient, material, thickness and width.

**Call:** `plateCriticalStress(k, e, nu, t, b)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | `double` or `float` | no unit | buckling coefficient | Finite, above 0 |
| `e` | `double` or `float` | stress | elastic modulus | Finite, above 0 |
| `nu` | `double` or `float` | no unit | Poisson's ratio of the material, how much it gets thinner when you stretch it | Finite, above -1 and at most 0.5 |
| `t` | `double` or `float` | length | plate thickness | Finite, above 0 |
| `b` | `double` or `float` | length, same unit as `t` | plate width | Finite, above 0 |


**Result:** The critical stress, in the unit of `e`.

### `amplificationUniformLoad`

**In plain words:** Tells you by how much a compression force makes the bending of a column grow, when the sideways load is spread along the column.

**Call:** `amplificationUniformLoad(p)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `double` or `float` | no unit | compression force over the Euler force of the column | Finite, 0 or more, and below 1 |


**Result:** The factor by which the bending grows (no unit).

### `amplificationPointLoad`

**In plain words:** Tells you by how much a compression force makes the bending of a column grow, when one sideways load acts at mid-span.

**Call:** `amplificationPointLoad(p)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `double` or `float` | no unit | compression force over the Euler force | Finite, 0 or more, and below 1 |


**Result:** The factor by which the bending grows (no unit).

### `amplificationEndMoments`

**In plain words:** Tells you by how much a compression force makes the bending of a column grow, when moments act at the two ends.

**Call:** `amplificationEndMoments(p, beta)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `double` or `float` | no unit | compression force over the Euler force | Finite, 0 or more, and below 1 |
| `beta` | `double` or `float` | no unit | ratio of the two end moments | Finite, from -1 to 1 |


**Result:** The factor by which the bending grows (no unit).

### `steppedColumnFactor`

**In plain words:** Tells you the buckling load of a column that has two parts with different sections. The base is fixed and the top is free. Use it for a stepped column.

**Call:** `steppedColumnFactor(e, i1, l1, n1, i2, l2, n2)`.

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

### `eulerLoadFoundation`

**In plain words:** Tells you the buckling load of a pinned column that rests on a continuous elastic support, such as soil. It also tells you how many half waves the buckled shape has.

**Call:** `eulerLoadFoundation(e, i, l, kF)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | `double` or `float` | stress, for example N/mm² | elastic modulus | finite, above 0 |
| `i` | `double` or `float` | length⁴ | second moment of area | finite, above 0 |
| `l` | `double` or `float` | length | column length | finite, above 0 |
| `k_f` | `double` or `float` | force/length² | foundation stiffness: force per length per deflection | finite, 0 or more |


**Result:** A `FoundationResult` with two fields: `load` is the critical force (in the force unit of the inputs), and `mode` is the number of half waves of the buckled shape (a float). With `k_f = 0` the load is the Euler load and `mode` is 1.

### `secantMaxStressUnequal`

**In plain words:** Tells you the largest stress in a column when the load is off the centre line by different amounts at the two ends. A negative `ecc_a` means that the column bends in a double curve.

**Call:** `secantMaxStressUnequal(sigma, e, slenderness, eccA, eccB)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sigma` | `double` or `float` | stress | average stress from the load | finite, 0 or more, below the Euler stress |
| `e` | `double` or `float` | stress | elastic modulus | finite, above 0 |
| `slenderness` | `double` or `float` | none | effective length over radius of gyration | finite, above 0 |
| `ecc_a` | `double` or `float` | none | end ratio at end a: offset times distance to the outer fibre over radius of gyration squared | finite, absolute value at most `ecc_b` |
| `ecc_b` | `double` or `float` | none | same ratio at end b | finite, at least the absolute value of `ecc_a` |


**Result:** The largest compressive stress, in the unit of `sigma`.

### `secantYieldStressUnequal`

**In plain words:** Tells you the average stress at which a column first yields when the load is off the centre line by different amounts at the two ends. It never gives more than the Euler stress.

**Call:** `secantYieldStressUnequal(yieldStress, e, slenderness, eccA, eccB)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `yield_stress` | `double` or `float` | stress | yield stress of the material | finite, above 0 |
| `e` | `double` or `float` | stress | elastic modulus | finite, above 0 |
| `slenderness` | `double` or `float` | none | effective length over radius of gyration | finite, above 0 |
| `ecc_a` | `double` or `float` | none | end ratio at end a (see `secant_max_stress_unequal`) | finite, absolute value at most `ecc_b` |
| `ecc_b` | `double` or `float` | none | end ratio at end b | finite, 0 or more |


**Result:** The average stress at first yield, in the unit of `yield_stress`. It is between 0 and the smaller of the yield stress and the Euler stress.

### `gForKBraced`

**In plain words:** Tells you the end restraint factor `G` of one end of a braced column when you know the effective length factor `K` that you want and the factor of the other end.

**Call:** `gForKBraced(k, gb)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | `double` or `float` | none | target effective length factor | finite, above 0.5 and below 1 |
| `gb` | `double` or `float` | none | end restraint factor of the other end | finite, above 0 |


**Result:** The end restraint factor of the first end (no unit).

### `gForKSway`

**In plain words:** Tells you the end restraint factor `G` of one end of a sway column when you know the effective length factor `K` that you want and the factor of the other end.

**Call:** `gForKSway(k, gb)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | `double` or `float` | none | target effective length factor | finite, above 1 |
| `gb` | `double` or `float` | none | end restraint factor of the other end | finite, above 0 |


**Result:** The end restraint factor of the first end (no unit).

### `stabilityFunctions`

**In plain words:** Tells you the two stability functions `s` and `c` of a member that is pushed along its length. A frame analysis uses them for the end stiffness of the member.

**Call:** `stabilityFunctions(p)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `double` or `float` | none | load over the Euler load of the member | finite, 0 or more, below 4 |


**Result:** A `StabilityFunctions` with two fields: `s` and `c` (no unit). At `p = 0`, `s` is 4 and `c` is 0.5.

### `amplificationFixedUniformEnd`

**In plain words:** Tells you by how much the bending moment at the ends of a beam-column with fixed ends grows under an even load, when it also carries a push along its length.

**Call:** `amplificationFixedUniformEnd(p)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `double` or `float` | none | load over the Euler load of the pinned member | finite, 0 or more, below 4 |


**Result:** The amplification factor (no unit). It is 1 when `p` is 0 and it grows with `p`.

### `amplificationFixedUniformMid`

**In plain words:** Tells you by how much the bending moment at mid-span of a beam-column with fixed ends grows under an even load, when it also carries a push along its length.

**Call:** `amplificationFixedUniformMid(p)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `double` or `float` | none | load over the Euler load of the pinned member | finite, 0 or more, below 4 |


**Result:** The amplification factor (no unit). It is 1 when `p` is 0 and it grows with `p`.

### `amplificationFixedPointLoad`

**In plain words:** Tells you by how much the bending moments of a beam-column with fixed ends grow under a point load at mid-span, when it also carries a push along its length. The ends and the mid-span have the same factor.

**Call:** `amplificationFixedPointLoad(p)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `double` or `float` | none | load over the Euler load of the pinned member | finite, 0 or more, below 4 |


**Result:** The amplification factor (no unit). It is 1 when `p` is 0 and it grows with `p`.

### `deflectionAmplificationUniformLoad`

**In plain words:** Tells you by how much the mid-span deflection of a pinned beam-column grows under an even load, when it also carries a push along its length.

**Call:** `deflectionAmplificationUniformLoad(p)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `double` or `float` | none | load over the Euler load of the pinned member | finite, 0 or more, below 1 |


**Result:** The deflection amplification factor (no unit). It is 1 when `p` is 0 and it grows with `p`.

### `deflectionAmplificationPointLoad`

**In plain words:** Tells you by how much the mid-span deflection of a pinned beam-column grows under a point load at mid-span, when it also carries a push along its length.

**Call:** `deflectionAmplificationPointLoad(p)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `double` or `float` | none | load over the Euler load of the pinned member | finite, 0 or more, below 1 |


**Result:** The deflection amplification factor (no unit). It is 1 when `p` is 0 and it grows with `p`.

### `deflectionAmplificationFixedUniformLoad`

**In plain words:** Tells you by how much the mid-span deflection of a beam-column with fixed ends grows under an even load, when it also carries a push along its length.

**Call:** `deflectionAmplificationFixedUniformLoad(p)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `double` or `float` | none | load over the Euler load of the pinned member | finite, 0 or more, below 4 |


**Result:** The deflection amplification factor (no unit). It is 1 when `p` is 0 and it grows with `p`.

### `deflectionAmplificationFixedPointLoad`

**In plain words:** Tells you by how much the mid-span deflection of a beam-column with fixed ends grows under a point load at mid-span, when it also carries a push along its length.

**Call:** `deflectionAmplificationFixedPointLoad(p)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `double` or `float` | none | load over the Euler load of the pinned member | finite, 0 or more, below 4 |


**Result:** The deflection amplification factor (no unit). It is 1 when `p` is 0 and it grows with `p`.

### `tangentModulus`

**In plain words:** Tells you the tangent modulus of a material at a given stress. This is the slope of its stress-strain curve, which gets smaller as the stress rises.

**Call:** `tangentModulus(e, sigma02, n, sigma)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | `double` or `float` | stress | elastic modulus | finite, above 0 |
| `sigma_02` | `double` or `float` | stress | stress at 0.2 % permanent strain | finite, above 0 |
| `n` | `double` or `float` | none | Ramberg-Osgood exponent: how sharply the curve bends | finite, above 1 |
| `sigma` | `double` or `float` | stress | stress at which you want the modulus | finite, 0 or more |


**Result:** The tangent modulus, in the unit of `e`. It equals `e` at zero stress.

### `tangentModulusStress`

**In plain words:** Tells you the buckling stress of a column in the plastic range, when you know the material curve. It uses the tangent modulus in place of the elastic modulus.

**Call:** `tangentModulusStress(e, sigma02, n, slenderness)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | `double` or `float` | stress | elastic modulus | finite, above 0 |
| `sigma_02` | `double` or `float` | stress | stress at 0.2 % permanent strain | finite, above 0 |
| `n` | `double` or `float` | none | Ramberg-Osgood exponent: how sharply the curve bends | finite, above 1 |
| `slenderness` | `double` or `float` | none | effective length over radius of gyration | finite, above 0 |


**Result:** The buckling stress, in the unit of `e`. It is below the Euler stress.

### `ltbMomentMonosymmetric`

**In plain words:** Tells you the bending moment at which an I-beam with unequal flanges starts to buckle sideways. Set `beta_x` to 0 for a beam with equal flanges.

**Call:** `ltbMomentMonosymmetric(e, g, iy, j, cw, betaX, l)`.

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

### `plateKCompressionClamped`

**In plain words:** Tells you the buckling coefficient of a flat plate that is pushed along its length, when the two long edges are clamped. Use it before `plate_critical_stress`.

**Call:** `plateKCompressionClamped(alpha)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `alpha` | `double` or `float` | none | length over width of the plate | finite, above 0 |


**Result:** A `PlateResult` with two fields: `k` is the coefficient (no unit) and `m` is the number of half waves of the buckled shape (a float).

### `plateKCompressionFreeEdge`

**In plain words:** Tells you the buckling coefficient of a flat plate that is pushed along its length, when one long edge is free and the other is simply supported. Use it before `plate_critical_stress`.

**Call:** `plateKCompressionFreeEdge(alpha, nu)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `alpha` | `double` or `float` | none | length over width of the plate | finite, above 0 |
| `nu` | `double` or `float` | none | Poisson's ratio | finite, from 0 to 0.5 |


**Result:** The coefficient `k` (a float, no unit).

### `errorKind`

`errorKind(int code)` returns the `StabilityException.Kind` enum for a C status.
Zero maps to `OK`. This helper is for interoperability with C callers.

### `errorKindName`

`errorKindName(int code)` returns the C category name, such as `invalid_input`.
The result is a Java string copied from C.

### `version`

`version()` returns the version of the loaded C library as a Java string.

Not in this language: euler_load_batch, euler_stress_batch, euler_slenderness_batch, batch_kernel, batch_force_scalar

These Rust batch functions have no entry in the C header.

## Release notes

0.1.2: Java 22 Foreign Function and Memory bindings for every function in the C header.
Both precisions, paired records and detailed unchecked errors are supported.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-stability/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-stability/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
