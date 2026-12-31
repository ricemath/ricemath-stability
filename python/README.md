# pyrmathstability

**Languages:** [Rust](https://github.com/ricemath/ricemath-stability/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-stability/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-stability/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-stability/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-stability/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-stability/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-stability/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-stability/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-stability/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-stability/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-stability/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-stability/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-stability/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-stability/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-stability/blob/main/docs/excel-xll.md) | [PHP](https://github.com/ricemath/ricemath-stability/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-stability/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-stability/blob/main/vb/README.md)

ricemath-stability is a library of small calculations for slim parts that can bend, twist or buckle. Buckling means that a part under push suddenly bends away, even when the material is still strong. A thin ruler that you push on its ends does this. Engineers who design columns, beams, steel frames and thin plates need these numbers. So do students and people who write tools for them. You give the library sizes, material values and loads, and it gives back a force, a stress or a length. For example, you give the stiffness of a steel column and its length, and `euler_load` tells you the force at which the column starts to bend sideways. The library has no design rules and no safety factors: it gives the pure physical values.

## Install

```sh
pip install pyrmathstability
```

Then import the package in your program:

```python
import pyrmathstability as rm
```

The package supports Python 3.11 or later.
Each wheel uses the stable ABI (`abi3`), so one wheel serves all these Python versions.
Wheels are built for these platforms:

- Linux x86_64 and Linux aarch64 (manylinux 2.28)
- macOS x86_64 and macOS arm64 (macOS 11.0 or later)
- Windows amd64

A wheel has no runtime dependency.
It contains everything that the package needs.
You do not need to know Rust or to install a compiler.

| Platform | Package | State |
| --- | --- | --- |
| Linux, macOS and Windows (see the list above) | Wheel `abi3`, Python 3.11 or later | on PyPI |
| Any other system that has Rust (for example FreeBSD, riscv64 or ppc64le) | Source package | not on PyPI yet |
| Free-threaded Python 3.14t | Wheel built with the feature `free-threaded` | built by the workflow, not on PyPI yet |

Read the [install guide](https://github.com/ricemath/ricemath-stability/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-stability/blob/main/docs/python-wheels.md) and the [notes for Python users](https://github.com/ricemath/ricemath-stability/blob/main/docs/python-notes.md).

## Quick start

This program calculates the critical load of a pinned column.
Then it uses a braced alignment-chart factor to calculate the load for an effective length.
The units are N and mm: modulus in N/mm², second moment in mm⁴, length in mm.
Use one consistent unit system. Angles are in radians.
Section properties and effective lengths are inputs that you supply.

```python
import pyrmathstability as rm

e = 200_000.0
i = 1.0e6
length = 3000.0
pinned = rm.euler_load(e, i, length)
k = rm.k_braced(1.0, 1.0)
braced = rm.euler_load(e, i, k * length)
print(f"pinned load: {pinned:.6g} N")
print(f"braced K: {k:.6g}")
print(f"braced load: {braced:.6g} N")
```

Output:

```text
pinned load: 219325 N
braced K: 0.774265
braced load: 365854 N
```

This program gives an error, because a column of length 0 is not possible:

```python
import pyrmathstability as rm

try:
    rm.euler_load(200_000.0, 1.0e6, 0.0)
except rm.InvalidInputError as error:
    print("input error:", error.name)
    print("reason:", error.reason)
    print("is a ValueError:", isinstance(error, ValueError))
```

Output:

```text
input error: l_eff
reason: must be finite and greater than 0
is a ValueError: True
```

## Functions

Each function also has an `_f32` form, for example `euler_load_f32`.
The `_f32` form calculates in 32-bit floats.
This index links each name to its section.

- Euler column: [`euler_load`](#euler_load), [`euler_stress`](#euler_stress), [`euler_slenderness`](#euler_slenderness), [`euler_load_foundation`](#euler_load_foundation)
- Eccentric column (secant formula): [`secant_max_stress`](#secant_max_stress), [`secant_yield_stress`](#secant_yield_stress), [`secant_max_stress_unequal`](#secant_max_stress_unequal), [`secant_yield_stress_unequal`](#secant_yield_stress_unequal)
- Inelastic column: [`johnson_transition`](#johnson_transition), [`johnson_stress`](#johnson_stress), [`rankine_stress`](#rankine_stress), [`tangent_modulus`](#tangent_modulus), [`tangent_modulus_stress`](#tangent_modulus_stress)
- Effective length factor: [`k_braced`](#k_braced), [`k_sway`](#k_sway), [`g_for_k_braced`](#g_for_k_braced), [`g_for_k_sway`](#g_for_k_sway), [`stepped_column_factor`](#stepped_column_factor)
- Torsional buckling: [`torsional_load`](#torsional_load), [`flexural_torsional_symmetric`](#flexural_torsional_symmetric), [`flexural_torsional_load`](#flexural_torsional_load)
- Lateral-torsional beam buckling: [`ltb_moment`](#ltb_moment), [`ltb_length`](#ltb_length), [`ltb_moment_monosymmetric`](#ltb_moment_monosymmetric)
- Plate buckling: [`plate_k_compression`](#plate_k_compression), [`plate_k_biaxial`](#plate_k_biaxial), [`plate_k_compression_clamped`](#plate_k_compression_clamped), [`plate_k_compression_free_edge`](#plate_k_compression_free_edge), [`plate_critical_stress`](#plate_critical_stress)
- Beam-column moment amplification: [`amplification_uniform_load`](#amplification_uniform_load), [`amplification_point_load`](#amplification_point_load), [`amplification_end_moments`](#amplification_end_moments), [`amplification_fixed_uniform_end`](#amplification_fixed_uniform_end), [`amplification_fixed_uniform_mid`](#amplification_fixed_uniform_mid), [`amplification_fixed_point_load`](#amplification_fixed_point_load)
- Beam-column deflection amplification: [`deflection_amplification_uniform_load`](#deflection_amplification_uniform_load), [`deflection_amplification_point_load`](#deflection_amplification_point_load), [`deflection_amplification_fixed_uniform_load`](#deflection_amplification_fixed_uniform_load), [`deflection_amplification_fixed_point_load`](#deflection_amplification_fixed_point_load)
- Frame members: [`stability_functions`](#stability_functions)

Most functions return a `float`.
Three functions return a result class:
`PlateResult` (`k`, `m`), `FoundationResult` (`load`, `mode`) and `StabilityFunctions` (`s`, `c`).
Each class is a frozen dataclass. Its fields are described where the class is first used.
All inputs are numbers (`float` or `int`). Each input in the tables has the Python type `float`.
A unit of `none` means that the number has no unit.

### `euler_load`

- **In plain words:** Tells you the force at which a long, thin, straight column starts to bend sideways. You need it when you check that a column is not too slim for its load.
- **Call:** `euler_load(e: float, i: float, l_eff: float) -> float`. The `_f32` form `euler_load_f32` has the same arguments and calculates in 32-bit floats.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | `float` | for example Pa | elastic modulus of the material, a stress | Finite, above 0 |
| `i` | `float` | length to the power 4 | second moment of area of the cross-section | Finite, above 0 |
| `l_eff` | `float` | length | effective length of the column | Finite, above 0 |

- **Result:** The critical force, in the force unit that fits `e` and the lengths.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `e`, `i` or `l_eff` is not finite or is 0 or less. Correct the input that `error.name` gives.
  - `NotFiniteError` (also an `ArithmeticError`): the result is too large for the number type. Use inputs that are smaller or less extreme.
- **Example:**

```python
import pyrmathstability as rm

result = rm.euler_load(200000.0, 1000000.0, 3000.0)
print(result)
```

Output:

```text
219324.54224643015
```

- **Method:** Euler's elastic buckling formula: pi squared times stiffness over effective length squared.

### `euler_stress`

- **In plain words:** Tells you the stress at which a column of a given slenderness starts to bend sideways. Use it when you know the slenderness and not the section.
- **Call:** `euler_stress(e: float, slenderness: float) -> float`. The `_f32` form `euler_stress_f32` has the same arguments and calculates in 32-bit floats.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | `float` | stress | elastic modulus | Finite, above 0 |
| `slenderness` | `float` | no unit | effective length divided by radius of gyration | Finite, above 0 |

- **Result:** The critical stress, in the unit of `e`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `e` or `slenderness` is not finite or is 0 or less. Correct the input that `error.name` gives.
  - `NotFiniteError` (also an `ArithmeticError`): the result is too large. Use inputs that are smaller or less extreme.
- **Example:**

```python
import pyrmathstability as rm

result = rm.euler_stress(200000.0, 100.0)
print(result)
```

Output:

```text
197.39208802178717
```

- **Method:** Euler stress: pi squared times `e` over slenderness squared.

### `euler_slenderness`

- **In plain words:** Tells you how slim a column may be before a given stress makes it bend sideways. It is the reverse of `euler_stress`.
- **Call:** `euler_slenderness(e: float, stress: float) -> float`. The `_f32` form `euler_slenderness_f32` has the same arguments and calculates in 32-bit floats.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | `float` | stress | elastic modulus | Finite, above 0 |
| `stress` | `float` | none | target stress, same unit as `e` | Finite, above 0 |

- **Result:** The slenderness (no unit).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `e` or `stress` is not finite or is 0 or less. Correct the input that `error.name` gives.
  - `NotFiniteError` (also an `ArithmeticError`): the result is too large. Use inputs that are smaller or less extreme.
- **Example:**

```python
import pyrmathstability as rm

result = rm.euler_slenderness(200000.0, 150.0)
print(result)
```

Output:

```text
114.71474419090953
```

- **Method:** Solves the Euler stress formula for the slenderness.

### `euler_load_foundation`

- **In plain words:** Tells you the buckling load of a pinned column that rests on a continuous elastic support, such as soil. It also tells you how many half waves the buckled shape has.
- **Call:** `euler_load_foundation(e: float, i: float, l: float, k_f: float) -> FoundationResult`. The `_f32` form `euler_load_foundation_f32` has the same arguments and calculates in 32-bit floats.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | `float` | stress, for example N/mm² | elastic modulus | finite, above 0 |
| `i` | `float` | length⁴ | second moment of area | finite, above 0 |
| `l` | `float` | length | column length | finite, above 0 |
| `k_f` | `float` | force/length² | foundation stiffness: force per length per deflection | finite, 0 or more |

- **Result:** A `FoundationResult` with two fields: `load` is the critical force (in the force unit of the inputs), and `mode` is the number of half waves of the buckled shape (a float). With `k_f = 0` the load is the Euler load and `mode` is 1.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `e`, `i` or `l` is not finite or is 0 or less; `k_f` is below 0 or not finite. Correct the input that `error.name` gives.
  - `NotFiniteError` (also an `ArithmeticError`): the load is too large. Use inputs that are smaller or less extreme.
- **Example:**

```python
import pyrmathstability as rm

result = rm.euler_load_foundation(200000.0, 1000000.0, 3000.0, 0.5)
print(result)
```

Output:

```text
FoundationResult(load=675269.8686369502, mode=1.0)
```

- **Method:** Takes the lowest load over the whole numbers of half waves for a column on a Winkler foundation.

### `secant_max_stress`

- **In plain words:** Tells you the largest stress in a column when the load does not push exactly on the centre line. Use it to see how much a small offset adds to the stress.
- **Call:** `secant_max_stress(sigma: float, e: float, slenderness: float, ecc: float) -> float`. The `_f32` form `secant_max_stress_f32` has the same arguments and calculates in 32-bit floats.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sigma` | `float` | stress | average stress, force over area | Finite, 0 or more, and below the Euler stress of the column |
| `e` | `float` | none | elastic modulus, same unit | Finite, above 0 |
| `slenderness` | `float` | no unit | effective length over radius of gyration | Finite, above 0 |
| `ecc` | `float` | no unit | offset ratio, offset times distance to the edge over radius of gyration squared | Finite, 0 or more |

- **Result:** The largest stress, in the unit of `sigma`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `sigma` is below 0, or is at or above the Euler stress; `e` or `slenderness` is 0 or less; `ecc` is below 0; an input is not finite. Correct the input that `error.name` gives.
  - `NotFiniteError` (also an `ArithmeticError`): the result is too large. Use inputs that are smaller or less extreme.
- **Example:**

```python
import pyrmathstability as rm

result = rm.secant_max_stress(100.0, 200000.0, 80.0, 0.3)
print(result)
```

Output:

```text
147.92595443637748
```

- **Method:** The secant formula of a column with pinned ends and an offset load.

### `secant_yield_stress`

- **In plain words:** Tells you the average stress at which an offset column first starts to yield (the material starts to deform for good). It is the reverse of `secant_max_stress`.
- **Call:** `secant_yield_stress(yield_stress: float, e: float, slenderness: float, ecc: float) -> float`. The `_f32` form `secant_yield_stress_f32` has the same arguments and calculates in 32-bit floats.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `yield_stress` | `float` | stress | yield stress of the material | Finite, above 0 |
| `e` | `float` | none | elastic modulus, same unit | Finite, above 0 |
| `slenderness` | `float` | none | no unit | Finite, above 0 |
| `ecc` | `float` | no unit | offset ratio, as for `secant_max_stress` | Finite, above 0 |

- **Result:** The average stress at first yield, in the unit of `yield_stress`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): An input is not finite or is 0 or less; the search finds no answer. Correct the input that `error.name` gives.
  - `NotFiniteError` (also an `ArithmeticError`): the result is too large. Use inputs that are smaller or less extreme.
- **Example:**

```python
import pyrmathstability as rm

result = rm.secant_yield_stress(250.0, 200000.0, 80.0, 0.3)
print(result)
```

Output:

```text
150.70850134493637
```

- **Method:** Searches by bisection for the stress at which the largest stress equals the yield stress.

### `secant_max_stress_unequal`

- **In plain words:** Tells you the largest stress in a column when the load is off the centre line by different amounts at the two ends. A negative `ecc_a` means that the column bends in a double curve.
- **Call:** `secant_max_stress_unequal(sigma: float, e: float, slenderness: float, ecc_a: float, ecc_b: float) -> float`. The `_f32` form `secant_max_stress_unequal_f32` has the same arguments and calculates in 32-bit floats.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sigma` | `float` | stress | average stress from the load | finite, 0 or more, below the Euler stress |
| `e` | `float` | stress | elastic modulus | finite, above 0 |
| `slenderness` | `float` | none | effective length over radius of gyration | finite, above 0 |
| `ecc_a` | `float` | none | end ratio at end a: offset times distance to the outer fibre over radius of gyration squared | finite, absolute value at most `ecc_b` |
| `ecc_b` | `float` | none | same ratio at end b | finite, at least the absolute value of `ecc_a` |

- **Result:** The largest compressive stress, in the unit of `sigma`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or outside its limits (also `sigma` at the Euler stress). Correct the input that `error.name` gives.
  - `NotFiniteError` (also an `ArithmeticError`): the result is too large. Use inputs that are smaller or less extreme.
- **Example:**

```python
import pyrmathstability as rm

result = rm.secant_max_stress_unequal(100.0, 200000.0, 80.0, -0.3, 0.3)
print(result)
```

Output:

```text
130.0
```

- **Method:** The secant formula with two unequal end offsets.

### `secant_yield_stress_unequal`

- **In plain words:** Tells you the average stress at which a column first yields when the load is off the centre line by different amounts at the two ends. It never gives more than the Euler stress.
- **Call:** `secant_yield_stress_unequal(yield_stress: float, e: float, slenderness: float, ecc_a: float, ecc_b: float) -> float`. The `_f32` form `secant_yield_stress_unequal_f32` has the same arguments and calculates in 32-bit floats.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `yield_stress` | `float` | stress | yield stress of the material | finite, above 0 |
| `e` | `float` | stress | elastic modulus | finite, above 0 |
| `slenderness` | `float` | none | effective length over radius of gyration | finite, above 0 |
| `ecc_a` | `float` | none | end ratio at end a (see `secant_max_stress_unequal`) | finite, absolute value at most `ecc_b` |
| `ecc_b` | `float` | none | end ratio at end b | finite, 0 or more |

- **Result:** The average stress at first yield, in the unit of `yield_stress`. It is between 0 and the smaller of the yield stress and the Euler stress.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or outside its limits. Correct the input that `error.name` gives.
  - `NotFiniteError` (also an `ArithmeticError`): the result is not finite. Use inputs that are smaller or less extreme.
  - `NotConvergedError` (also an `ArithmeticError`): the root search fails. Check that the inputs are realistic.
- **Example:**

```python
import pyrmathstability as rm

result = rm.secant_yield_stress_unequal(250.0, 200000.0, 80.0, 0.2, 0.4)
print(result)
```

Output:

```text
150.1000771637055
```

- **Method:** Searches by bisection for the average stress at which the largest stress equals the yield stress.

### `johnson_transition`

- **In plain words:** Tells you the slenderness where two column rules meet. Below it the column fails by yielding. Above it the column bends sideways.
- **Call:** `johnson_transition(yield_stress: float, e: float) -> float`. The `_f32` form `johnson_transition_f32` has the same arguments and calculates in 32-bit floats.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `yield_stress` | `float` | stress | yield stress | Finite, above 0 |
| `e` | `float` | none | elastic modulus, same unit | Finite, above 0 |

- **Result:** The transition slenderness (no unit).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `yield_stress` or `e` is not finite or is 0 or less. Correct the input that `error.name` gives.
  - `NotFiniteError` (also an `ArithmeticError`): the result is too large. Use inputs that are smaller or less extreme.
- **Example:**

```python
import pyrmathstability as rm

result = rm.johnson_transition(250.0, 200000.0)
print(result)
```

Output:

```text
125.66370614359174
```

- **Method:** Makes the parabola and the Euler curve meet with the same slope, and gives the slenderness at that point.

### `johnson_stress`

- **In plain words:** Tells you the failure stress of a column of a given slenderness, for short and long columns with one rule. Use it when a column may yield before it bends.
- **Call:** `johnson_stress(yield_stress: float, e: float, slenderness: float) -> float`. The `_f32` form `johnson_stress_f32` has the same arguments and calculates in 32-bit floats.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `yield_stress` | `float` | stress | yield stress | Finite, above 0 |
| `e` | `float` | none | elastic modulus, same unit | Finite, above 0 |
| `slenderness` | `float` | none | no unit | Finite, 0 or more |

- **Result:** The stress, in the unit of `yield_stress`. A slenderness of 0 gives the yield stress.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `yield_stress` or `e` is 0 or less; `slenderness` is below 0; an input is not finite. Correct the input that `error.name` gives.
  - `NotFiniteError` (also an `ArithmeticError`): the result is too large. Use inputs that are smaller or less extreme.
- **Example:**

```python
import pyrmathstability as rm

result = rm.johnson_stress(250.0, 200000.0, 60.0)
print(result)
```

Output:

```text
221.50341710059251
```

- **Method:** A parabola below the transition slenderness, and the Euler stress above it.

### `rankine_stress`

- **In plain words:** Tells you the failure stress of a column by a second rule. This rule blends yielding and sideways bending in one smooth curve.
- **Call:** `rankine_stress(yield_stress: float, e: float, slenderness: float) -> float`. The `_f32` form `rankine_stress_f32` has the same arguments and calculates in 32-bit floats.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `yield_stress` | `float` | stress | yield stress | Finite, above 0 |
| `e` | `float` | none | elastic modulus, same unit | Finite, above 0 |
| `slenderness` | `float` | none | no unit | Finite, 0 or more |

- **Result:** The stress, in the unit of `yield_stress`. A slenderness of 0 gives the yield stress.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `yield_stress` or `e` is 0 or less; `slenderness` is below 0; an input is not finite. Correct the input that `error.name` gives.
  - `NotFiniteError` (also an `ArithmeticError`): the result is too large. Use inputs that are smaller or less extreme.
- **Example:**

```python
import pyrmathstability as rm

result = rm.rankine_stress(250.0, 200000.0, 80.0)
print(result)
```

Output:

```text
138.07810429882394
```

- **Method:** Combines the yield stress and the Euler stress as the reverse of the sum of their reverses.

### `tangent_modulus`

- **In plain words:** Tells you the tangent modulus of a material at a given stress. This is the slope of its stress-strain curve, which gets smaller as the stress rises.
- **Call:** `tangent_modulus(e: float, sigma_02: float, n: float, sigma: float) -> float`. The `_f32` form `tangent_modulus_f32` has the same arguments and calculates in 32-bit floats.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | `float` | stress | elastic modulus | finite, above 0 |
| `sigma_02` | `float` | stress | stress at 0.2 % permanent strain | finite, above 0 |
| `n` | `float` | none | Ramberg-Osgood exponent: how sharply the curve bends | finite, above 1 |
| `sigma` | `float` | stress | stress at which you want the modulus | finite, 0 or more |

- **Result:** The tangent modulus, in the unit of `e`. It equals `e` at zero stress.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or outside its limits. Correct the input that `error.name` gives.
  - `NotFiniteError` (also an `ArithmeticError`): the result is not finite. Use inputs that are smaller or less extreme.
- **Example:**

```python
import pyrmathstability as rm

result = rm.tangent_modulus(200000.0, 250.0, 5.0, 100.0)
print(result)
```

Output:

```text
166002.65604249667
```

- **Method:** The slope of a Ramberg-Osgood stress-strain curve.

### `tangent_modulus_stress`

- **In plain words:** Tells you the buckling stress of a column in the plastic range, when you know the material curve. It uses the tangent modulus in place of the elastic modulus.
- **Call:** `tangent_modulus_stress(e: float, sigma_02: float, n: float, slenderness: float) -> float`. The `_f32` form `tangent_modulus_stress_f32` has the same arguments and calculates in 32-bit floats.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | `float` | stress | elastic modulus | finite, above 0 |
| `sigma_02` | `float` | stress | stress at 0.2 % permanent strain | finite, above 0 |
| `n` | `float` | none | Ramberg-Osgood exponent: how sharply the curve bends | finite, above 1 |
| `slenderness` | `float` | none | effective length over radius of gyration | finite, above 0 |

- **Result:** The buckling stress, in the unit of `e`. It is below the Euler stress.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or outside its limits; a bound is not finite. Correct the input that `error.name` gives.
  - `NotConvergedError` (also an `ArithmeticError`): the root search fails. Check that the inputs are realistic.
- **Example:**

```python
import pyrmathstability as rm

result = rm.tangent_modulus_stress(200000.0, 250.0, 5.0, 100.0)
print(result)
```

Output:

```text
127.73869283245237
```

- **Method:** Solves the tangent modulus buckling equation for the stress by bisection.

### `k_braced`

- **In plain words:** Tells you how long a column behaves, as a share of its real length, when the frame cannot sway. Use the answer with `euler_load`.
- **Call:** `k_braced(ga: float, gb: float) -> float`. The `_f32` form `k_braced_f32` has the same arguments and calculates in 32-bit floats.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ga` | `float` | no unit | stiffness ratio at one end, the sum of column stiffness over the sum of beam stiffness | Finite, above 0. Tested from 0.000001 to 1000000 |
| `gb` | `float` | none | same ratio at the other end | Finite, above 0 |

- **Result:** The effective length factor K (no unit).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `ga` or `gb` is not finite or is 0 or less; the search finds no answer. Correct the input that `error.name` gives.
  - `NotFiniteError` (also an `ArithmeticError`): the result is not finite. Use inputs that are smaller or less extreme.
- **Example:**

```python
import pyrmathstability as rm

result = rm.k_braced(1.0, 1.0)
print(result)
```

Output:

```text
0.7742650686480755
```

- **Method:** Solves the alignment chart equation for a frame that cannot sway, by a root search.

### `k_sway`

- **In plain words:** Tells you how long a column behaves, as a share of its real length, when the frame can sway. The answer is more than 1.
- **Call:** `k_sway(ga: float, gb: float) -> float`. The `_f32` form `k_sway_f32` has the same arguments and calculates in 32-bit floats.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ga` | `float` | no unit | stiffness ratio at one end | Finite, above 0. Tested from 0.000001 to 1000000 |
| `gb` | `float` | none | same ratio at the other end | Finite, above 0 |

- **Result:** The effective length factor K (no unit), above 1.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `ga` or `gb` is not finite or is 0 or less; the search finds no answer. Correct the input that `error.name` gives.
  - `NotFiniteError` (also an `ArithmeticError`): the result is not finite. Use inputs that are smaller or less extreme.
- **Example:**

```python
import pyrmathstability as rm

result = rm.k_sway(1.0, 1.0)
print(result)
```

Output:

```text
1.3172751026289122
```

- **Method:** Solves the alignment chart equation for a frame that can sway, by a root search.

### `g_for_k_braced`

- **In plain words:** Tells you the end restraint factor `G` of one end of a braced column when you know the effective length factor `K` that you want and the factor of the other end.
- **Call:** `g_for_k_braced(k: float, gb: float) -> float`. The `_f32` form `g_for_k_braced_f32` has the same arguments and calculates in 32-bit floats.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | `float` | none | target effective length factor | finite, above 0.5 and below 1 |
| `gb` | `float` | none | end restraint factor of the other end | finite, above 0 |

- **Result:** The end restraint factor of the first end (no unit).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `k` or `gb` is not finite or outside its limits. Correct the input that `error.name` gives.
  - `NotFiniteError` (also an `ArithmeticError`): the result is not finite and above 0. Use inputs that are smaller or less extreme.
- **Example:**

```python
import pyrmathstability as rm

result = rm.g_for_k_braced(0.8, 5.0)
print(result)
```

Output:

```text
0.5359560628852804
```

- **Method:** The inverse of the braced alignment chart, solved in closed form.

### `g_for_k_sway`

- **In plain words:** Tells you the end restraint factor `G` of one end of a sway column when you know the effective length factor `K` that you want and the factor of the other end.
- **Call:** `g_for_k_sway(k: float, gb: float) -> float`. The `_f32` form `g_for_k_sway_f32` has the same arguments and calculates in 32-bit floats.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | `float` | none | target effective length factor | finite, above 1 |
| `gb` | `float` | none | end restraint factor of the other end | finite, above 0 |

- **Result:** The end restraint factor of the first end (no unit).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `k` or `gb` is not finite or outside its limits. Correct the input that `error.name` gives.
  - `NotFiniteError` (also an `ArithmeticError`): the result is not finite and above 0. Use inputs that are smaller or less extreme.
- **Example:**

```python
import pyrmathstability as rm

result = rm.g_for_k_sway(2.0, 5.0)
print(result)
```

Output:

```text
2.9180500888993284
```

- **Method:** The inverse of the sway alignment chart, solved in closed form.

### `stepped_column_factor`

- **In plain words:** Tells you the buckling load of a column that has two parts with different sections. The base is fixed and the top is free. Use it for a stepped column.
- **Call:** `stepped_column_factor(e: float, i1: float, l1: float, n1: float, i2: float, l2: float, n2: float) -> float`. The `_f32` form `stepped_column_factor_f32` has the same arguments and calculates in 32-bit floats.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | `float` | stress, for example N/mm² | elastic modulus | finite, above 0 |
| `i1` | `float` | length⁴ | second moment of area of the base part | finite, above 0 |
| `l1` | `float` | length | length of the base part | finite, above 0 |
| `n1` | `float` | force | reference force on the base part: the top load plus the step load | finite, above 0 |
| `i2` | `float` | length⁴ | second moment of area of the top part | finite, above 0 |
| `l2` | `float` | length | length of the top part | finite, above 0 |
| `n2` | `float` | force | reference force on the top part: the top load | finite, above 0 |

- **Result:** The smallest positive buckling load factor. Multiply it with the two reference forces to get the buckling forces. With reference forces of 1 it is the buckling load itself.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or is 0 or less. Correct the input that `error.name` gives.
  - `NotFiniteError` (also an `ArithmeticError`): the result is too large. Use inputs that are smaller or less extreme.
  - `NotConvergedError` (also an `ArithmeticError`): the root search fails. Check that the inputs are realistic.
- **Example:**

```python
import pyrmathstability as rm

result = rm.stepped_column_factor(200000.0, 2000000.0, 1000.0, 2.0, 1000000.0, 2000.0, 1.0)
print(result)
```

Output:

```text
75763.05435699699
```

- **Method:** Finds the first root of the buckling equation of two linked parts by bisection.

### `torsional_load`

- **In plain words:** Tells you the force at which a thin open section, such as an angle or a channel, starts to twist along its length.
- **Call:** `torsional_load(e: float, g: float, j: float, cw: float, l_z: float, r0: float) -> float`. The `_f32` form `torsional_load_f32` has the same arguments and calculates in 32-bit floats.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | `float` | stress | elastic modulus | Finite, above 0 |
| `g` | `float` | stress | shear modulus | Finite, above 0 |
| `j` | `float` | length to the power 4 | torsion constant | Finite, above 0 |
| `cw` | `float` | length to the power 6 | warping constant | Finite, 0 or more |
| `l_z` | `float` | length | effective length for twisting | Finite, above 0 |
| `r0` | `float` | length | polar radius of gyration about the shear centre | Finite, above 0 |

- **Result:** The force at which twisting starts.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `cw` is below 0; any other input is 0 or less; an input is not finite. Correct the input that `error.name` gives.
  - `NotFiniteError` (also an `ArithmeticError`): the result is too large. Use inputs that are smaller or less extreme.
- **Example:**

```python
import pyrmathstability as rm

result = rm.torsional_load(200000.0, 80000.0, 10000.0, 10000000000.0, 3000.0, 100.0)
print(result)
```

Output:

```text
299324.5422464301
```

- **Method:** Adds the twist stiffness of the section and its warping stiffness, then divides by the polar radius squared.

### `flexural_torsional_symmetric`

- **In plain words:** Tells you the buckling force of a column that bends and twists together, when the section has one line of symmetry.
- **Call:** `flexural_torsional_symmetric(py: float, pz: float, h: float) -> float`. The `_f32` form `flexural_torsional_symmetric_f32` has the same arguments and calculates in 32-bit floats.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `py` | `float` | force | Euler force for bending | Finite, above 0 |
| `pz` | `float` | force | force for pure twisting | Finite, above 0 |
| `h` | `float` | no unit | shape factor | Above 0 and at most 1 |

- **Result:** The smaller force at which bending and twisting buckle together.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `py`, `pz` or `h` is 0 or less; `h` is above 1; an input is not finite. Correct the input that `error.name` gives.
  - `NotFiniteError` (also an `ArithmeticError`): the result is too large. Use inputs that are smaller or less extreme.
- **Example:**

```python
import pyrmathstability as rm

result = rm.flexural_torsional_symmetric(500000.0, 800000.0, 0.8)
print(result)
```

Output:

```text
412304.73516044696
```

- **Method:** Solves a quadratic equation and takes the smaller root.

### `flexural_torsional_load`

- **In plain words:** Tells you the buckling force of a column that bends and twists together, when the section has no line of symmetry.
- **Call:** `flexural_torsional_load(px: float, py: float, pz: float, x0: float, y0: float, r0: float) -> float`. The `_f32` form `flexural_torsional_load_f32` has the same arguments and calculates in 32-bit floats.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `px` | `float` | force | Euler force about the first axis | Finite, above 0 |
| `py` | `float` | force | Euler force about the second axis | Finite, above 0 |
| `pz` | `float` | force | force for pure twisting | Finite, above 0 |
| `x0` | `float` | length | shear centre offset in the first direction | Finite; it may be negative |
| `y0` | `float` | length | shear centre offset in the second direction | Finite; it may be negative |
| `r0` | `float` | length | polar radius about the shear centre | Finite, above 0. Its square must be above `x0` squared plus `y0` squared |

- **Result:** The smallest force at which bending and twisting buckle together.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): A force or `r0` is 0 or less; an offset is not finite. Correct the input that `error.name` gives.
  - `NotFiniteError` (also an `ArithmeticError`): the offsets are too large for `r0`; the result is too large. Use inputs that are smaller or less extreme.
  - `NotConvergedError` (also an `ArithmeticError`): the root search fails. Check that the inputs are realistic.
- **Example:**

```python
import pyrmathstability as rm

result = rm.flexural_torsional_load(900000.0, 500000.0, 800000.0, 0.0, 30.0, 100.0)
print(result)
```

Output:

```text
448496.997308839
```

- **Method:** Finds the lowest root of the coupled cubic equation by a root search.

### `ltb_moment`

- **In plain words:** Tells you the bending moment at which a deep, narrow beam twists and falls sideways. You need it when a beam has no side support along its span.
- **Call:** `ltb_moment(e: float, g: float, iy: float, j: float, cw: float, l: float, k: float, kw: float) -> float`. The `_f32` form `ltb_moment_f32` has the same arguments and calculates in 32-bit floats.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | `float` | stress | elastic modulus | Finite, above 0 |
| `g` | `float` | stress | shear modulus | Finite, above 0 |
| `iy` | `float` | length to the power 4 | second moment of area about the weak axis | Finite, above 0 |
| `j` | `float` | length to the power 4 | torsion constant | Finite, above 0 |
| `cw` | `float` | length to the power 6 | warping constant | Finite, 0 or more |
| `l` | `float` | length | span between side supports | Finite, above 0 |
| `k` | `float` | no unit | effective length factor for sideways bending | Finite, above 0 |
| `kw` | `float` | no unit | effective length factor for warping | Finite, above 0 |

- **Result:** The critical moment (force times length).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `cw` is below 0; any other input is 0 or less; an input is not finite. Correct the input that `error.name` gives.
  - `NotFiniteError` (also an `ArithmeticError`): the result is too large. Use inputs that are smaller or less extreme.
- **Example:**

```python
import pyrmathstability as rm

result = rm.ltb_moment(200000.0, 80000.0, 10000000.0, 100000.0, 100000000000.0, 4000.0, 1.0, 1.0)
print(result)
```

Output:

```text
158397521.68248165
```

- **Method:** The elastic formula for a beam with equal end moments, with one term for twisting and one for warping.

### `ltb_length`

- **In plain words:** Tells you how long a beam may span between side supports before a given moment makes it fall sideways. It is the reverse of `ltb_moment` with both factors at 1.
- **Call:** `ltb_length(e: float, g: float, iy: float, j: float, cw: float, m: float) -> float`. The `_f32` form `ltb_length_f32` has the same arguments and calculates in 32-bit floats.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | `float` | stress | elastic modulus | Finite, above 0 |
| `g` | `float` | stress | shear modulus | Finite, above 0 |
| `iy` | `float` | length to the power 4 | weak axis second moment of area | Finite, above 0 |
| `j` | `float` | length to the power 4 | torsion constant | Finite, above 0 |
| `cw` | `float` | length to the power 6 | warping constant | Finite, 0 or more |
| `m` | `float` | force times length | target moment | Finite, above 0 |

- **Result:** The span (length).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `cw` is below 0; any other input is 0 or less; an input is not finite. Correct the input that `error.name` gives.
  - `NotFiniteError` (also an `ArithmeticError`): the result is too large. Use inputs that are smaller or less extreme.
- **Example:**

```python
import pyrmathstability as rm

result = rm.ltb_length(200000.0, 80000.0, 10000000.0, 100000.0, 100000000000.0, 100000000.0)
print(result)
```

Output:

```text
5399.5798015499295
```

- **Method:** Solves the critical moment formula for the span.

### `ltb_moment_monosymmetric`

- **In plain words:** Tells you the bending moment at which an I-beam with unequal flanges starts to buckle sideways. Set `beta_x` to 0 for a beam with equal flanges.
- **Call:** `ltb_moment_monosymmetric(e: float, g: float, iy: float, j: float, cw: float, beta_x: float, l: float) -> float`. The `_f32` form `ltb_moment_monosymmetric_f32` has the same arguments and calculates in 32-bit floats.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | `float` | stress | elastic modulus | finite, above 0 |
| `g` | `float` | stress | shear modulus | finite, above 0 |
| `iy` | `float` | length⁴ | second moment of area about the weak axis | finite, above 0 |
| `j` | `float` | length⁴ | torsion constant | finite, above 0 |
| `cw` | `float` | length⁶ | warping constant | finite, 0 or more |
| `beta_x` | `float` | length | asymmetry of the section; positive when the larger flange is in compression | finite |
| `l` | `float` | length | unbraced length | finite, above 0 |

- **Result:** The critical moment, in the force unit of `e` times the length unit.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite or outside its limits. Correct the input that `error.name` gives.
  - `NotFiniteError` (also an `ArithmeticError`): the result is too large. Use inputs that are smaller or less extreme.
- **Example:**

```python
import pyrmathstability as rm

result = rm.ltb_moment_monosymmetric(
    200000.0, 80000.0, 1000000.0, 10000.0, 10000000000.0, 50.0, 3000.0
)
print(result)
```

Output:

```text
31685340.87337482
```

- **Method:** The elastic buckling formula for a beam with a uniform moment and a section that has one axis of symmetry.

### `plate_k_compression`

- **In plain words:** Tells you the buckling coefficient of a flat rectangular plate that is pushed along its length. Use it before `plate_critical_stress`.
- **Call:** `plate_k_compression(alpha: float) -> PlateResult`. The `_f32` form `plate_k_compression_f32` has the same arguments and calculates in 32-bit floats.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `alpha` | `float` | no unit | length over width of the plate | Finite, above 0. Tested from 0.1 to 1000000 |

- **Result:** A `PlateResult` with two fields: `k`, the coefficient (no unit), and `m`, the number of half waves of the buckled shape (as a float).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `alpha` is not finite or is 0 or less. Correct the input that `error.name` gives.
  - `NotFiniteError` (also an `ArithmeticError`): `k` is too large. Use inputs that are smaller or less extreme.
- **Example:**

```python
import pyrmathstability as rm

result = rm.plate_k_compression(1.5)
print(result)
```

Output:

```text
PlateResult(k=4.340277777777777, m=2.0)
```

- **Method:** Takes the lowest coefficient over the whole numbers of half waves, for a plate with simply supported edges.

### `plate_k_biaxial`

- **In plain words:** Tells you the buckling coefficient of a flat plate that is pushed along its length and also pushed or pulled across its width.
- **Call:** `plate_k_biaxial(alpha: float, phi: float) -> PlateResult`. The `_f32` form `plate_k_biaxial_f32` has the same arguments and calculates in 32-bit floats.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `alpha` | `float` | no unit | length over width | Finite, above 0. Tested from 0.1 to 1000000 |
| `phi` | `float` | no unit | cross stress over length stress | Finite, at most 2. A negative value means a pull |

- **Result:** A `PlateResult` with two fields: `k`, the coefficient (no unit), and `m`, the number of half waves (as a float).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `alpha` is 0 or less; `phi` is above 2; an input is not finite. Correct the input that `error.name` gives.
  - `NotFiniteError` (also an `ArithmeticError`): `k` is too large. Use inputs that are smaller or less extreme.
- **Example:**

```python
import pyrmathstability as rm

result = rm.plate_k_biaxial(1.5, 0.5)
print(result)
```

Output:

```text
PlateResult(k=2.2091503267973858, m=1.0)
```

- **Method:** Takes the lowest coefficient over the whole numbers of half waves, with the cross stress added.

### `plate_k_compression_clamped`

- **In plain words:** Tells you the buckling coefficient of a flat plate that is pushed along its length, when the two long edges are clamped. Use it before `plate_critical_stress`.
- **Call:** `plate_k_compression_clamped(alpha: float) -> PlateResult`. The `_f32` form `plate_k_compression_clamped_f32` has the same arguments and calculates in 32-bit floats.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `alpha` | `float` | none | length over width of the plate | finite, above 0 |

- **Result:** A `PlateResult` with two fields: `k` is the coefficient (no unit) and `m` is the number of half waves of the buckled shape (a float).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `alpha` is not finite or is 0 or less. Correct the input that `error.name` gives.
  - `NotFiniteError` (also an `ArithmeticError`): the result is too large. Use inputs that are smaller or less extreme.
  - `NotConvergedError` (also an `ArithmeticError`): the root search fails. Check that the inputs are realistic.
- **Example:**

```python
import pyrmathstability as rm

result = rm.plate_k_compression_clamped(1.5)
print(result)
```

Output:

```text
PlateResult(k=7.115929849315325, m=2.0)
```

- **Method:** Solves the eigen equation of a plate with clamped long edges for each number of half waves and takes the lowest.

### `plate_k_compression_free_edge`

- **In plain words:** Tells you the buckling coefficient of a flat plate that is pushed along its length, when one long edge is free and the other is simply supported. Use it before `plate_critical_stress`.
- **Call:** `plate_k_compression_free_edge(alpha: float, nu: float) -> float`. The `_f32` form `plate_k_compression_free_edge_f32` has the same arguments and calculates in 32-bit floats.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `alpha` | `float` | none | length over width of the plate | finite, above 0 |
| `nu` | `float` | none | Poisson's ratio | finite, from 0 to 0.5 |

- **Result:** The coefficient `k` (a float, no unit).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `alpha` or `nu` is not finite or outside its limits; the lowest root is not in the search range. Correct the input that `error.name` gives.
  - `NotFiniteError` (also an `ArithmeticError`): the result is too large. Use inputs that are smaller or less extreme.
- **Example:**

```python
import pyrmathstability as rm

result = rm.plate_k_compression_free_edge(20.0, 0.3)
print(result)
```

Output:

```text
0.4279641201164576
```

- **Method:** Searches the eigen equation of an outstand plate for its lowest root, then refines it by bisection.

### `plate_critical_stress`

- **In plain words:** Tells you the stress at which a flat plate starts to buckle, when you know its coefficient, material, thickness and width.
- **Call:** `plate_critical_stress(k: float, e: float, nu: float, t: float, b: float) -> float`. The `_f32` form `plate_critical_stress_f32` has the same arguments and calculates in 32-bit floats.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | `float` | no unit | buckling coefficient | Finite, above 0 |
| `e` | `float` | stress | elastic modulus | Finite, above 0 |
| `nu` | `float` | no unit | Poisson's ratio of the material, how much it gets thinner when you stretch it | Finite, above -1 and at most 0.5 |
| `t` | `float` | length | plate thickness | Finite, above 0 |
| `b` | `float` | length, same unit as `t` | plate width | Finite, above 0 |

- **Result:** The critical stress, in the unit of `e`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `k`, `e`, `t` or `b` is 0 or less; `nu` is outside its range; an input is not finite. Correct the input that `error.name` gives.
  - `NotFiniteError` (also an `ArithmeticError`): the result is too large. Use inputs that are smaller or less extreme.
- **Example:**

```python
import pyrmathstability as rm

result = rm.plate_critical_stress(4.0, 200000.0, 0.3, 10.0, 500.0)
print(result)
```

Output:

```text
289.2191765886992
```

- **Method:** The classic plate buckling formula: `k` times a stiffness term times thickness over width, squared.

### `amplification_uniform_load`

- **In plain words:** Tells you by how much a compression force makes the bending of a column grow, when the sideways load is spread along the column.
- **Call:** `amplification_uniform_load(p: float) -> float`. The `_f32` form `amplification_uniform_load_f32` has the same arguments and calculates in 32-bit floats.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `float` | no unit | compression force over the Euler force of the column | Finite, 0 or more, and below 1 |

- **Result:** The factor by which the bending grows (no unit).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `p` is below 0, is 1 or more, or is not finite. Correct the input that `error.name` gives.
  - `NotFiniteError` (also an `ArithmeticError`): the result is too large. Use inputs that are smaller or less extreme.
- **Example:**

```python
import pyrmathstability as rm

result = rm.amplification_uniform_load(0.3)
print(result)
```

Output:

```text
1.4410743349258552
```

- **Method:** A closed formula from the beam-column equation for pinned ends.

### `amplification_point_load`

- **In plain words:** Tells you by how much a compression force makes the bending of a column grow, when one sideways load acts at mid-span.
- **Call:** `amplification_point_load(p: float) -> float`. The `_f32` form `amplification_point_load_f32` has the same arguments and calculates in 32-bit floats.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `float` | no unit | compression force over the Euler force | Finite, 0 or more, and below 1 |

- **Result:** The factor by which the bending grows (no unit).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `p` is below 0, is 1 or more, or is not finite. Correct the input that `error.name` gives.
  - `NotFiniteError` (also an `ArithmeticError`): the result is too large. Use inputs that are smaller or less extreme.
- **Example:**

```python
import pyrmathstability as rm

result = rm.amplification_point_load(0.3)
print(result)
```

Output:

```text
1.351065262564482
```

- **Method:** A closed formula from the beam-column equation for pinned ends.

### `amplification_end_moments`

- **In plain words:** Tells you by how much a compression force makes the bending of a column grow, when moments act at the two ends.
- **Call:** `amplification_end_moments(p: float, beta: float) -> float`. The `_f32` form `amplification_end_moments_f32` has the same arguments and calculates in 32-bit floats.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `float` | no unit | compression force over the Euler force | Finite, 0 or more, and below 1 |
| `beta` | `float` | no unit | ratio of the two end moments | Finite, from -1 to 1 |

- **Result:** The factor by which the bending grows (no unit).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `p` is below 0, is 1 or more, or is not finite; `beta` is outside -1 to 1 or not finite. Correct the input that `error.name` gives.
  - `NotFiniteError` (also an `ArithmeticError`): the result is too large. Use inputs that are smaller or less extreme.
- **Example:**

```python
import pyrmathstability as rm

result = rm.amplification_end_moments(0.3, 0.5)
print(result)
```

Output:

```text
1.1963675711587982
```

- **Method:** A closed formula from the beam-column equation for pinned ends.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-stability/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-stability/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

### `amplification_fixed_uniform_end`

- **In plain words:** Tells you by how much the bending moment at the ends of a beam-column with fixed ends grows under an even load, when it also carries a push along its length.
- **Call:** `amplification_fixed_uniform_end(p: float) -> float`. The `_f32` form `amplification_fixed_uniform_end_f32` has the same arguments and calculates in 32-bit floats.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `float` | none | load over the Euler load of the pinned member | finite, 0 or more, below 4 |

- **Result:** The amplification factor (no unit). It is 1 when `p` is 0 and it grows with `p`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `p` is not finite or is outside 0 to below 4. Correct the input that `error.name` gives.
  - `NotFiniteError` (also an `ArithmeticError`): the result is too large. Use inputs that are smaller or less extreme.
- **Example:**

```python
import pyrmathstability as rm

result = rm.amplification_fixed_uniform_end(0.3)
print(result)
```

Output:

```text
1.0531052473727185
```

- **Method:** Closed formula with sine and cosine; series for small `p`.

### `amplification_fixed_uniform_mid`

- **In plain words:** Tells you by how much the bending moment at mid-span of a beam-column with fixed ends grows under an even load, when it also carries a push along its length.
- **Call:** `amplification_fixed_uniform_mid(p: float) -> float`. The `_f32` form `amplification_fixed_uniform_mid_f32` has the same arguments and calculates in 32-bit floats.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `float` | none | load over the Euler load of the pinned member | finite, 0 or more, below 4 |

- **Result:** The amplification factor (no unit). It is 1 when `p` is 0 and it grows with `p`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `p` is not finite or is outside 0 to below 4. Correct the input that `error.name` gives.
  - `NotFiniteError` (also an `ArithmeticError`): the result is too large. Use inputs that are smaller or less extreme.
- **Example:**

```python
import pyrmathstability as rm

result = rm.amplification_fixed_uniform_mid(0.3)
print(result)
```

Output:

```text
1.0936519579177129
```

- **Method:** Closed formula with sine; series for small `p`.

### `amplification_fixed_point_load`

- **In plain words:** Tells you by how much the bending moments of a beam-column with fixed ends grow under a point load at mid-span, when it also carries a push along its length. The ends and the mid-span have the same factor.
- **Call:** `amplification_fixed_point_load(p: float) -> float`. The `_f32` form `amplification_fixed_point_load_f32` has the same arguments and calculates in 32-bit floats.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `float` | none | load over the Euler load of the pinned member | finite, 0 or more, below 4 |

- **Result:** The amplification factor (no unit). It is 1 when `p` is 0 and it grows with `p`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `p` is not finite or is outside 0 to below 4. Correct the input that `error.name` gives.
  - `NotFiniteError` (also an `ArithmeticError`): the result is too large. Use inputs that are smaller or less extreme.
- **Example:**

```python
import pyrmathstability as rm

result = rm.amplification_fixed_point_load(0.3)
print(result)
```

Output:

```text
1.0666208175543834
```

- **Method:** The formula `tan(u/2)/(u/2)` with `u` from the load ratio.

### `deflection_amplification_uniform_load`

- **In plain words:** Tells you by how much the mid-span deflection of a pinned beam-column grows under an even load, when it also carries a push along its length.
- **Call:** `deflection_amplification_uniform_load(p: float) -> float`. The `_f32` form `deflection_amplification_uniform_load_f32` has the same arguments and calculates in 32-bit floats.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `float` | none | load over the Euler load of the pinned member | finite, 0 or more, below 1 |

- **Result:** The deflection amplification factor (no unit). It is 1 when `p` is 0 and it grows with `p`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `p` is not finite or is outside 0 to below 1. Correct the input that `error.name` gives.
  - `NotFiniteError` (also an `ArithmeticError`): the result is too large. Use inputs that are smaller or less extreme.
- **Example:**

```python
import pyrmathstability as rm

result = rm.deflection_amplification_uniform_load(0.3)
print(result)
```

Output:

```text
1.4300855580462266
```

- **Method:** Closed formula with the secant of the load angle.

### `deflection_amplification_point_load`

- **In plain words:** Tells you by how much the mid-span deflection of a pinned beam-column grows under a point load at mid-span, when it also carries a push along its length.
- **Call:** `deflection_amplification_point_load(p: float) -> float`. The `_f32` form `deflection_amplification_point_load_f32` has the same arguments and calculates in 32-bit floats.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `float` | none | load over the Euler load of the pinned member | finite, 0 or more, below 1 |

- **Result:** The deflection amplification factor (no unit). It is 1 when `p` is 0 and it grows with `p`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `p` is not finite or is outside 0 to below 1. Correct the input that `error.name` gives.
  - `NotFiniteError` (also an `ArithmeticError`): the result is too large. Use inputs that are smaller or less extreme.
- **Example:**

```python
import pyrmathstability as rm

result = rm.deflection_amplification_point_load(0.3)
print(result)
```

Output:

```text
1.422813917549656
```

- **Method:** Closed formula with the tangent of the load angle.

### `deflection_amplification_fixed_uniform_load`

- **In plain words:** Tells you by how much the mid-span deflection of a beam-column with fixed ends grows under an even load, when it also carries a push along its length.
- **Call:** `deflection_amplification_fixed_uniform_load(p: float) -> float`. The `_f32` form `deflection_amplification_fixed_uniform_load_f32` has the same arguments and calculates in 32-bit floats.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `float` | none | load over the Euler load of the pinned member | finite, 0 or more, below 4 |

- **Result:** The deflection amplification factor (no unit). It is 1 when `p` is 0 and it grows with `p`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `p` is not finite or is outside 0 to below 4. Correct the input that `error.name` gives.
  - `NotFiniteError` (also an `ArithmeticError`): the result is too large. Use inputs that are smaller or less extreme.
- **Example:**

```python
import pyrmathstability as rm

result = rm.deflection_amplification_fixed_uniform_load(0.3)
print(result)
```

Output:

```text
1.0800160143728579
```

- **Method:** Closed formula with the tangent of half the load angle.

### `deflection_amplification_fixed_point_load`

- **In plain words:** Tells you by how much the mid-span deflection of a beam-column with fixed ends grows under a point load at mid-span, when it also carries a push along its length.
- **Call:** `deflection_amplification_fixed_point_load(p: float) -> float`. The `_f32` form `deflection_amplification_fixed_point_load_f32` has the same arguments and calculates in 32-bit floats.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `float` | none | load over the Euler load of the pinned member | finite, 0 or more, below 4 |

- **Result:** The deflection amplification factor (no unit). It is 1 when `p` is 0 and it grows with `p`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `p` is not finite or is outside 0 to below 4. Correct the input that `error.name` gives.
  - `NotFiniteError` (also an `ArithmeticError`): the result is too large. Use inputs that are smaller or less extreme.
- **Example:**

```python
import pyrmathstability as rm

result = rm.deflection_amplification_fixed_point_load(0.3)
print(result)
```

Output:

```text
1.0800160143728579
```

- **Method:** Closed formula with the tangent of half the load angle.

### `stability_functions`

- **In plain words:** Tells you the two stability functions `s` and `c` of a member that is pushed along its length. A frame analysis uses them for the end stiffness of the member.
- **Call:** `stability_functions(p: float) -> StabilityFunctions`. The `_f32` form `stability_functions_f32` has the same arguments and calculates in 32-bit floats.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `float` | none | load over the Euler load of the member | finite, 0 or more, below 4 |

- **Result:** A `StabilityFunctions` with two fields: `s` and `c` (no unit). At `p = 0`, `s` is 4 and `c` is 0.5.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `p` is not finite or is outside 0 to below 4. Correct the input that `error.name` gives.
  - `NotFiniteError` (also an `ArithmeticError`): a result is too large. Use inputs that are smaller or less extreme.
- **Example:**

```python
import pyrmathstability as rm

result = rm.stability_functions(0.5)
print(result)
```

Output:

```text
StabilityFunctions(s=3.2944654743104023, c=2.193645881018611)
```

- **Method:** Closed formulas with sine and cosine of the load ratio; series near zero.

## Errors

A failed calculation raises a subclass of `StabilityError`.
This example catches the error and reads the attributes that you need:

```python
import pyrmathstability as rm

try:
    rm.plate_critical_stress(4.0, 200_000.0, 0.7, 10.0, 500.0)
except rm.StabilityError as error:
    print(type(error).__name__)
    print("status:", error.status)
    print("kind_name:", error.kind_name)
    print("name:", error.name)
    print("position:", error.position)
    print("reason:", error.reason)
```

Output:

```text
InvalidInputError
status: 769
kind_name: invalid_input
name: nu
position: 2
reason: must be finite, greater than -1 and at most 1/2
```

These are the error classes:

- `InvalidInputError`: an input is not finite or is out of its domain. It is also a `ValueError`.
- `NotFiniteError`: the result is not finite. It is also an `ArithmeticError`.
- `NotConvergedError`: a root search failed. It is also an `ArithmeticError`. `found` holds the step count.
- `NullPointerError`: a required output pointer is null.
- `PanicError`: the library caught an internal panic.
- `UnknownError`: the error is not recognized.

`StabilityError` has these attributes:

- `status`: the status number of the error.
- `kind` and `kind_name`: the kind of the error, as a number and as a name.
- `name`: the name of the input that caused the error.
- `position`: the position of that input, counted from 0 (or `None`).
- `reason`: a short text that tells what is wrong.

`LibraryNotFoundError` is an `OSError`. It tells you that the shared library is absent.
A wrong argument type raises `TypeError` before the call.
The [Python documentation](https://github.com/ricemath/ricemath-stability/blob/main/docs/python.md) explains how the package is built and how it finds its library.

## Number types

Give arguments by position or by keyword. The same function name selects a form from
the types of its real arguments:

- All `float`: calculate in 64-bit floats, with the same result bits as before.
- All `int` or `fractions.Fraction`: use the checked ratio form. Each numerator and
  denominator must fit a signed 64-bit integer. These mechanics formulas have rounded
  results, so they return Python floats or the existing result objects. There is no exact
  result form in this package's current list; an exact result form would return `Fraction`.
- A `float` beside an `int` or `Fraction`: convert to the plain form. An integer that a
  float cannot represent exactly raises `ValueError` (or `OverflowError` outside its range).
  This includes `2**53 + 1`, also when written as a Fraction with denominator 1.
- All `numpy.float32`: calculate in 32-bit floats. The package checks for an already loaded
  numpy module and never imports numpy itself. Mixed float precisions use the plain form.

`bool` is refused with `TypeError`. A Fraction with denominator zero raises
`ZeroDivisionError` when it is made, before a library call. A ratio too large for the C
transport raises `OverflowError`. The `_f32` names still round inputs to 32-bit floats and
return the 32-bit result as an exact Python `float`; inputs above that range give an error.

```python
from fractions import Fraction
import pyrmathstability as rm

print(rm.amplification_uniform_load(0.0))       # plain float
print(rm.amplification_uniform_load(0))         # checked integer
print(rm.amplification_uniform_load(Fraction(0, 1)))  # checked ratio
print(rm.amplification_uniform_load_f32(0.0))   # explicit f32
```

Output:

```text
1.0
1.0
1.0
1.0
```

When numpy is installed, the automatic 32-bit call is:

```python
import numpy as np
import pyrmathstability as rm

print(rm.amplification_uniform_load(np.float32(0)))
```

Output:

```text
1.0
```

The binding accepts scalar inputs and returns fixed result objects. It has no array
input API: `euler_load_batch`, `euler_stress_batch` and `euler_slenderness_batch` have no
Python forms because the binding cannot carry their slices and output buffers.
`batch_kernel` and `batch_force_scalar` are Rust execution controls with no real arguments;
they also have no Python forms. Every other function in the shared list has plain, f32,
integer and rounded ratio forms here. Measured inputs are described below.

## Measured inputs

The [guide on numbers with an uncertainty](https://github.com/ricemath/ricemath-stability/blob/main/docs/guide/numbers-with-an-uncertainty.md) shows the plain call and the uncertain call side by side. The plain call does not change.

A measured number is any object with a real `nominal` and a real `std_dev` attribute,
for example a number type from an uncertainty package. Plain calls do not change: the
plain call is tried first, and only a call that fails for a measured argument takes this path.
Arguments may be plain numbers or measured objects in any position. The result of each output
is `value + sum of g[i] * (x[i] - x[i].nominal)`, computed with the arithmetic of the caller's
type, where `g` is the gradient from the C `_propagate` function. If a measured object has a
method `covariance(other)`, the binding passes the correlation to `_propagate`.

Plain call and measured call, side by side (`Measured` is a small type of the caller):

```python
import pyrmathstability as rm


class Measured:
    def __init__(self, nominal, std_dev):
        self.nominal, self.std_dev = nominal, std_dev

    def __sub__(self, other):
        return Measured(self.nominal - other, self.std_dev)

    def __rmul__(self, scale):
        return Measured(scale * self.nominal, abs(scale) * self.std_dev)

    def __radd__(self, other):
        return Measured(other + self.nominal, self.std_dev)


plain = rm.euler_load(200_000.0, 8.0, 4.0)
measured = rm.euler_load(Measured(200_000.0, 20.0), 8.0, 4.0)
print(plain)
print(measured.nominal, measured.std_dev)
```

Output:

```text
986960.4401089358
986960.4401089358 98.69604401089359
```

`measured.nominal` has the same bits as `plain`. An input near a limit or a corner emits
`NearLimitWarning` (a `UserWarning`) that names the input. An output with a jump is `None` in
a paired result of the classes `UncertainFoundationResult`, `UncertainPlateResult` and
`UncertainStabilityFunctions`, and the `unavailable` mapping gives the reason. A bad `std_dev`
or nominal value raises `StabilityError`, which names `std_dev` or the input. An array or
list that holds measured values raises `TypeError`.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-stability/blob/main/docs/validation-report.json) lists the test rows of each function.
It has 656 rows for 64-bit floats and 655 rows for 32-bit floats.
Some rows test the errors.
The tests compare each result with a reference value.
The reference values come from mpmath at 60 digits and from numpy and scipy.
Each row has its own bound for the error: a small multiple of the machine epsilon times a scale of the row.
The largest error in the report is 4709 times the machine epsilon times the scale for 64-bit floats, and 4991 for 32-bit floats.
Near critical loads, a small change of an input can change the result a lot.
The report is evidence for the tested cases. It is not a guarantee for all inputs.
The package gives the same result bits as the Rust library that it calls.

The batch functions are in the Rust library only.

Not in this language: euler_load_batch, euler_stress_batch, euler_slenderness_batch, batch_kernel, batch_force_scalar

## Release notes

Newest first. The [full change log](https://github.com/ricemath/ricemath-stability/blob/main/CHANGELOG.md) has all details.

- 0.1.2 (2026-12-14): New pages. Each function has a section in plain words with its inputs, its result, its errors and an example. No change to the functions or their results.
- 0.1.1 (2026-12-11): first release of `pyrmathstability` on PyPI. It has every function for 64-bit and 32-bit floats.

## Help

If you find a mistake or have a question, open an issue on the [issues page](https://github.com/ricemath/ricemath-stability/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-stability/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-stability/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
