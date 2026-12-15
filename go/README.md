# stability, for Go

**Languages:** [Rust](https://github.com/ricemath/ricemath-stability/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-stability/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-stability/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-stability/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-stability/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-stability/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-stability/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-stability/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-stability/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-stability/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-stability/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-stability/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-stability/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-stability/blob/main/docs/excel-xll.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-stability/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-stability/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-stability/blob/main/docs/pages/under-construction.md#vb)

ricemath-stability is a library of small calculations for slim parts that can bend, twist or buckle. Buckling means that a part under push suddenly bends away, even when the material is still strong. A thin ruler that you push on its ends does this. Engineers who design columns, beams, steel frames and thin plates need these numbers. So do students and people who write tools for them. You give the library sizes, material values and loads, and it gives back a force, a stress or a length. For example, you give the stiffness of a steel column and its length, and `euler_load` tells you the force at which the column starts to bend sideways. The library has no design rules and no safety factors: it gives the pure physical values.

The Go package is `ricemath.com/stability` (package name `stability`). It is pure Go. It uses only the Go standard library. It does not call Rust or C. It has the same functions as the Rust crate, for `float64` and `float32`.

## Install

The Go package is not released yet, and `go get` does not work yet. Build it from a checkout:

- Use Go 1.24 or newer. The package needs no cgo and no other module.
- It builds for linux/amd64, linux/arm64, darwin/arm64, windows/amd64, js/wasm and linux/s390x.

```sh
git clone https://github.com/ricemath/ricemath-stability.git
cd your-project
go mod edit -require=ricemath.com/stability@v0.0.0 -replace=ricemath.com/stability=../ricemath-stability/go
```

Change `../ricemath-stability/go` to the path of the `go/` folder of your checkout. Then import the package:

```go
import stability "ricemath.com/stability"
```

## Quick start

This program gets a result. Run it with `go run .` in your project:

```go
package main

import (
	"fmt"

	stability "ricemath.com/stability"
)

func main() {
	// Use N and m: E is in N/m², I in m⁴, and effective length in m.
	load, err := stability.EulerLoad(200e9, 8e-6, 4.0)
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	fmt.Printf("euler_load: %.10g N\n", load)
}
```

```text
euler_load: 986960.4401 N
```

This program shows an error. A zero elastic modulus is not allowed:

```go
package main

import (
	"errors"
	"fmt"

	stability "ricemath.com/stability"
)

func main() {
	_, err := stability.EulerLoad(0.0, 1.0, 1.0)
	fmt.Printf("invalid input: %t\n", errors.Is(err, stability.ErrInvalidInput))
	var input *stability.InvalidInputError
	if errors.As(err, &input) {
		fmt.Printf("argument: %s\n", input.Name)
		fmt.Printf("error: %s\n", input)
	}
}
```

```text
invalid input: true
argument: e
error: invalid input e: must be finite and greater than 0
```

## Functions

Use one set of units for all inputs, for example N and mm. Angles are in radians. Each function returns a result and an `error`. Use the result only when the error is `nil`. The table is the index; each name links to its section.

| Function | What it gives |
|---|---|
| [`EulerLoad`](#eulerload) | Tells you the force at which a long, thin, straight column starts to bend sideways. |
| [`EulerStress`](#eulerstress) | Tells you the stress at which a column of a given slenderness starts to bend sideways. |
| [`EulerSlenderness`](#eulerslenderness) | Tells you how slim a column may be before a given stress makes it bend sideways. |
| [`EulerLoadFoundation`](#eulerloadfoundation) | Tells you the force at which a column that rests on an elastic bed starts to bend, and how many half waves the bent shape has. |
| [`SteppedColumnFactor`](#steppedcolumnfactor) | Tells you by what factor you must multiply the force pattern of a column made of two segments of different stiffness to reach its buckling load. |
| [`SecantMaxStress`](#secantmaxstress) | Tells you the largest stress in a column when the load does not push exactly on the centre line. |
| [`SecantYieldStress`](#secantyieldstress) | Tells you the average stress at which an offset column first starts to yield (the material starts to deform for good). |
| [`SecantMaxStressUnequal`](#secantmaxstressunequal) | Tells you the largest stress in a column when the load is offset by different amounts at the two ends. |
| [`SecantYieldStressUnequal`](#secantyieldstressunequal) | Tells you the average stress at which the largest stress of a column with different end offsets reaches the yield stress. |
| [`JohnsonTransition`](#johnsontransition) | Tells you the slenderness where two column rules meet. |
| [`JohnsonStress`](#johnsonstress) | Tells you the failure stress of a column of a given slenderness, for short and long columns with one rule. |
| [`RankineStress`](#rankinestress) | Tells you the failure stress of a column by a second rule. |
| [`TangentModulus`](#tangentmodulus) | Tells you how stiff a material is at a given stress, when its stress-strain curve bends. |
| [`TangentModulusStress`](#tangentmodulusstress) | Tells you the stress at which a column of a given slenderness starts to bend sideways, when the material stiffness falls as the stress grows. |
| [`KBraced`](#kbraced) | Tells you how long a column behaves, as a share of its real length, when the frame cannot sway. |
| [`KSway`](#ksway) | Tells you how long a column behaves, as a share of its real length, when the frame can sway. |
| [`GForKBraced`](#gforkbraced) | Tells you what end stiffness ratio one end of a braced frame column needs to reach a target effective length factor. |
| [`GForKSway`](#gforksway) | Tells you what end stiffness ratio one end of a sway frame column needs to reach a target effective length factor. |
| [`Functions`](#functions-stability_functions) | Tells you the two stiffness numbers of a beam that carries a compression force. |
| [`AmplificationUniformLoad`](#amplificationuniformload) | Tells you by how much a compression force makes the bending of a column grow, when the sideways load is spread along the column. |
| [`AmplificationPointLoad`](#amplificationpointload) | Tells you by how much a compression force makes the bending of a column grow, when one sideways load acts at mid-span. |
| [`AmplificationEndMoments`](#amplificationendmoments) | Tells you by how much a compression force makes the bending of a column grow, when moments act at the two ends. |
| [`AmplificationFixedUniformEnd`](#amplificationfixeduniformend) | Tells you by how much a compression force makes the bending at the ends of a column grow, when both ends are fixed and the sideways load is spread along the column. |
| [`AmplificationFixedUniformMid`](#amplificationfixeduniformmid) | Tells you by how much a compression force makes the bending at mid-span of a column grow, when both ends are fixed and the sideways load is spread along the column. |
| [`AmplificationFixedPointLoad`](#amplificationfixedpointload) | Tells you by how much a compression force makes the bending of a column grow, when both ends are fixed and one sideways load acts at mid-span. |
| [`DeflectionAmplificationUniformLoad`](#deflectionamplificationuniformload) | Tells you by how much a compression force makes the sideways deflection of a column grow, when the ends are pinned and the sideways load is spread along the column. |
| [`DeflectionAmplificationPointLoad`](#deflectionamplificationpointload) | Tells you by how much a compression force makes the sideways deflection of a column grow, when the ends are pinned and one sideways load acts at mid-span. |
| [`DeflectionAmplificationFixedUniformLoad`](#deflectionamplificationfixeduniformload) | Tells you by how much a compression force makes the sideways deflection of a column grow, when both ends are fixed and the sideways load is spread along the column. |
| [`DeflectionAmplificationFixedPointLoad`](#deflectionamplificationfixedpointload) | Tells you by how much a compression force makes the sideways deflection of a column grow, when both ends are fixed and one sideways load acts at mid-span. |
| [`LtbMoment`](#ltbmoment) | Tells you the bending moment at which a deep, narrow beam twists and falls sideways. |
| [`LtbLength`](#ltblength) | Tells you how long a beam may span between side supports before a given moment makes it fall sideways. |
| [`LtbMomentMonosymmetric`](#ltbmomentmonosymmetric) | Tells you the bending moment at which a beam with unequal flanges twists and falls sideways. |
| [`PlateKCompression`](#platekcompression) | Tells you the buckling coefficient of a flat rectangular plate that is pushed along its length. |
| [`PlateKBiaxial`](#platekbiaxial) | Tells you the buckling coefficient of a flat plate that is pushed along its length and also pushed or pulled across its width. |
| [`PlateCriticalStress`](#platecriticalstress) | Tells you the stress at which a flat plate starts to buckle, when you know its coefficient, material, thickness and width. |
| [`PlateKCompressionClamped`](#platekcompressionclamped) | Tells you the buckling coefficient of a plate that is pressed on two opposite edges and clamped on its long sides, and the number of half waves. |
| [`PlateKCompressionFreeEdge`](#platekcompressionfreeedge) | Tells you the buckling coefficient of a plate that is pressed on two opposite edges, held on one long side and free on the other. |
| [`TorsionalLoad`](#torsionalload) | Tells you the force at which a thin open section, such as an angle or a channel, starts to twist along its length. |
| [`FlexuralTorsionalSymmetric`](#flexuraltorsionalsymmetric) | Tells you the buckling force of a column that bends and twists together, when the section has one line of symmetry. |
| [`FlexuralTorsionalLoad`](#flexuraltorsionalload) | Tells you the buckling force of a column that bends and twists together, when the section has no line of symmetry. |

Each example below runs a function with realistic values and shows the printed result. A test runs every example and compares its output with the page.

### `EulerLoad`

- **In plain words:** Tells you the force at which a long, thin, straight column starts to bend sideways. You need it when you check that a column is not too slim for its load.
- **Call:** `func EulerLoad[T Float](e, i, l_eff T) (T, error)`. `T` is `float64` or `float32`. For single precision, name the type: `stability.EulerLoad[float32]`, then give the same arguments. The same section applies. All arguments have the same type.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `e` | `T` | e.g. Pa | elastic modulus of the material, a stress | Finite, above 0. |
  | `i` | `T` | length to the power 4 | second moment of area of the cross-section | Finite, above 0. |
  | `l_eff` | `T` | length | effective length of the column | Finite, above 0. |

- **Result:** `T`. The critical force, in the force unit that fits `e` and the lengths.
- **Errors:**
  - `*InvalidInputError` (`errors.Is(err, stability.ErrInvalidInput)`): `e`, `i` or `l_eff` is not finite or is 0 or less. Field `Name` gives the first input that fails. Correct that input.
  - `*NotFiniteError` (`errors.Is(err, stability.ErrNotFinite)`): the result is too large for the type. Use smaller values, or use `float64`.
- **Example:**

  ```go
  v, err := stability.EulerLoad(200000.0, 1000000.0, 3000.0)
  if err != nil {
  	fmt.Printf("error: %v\n", err)
  	return
  }
  fmt.Printf("euler_load: %.10g N\n", v)
  ```

  ```text
  euler_load: 219324.5422 N
  ```
- **Method:** Euler's elastic buckling formula: pi squared times stiffness over effective length squared.

### `EulerStress`

- **In plain words:** Tells you the stress at which a column of a given slenderness starts to bend sideways. Use it when you know the slenderness and not the section.
- **Call:** `func EulerStress[T Float](e, slenderness T) (T, error)`. `T` is `float64` or `float32`. For single precision, name the type: `stability.EulerStress[float32]`, then give the same arguments. The same section applies. All arguments have the same type.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `e` | `T` | stress | elastic modulus | Finite, above 0. |
  | `slenderness` | `T` | no unit | effective length divided by radius of gyration | Finite, above 0. |

- **Result:** `T`. The critical stress, in the unit of `e`.
- **Errors:**
  - `*InvalidInputError` (`errors.Is(err, stability.ErrInvalidInput)`): `e` or `slenderness` is not finite or is 0 or less. Field `Name` gives the first input that fails. Correct that input.
  - `*NotFiniteError` (`errors.Is(err, stability.ErrNotFinite)`): the result is too large for the type. Use smaller values, or use `float64`.
- **Example:**

  ```go
  v, err := stability.EulerStress(200000.0, 100.0)
  if err != nil {
  	fmt.Printf("error: %v\n", err)
  	return
  }
  fmt.Printf("euler_stress: %.10g N/mm^2\n", v)
  ```

  ```text
  euler_stress: 197.392088 N/mm^2
  ```
- **Method:** Euler stress: pi squared times `e` over slenderness squared.

### `EulerSlenderness`

- **In plain words:** Tells you how slim a column may be before a given stress makes it bend sideways. It is the reverse of `euler_stress`.
- **Call:** `func EulerSlenderness[T Float](e, stress T) (T, error)`. `T` is `float64` or `float32`. For single precision, name the type: `stability.EulerSlenderness[float32]`, then give the same arguments. The same section applies. All arguments have the same type.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `e` | `T` | stress | elastic modulus | Finite, above 0. |
  | `stress` | `T` | see meaning | target stress, same unit as `e` | Finite, above 0. |

- **Result:** `T`. The slenderness (no unit).
- **Errors:**
  - `*InvalidInputError` (`errors.Is(err, stability.ErrInvalidInput)`): `e` or `stress` is not finite or is 0 or less. Field `Name` gives the first input that fails. Correct that input.
  - `*NotFiniteError` (`errors.Is(err, stability.ErrNotFinite)`): the result is too large for the type. Use smaller values, or use `float64`.
- **Example:**

  ```go
  v, err := stability.EulerSlenderness(200000.0, 150.0)
  if err != nil {
  	fmt.Printf("error: %v\n", err)
  	return
  }
  fmt.Printf("euler_slenderness: %.10g\n", v)
  ```

  ```text
  euler_slenderness: 114.7147442
  ```
- **Method:** Solves the Euler stress formula for the slenderness.

### `EulerLoadFoundation`

- **In plain words:** Tells you the force at which a column that rests on an elastic bed starts to bend, and how many half waves the bent shape has. The bed can be soil or a row of springs along the column.
- **Call:** `func EulerLoadFoundation[T Float](e, i, l, k_f T) ([2]T, error)`. `T` is `float64` or `float32`. For single precision, name the type: `stability.EulerLoadFoundation[float32]`, then give the same arguments. The same section applies. All arguments have the same type.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `e` | `T` | stress | elastic modulus | Finite, above 0. |
  | `i` | `T` | length to the power 4 | second moment of area | Finite, above 0. |
  | `l` | `T` | length | length of the column | Finite, above 0. |
  | `k_f` | `T` | force per length squared | stiffness of the bed | Finite, 0 or more. |

- **Result:** `[2]T`. Element 0 is the critical force (force). Element 1 is the number of half waves `m` of the buckled shape (no unit).
- **Errors:**
  - `*InvalidInputError` (`errors.Is(err, stability.ErrInvalidInput)`): `e`, `i` or `l` is 0 or less; `k_f` is below 0; an input is not finite. Field `Name` gives the first input that fails. Correct that input.
  - `*NotFiniteError` (`errors.Is(err, stability.ErrNotFinite)`): the result is too large for the type. Use smaller values, or use `float64`.
- **Example:**

  ```go
  v, err := stability.EulerLoadFoundation(200000.0, 1000000.0, 3000.0, 0.5)
  if err != nil {
  	fmt.Printf("error: %v\n", err)
  	return
  }
  fmt.Printf("euler_load_foundation: load=%.10g m=%.10g\n", v[0], v[1])
  ```

  ```text
  euler_load_foundation: load=675269.8686 m=1
  ```
- **Method:** Tries whole numbers of half waves and takes the one with the lowest force.

### `SteppedColumnFactor`

- **In plain words:** Tells you by what factor you must multiply the force pattern of a column made of two segments of different stiffness to reach its buckling load. Use it for a column that has a thicker part and a thinner part.
- **Call:** `func SteppedColumnFactor[T Float](e, i1, l1, n1, i2, l2, n2 T) (T, error)`. `T` is `float64` or `float32`. For single precision, name the type: `stability.SteppedColumnFactor[float32]`, then give the same arguments. The same section applies. All arguments have the same type.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `e` | `T` | stress | elastic modulus | Finite, above 0. |
  | `i1` | `T` | length to the power 4 | second moment of area of segment 1 | Finite, above 0. |
  | `l1` | `T` | length | length of segment 1 | Finite, above 0. |
  | `n1` | `T` | force | axial force in segment 1 | Finite, above 0. |
  | `i2` | `T` | length to the power 4 | second moment of area of segment 2 | Finite, above 0. |
  | `l2` | `T` | length | length of segment 2 | Finite, above 0. |
  | `n2` | `T` | force | axial force in segment 2 | Finite, above 0. |

- **Result:** `T`. The factor (no unit). Multiply `n1` and `n2` by it to get the buckling forces.
- **Errors:**
  - `*InvalidInputError` (`errors.Is(err, stability.ErrInvalidInput)`): An input is 0 or less or is not finite. Field `Name` gives the first input that fails. Correct that input.
  - `*NotFiniteError` (`errors.Is(err, stability.ErrNotFinite)`): the result is too large for the type. Use smaller values, or use `float64`.
  - `*NotConvergedError` (`errors.Is(err, stability.ErrNotConverged)`): the root search ended before it found a result. Field `Steps` gives the steps made. Check the inputs; they may be extreme.
- **Example:**

  ```go
  v, err := stability.SteppedColumnFactor(200000.0, 1000000.0, 1500.0, 1000.0, 500000.0, 1500.0, 1000.0)
  if err != nil {
  	fmt.Printf("error: %v\n", err)
  	return
  }
  fmt.Printf("stepped_column_factor: %.10g\n", v)
  ```

  ```text
  stepped_column_factor: 45.93850882
  ```
- **Method:** Finds the first root of the buckling condition of the two segments by a root search.

### `SecantMaxStress`

- **In plain words:** Tells you the largest stress in a column when the load does not push exactly on the centre line. Use it to see how much a small offset adds to the stress.
- **Call:** `func SecantMaxStress[T Float](sigma, e, slenderness, ecc T) (T, error)`. `T` is `float64` or `float32`. For single precision, name the type: `stability.SecantMaxStress[float32]`, then give the same arguments. The same section applies. All arguments have the same type.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sigma` | `T` | stress | average stress, force over area | Finite, 0 or more, and below the Euler stress of the column. |
  | `e` | `T` | see meaning | elastic modulus, same unit | Finite, above 0. |
  | `slenderness` | `T` | no unit | effective length over radius of gyration | Finite, above 0. |
  | `ecc` | `T` | no unit | offset ratio, offset times distance to the edge over radius of gyration squared | Finite, 0 or more. |

- **Result:** `T`. The largest stress, in the unit of `sigma`.
- **Errors:**
  - `*InvalidInputError` (`errors.Is(err, stability.ErrInvalidInput)`): `sigma` is below 0, or is at or above the Euler stress; `e` or `slenderness` is 0 or less; `ecc` is below 0; an input is not finite. Field `Name` gives the first input that fails. Correct that input.
  - `*NotFiniteError` (`errors.Is(err, stability.ErrNotFinite)`): the result is too large for the type. Use smaller values, or use `float64`.
- **Example:**

  ```go
  v, err := stability.SecantMaxStress(100.0, 200000.0, 100.0, 0.2)
  if err != nil {
  	fmt.Printf("error: %v\n", err)
  	return
  }
  fmt.Printf("secant_max_stress: %.10g N/mm^2\n", v)
  ```

  ```text
  secant_max_stress: 145.7193843 N/mm^2
  ```
- **Method:** The secant formula of a column with pinned ends and an offset load.

### `SecantYieldStress`

- **In plain words:** Tells you the average stress at which an offset column first starts to yield (the material starts to deform for good). It is the reverse of `secant_max_stress`.
- **Call:** `func SecantYieldStress[T Float](yield_stress, e, slenderness, ecc T) (T, error)`. `T` is `float64` or `float32`. For single precision, name the type: `stability.SecantYieldStress[float32]`, then give the same arguments. The same section applies. All arguments have the same type.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `yield_stress` | `T` | stress | yield stress of the material | Finite, above 0. |
  | `e` | `T` | see meaning | elastic modulus, same unit | Finite, above 0. |
  | `slenderness` | `T` | see meaning | no unit | Finite, above 0. |
  | `ecc` | `T` | no unit | offset ratio, as for `secant_max_stress` | Finite, above 0. |

- **Result:** `T`. The average stress at first yield, in the unit of `yield_stress`.
- **Errors:**
  - `*InvalidInputError` (`errors.Is(err, stability.ErrInvalidInput)`): An input is not finite or is 0 or less. Field `Name` gives the first input that fails. Correct that input.
  - `*NotFiniteError` (`errors.Is(err, stability.ErrNotFinite)`): the result is too large for the type. Use smaller values, or use `float64`.
  - `*NotConvergedError` (`errors.Is(err, stability.ErrNotConverged)`): the root search ended before it found a result. Field `Steps` gives the steps made. Check the inputs; they may be extreme.
- **Example:**

  ```go
  v, err := stability.SecantYieldStress(250.0, 200000.0, 100.0, 0.2)
  if err != nil {
  	fmt.Printf("error: %v\n", err)
  	return
  }
  fmt.Printf("secant_yield_stress: %.10g N/mm^2\n", v)
  ```

  ```text
  secant_yield_stress: 138.944935 N/mm^2
  ```
- **Method:** Searches by bisection for the stress at which the largest stress equals the yield stress.

### `SecantMaxStressUnequal`

- **In plain words:** Tells you the largest stress in a column when the load is offset by different amounts at the two ends. Use it when the load does not push at the same distance from the centre line at both ends.
- **Call:** `func SecantMaxStressUnequal[T Float](sigma, e, slenderness, ecc_a, ecc_b T) (T, error)`. `T` is `float64` or `float32`. For single precision, name the type: `stability.SecantMaxStressUnequal[float32]`, then give the same arguments. The same section applies. All arguments have the same type.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sigma` | `T` | stress | average stress, force over area | Finite, 0 or more, and below the Euler stress. |
  | `e` | `T` | stress | elastic modulus | Finite, above 0. |
  | `slenderness` | `T` | no unit | effective length over radius of gyration | Finite, above 0. |
  | `ecc_a` | `T` | no unit | offset ratio at end A | Finite; its size is at most `ecc_b`; it may be negative. |
  | `ecc_b` | `T` | no unit | offset ratio at end B | Finite, 0 or more. |

- **Result:** `T`. The largest compressive stress, in the unit of `sigma`.
- **Errors:**
  - `*InvalidInputError` (`errors.Is(err, stability.ErrInvalidInput)`): `sigma` is below 0 or not below the Euler stress; `e` or `slenderness` is 0 or less; `ecc_b` is below 0; the size of `ecc_a` is above `ecc_b`; an input is not finite. Field `Name` gives the first input that fails. Correct that input.
  - `*NotFiniteError` (`errors.Is(err, stability.ErrNotFinite)`): the result is too large for the type. Use smaller values, or use `float64`.
- **Example:**

  ```go
  v, err := stability.SecantMaxStressUnequal(100.0, 200000.0, 100.0, 0.1, 0.2)
  if err != nil {
  	fmt.Printf("error: %v\n", err)
  	return
  }
  fmt.Printf("secant_max_stress_unequal: %.10g N/mm^2\n", v)
  ```

  ```text
  secant_max_stress_unequal: 134.7374247 N/mm^2
  ```
- **Method:** The secant formula with a different offset at each end. It uses the plain secant formula when the two offsets are equal.

### `SecantYieldStressUnequal`

- **In plain words:** Tells you the average stress at which the largest stress of a column with different end offsets reaches the yield stress.
- **Call:** `func SecantYieldStressUnequal[T Float](yield_stress, e, slenderness, ecc_a, ecc_b T) (T, error)`. `T` is `float64` or `float32`. For single precision, name the type: `stability.SecantYieldStressUnequal[float32]`, then give the same arguments. The same section applies. All arguments have the same type.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `yield_stress` | `T` | stress | yield stress | Finite, above 0. |
  | `e` | `T` | stress | elastic modulus | Finite, above 0. |
  | `slenderness` | `T` | no unit | effective length over radius of gyration | Finite, above 0. |
  | `ecc_a` | `T` | no unit | offset ratio at end A | Finite; its size is at most `ecc_b`; it may be negative. |
  | `ecc_b` | `T` | no unit | offset ratio at end B | Finite, 0 or more. |

- **Result:** `T`. The average stress at first yield, in the unit of `yield_stress`.
- **Errors:**
  - `*InvalidInputError` (`errors.Is(err, stability.ErrInvalidInput)`): `yield_stress`, `e` or `slenderness` is 0 or less; `ecc_b` is below 0; the size of `ecc_a` is above `ecc_b`; an input is not finite. Field `Name` gives the first input that fails. Correct that input.
  - `*NotFiniteError` (`errors.Is(err, stability.ErrNotFinite)`): the result is too large for the type. Use smaller values, or use `float64`.
  - `*NotConvergedError` (`errors.Is(err, stability.ErrNotConverged)`): the root search ended before it found a result. Field `Steps` gives the steps made. Check the inputs; they may be extreme.
- **Example:**

  ```go
  v, err := stability.SecantYieldStressUnequal(250.0, 200000.0, 100.0, 0.1, 0.2)
  if err != nil {
  	fmt.Printf("error: %v\n", err)
  	return
  }
  fmt.Printf("secant_yield_stress_unequal: %.10g N/mm^2\n", v)
  ```

  ```text
  secant_yield_stress_unequal: 146.8688607 N/mm^2
  ```
- **Method:** Searches by bisection for the average stress at which the largest stress equals the yield stress.

### `JohnsonTransition`

- **In plain words:** Tells you the slenderness where two column rules meet. Below it the column fails by yielding. Above it the column bends sideways.
- **Call:** `func JohnsonTransition[T Float](yield_stress, e T) (T, error)`. `T` is `float64` or `float32`. For single precision, name the type: `stability.JohnsonTransition[float32]`, then give the same arguments. The same section applies. All arguments have the same type.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `yield_stress` | `T` | stress | yield stress | Finite, above 0. |
  | `e` | `T` | see meaning | elastic modulus, same unit | Finite, above 0. |

- **Result:** `T`. The transition slenderness (no unit).
- **Errors:**
  - `*InvalidInputError` (`errors.Is(err, stability.ErrInvalidInput)`): `yield_stress` or `e` is not finite or is 0 or less. Field `Name` gives the first input that fails. Correct that input.
  - `*NotFiniteError` (`errors.Is(err, stability.ErrNotFinite)`): the result is too large for the type. Use smaller values, or use `float64`.
- **Example:**

  ```go
  v, err := stability.JohnsonTransition(250.0, 200000.0)
  if err != nil {
  	fmt.Printf("error: %v\n", err)
  	return
  }
  fmt.Printf("johnson_transition: %.10g\n", v)
  ```

  ```text
  johnson_transition: 125.6637061
  ```
- **Method:** Makes the parabola and the Euler curve meet with the same slope, and gives the slenderness at that point.

### `JohnsonStress`

- **In plain words:** Tells you the failure stress of a column of a given slenderness, for short and long columns with one rule. Use it when a column may yield before it bends.
- **Call:** `func JohnsonStress[T Float](yield_stress, e, slenderness T) (T, error)`. `T` is `float64` or `float32`. For single precision, name the type: `stability.JohnsonStress[float32]`, then give the same arguments. The same section applies. All arguments have the same type.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `yield_stress` | `T` | stress | yield stress | Finite, above 0. |
  | `e` | `T` | see meaning | elastic modulus, same unit | Finite, above 0. |
  | `slenderness` | `T` | see meaning | no unit | Finite, 0 or more. |

- **Result:** `T`. The stress, in the unit of `yield_stress`. A slenderness of 0 gives the yield stress.
- **Errors:**
  - `*InvalidInputError` (`errors.Is(err, stability.ErrInvalidInput)`): `yield_stress` or `e` is 0 or less; `slenderness` is below 0; an input is not finite. Field `Name` gives the first input that fails. Correct that input.
  - `*NotFiniteError` (`errors.Is(err, stability.ErrNotFinite)`): the result is too large for the type. Use smaller values, or use `float64`.
- **Example:**

  ```go
  v, err := stability.JohnsonStress(250.0, 200000.0, 60.0)
  if err != nil {
  	fmt.Printf("error: %v\n", err)
  	return
  }
  fmt.Printf("johnson_stress: %.10g N/mm^2\n", v)
  ```

  ```text
  johnson_stress: 221.5034171 N/mm^2
  ```
- **Method:** A parabola below the transition slenderness, and the Euler stress above it.

### `RankineStress`

- **In plain words:** Tells you the failure stress of a column by a second rule. This rule blends yielding and sideways bending in one smooth curve.
- **Call:** `func RankineStress[T Float](yield_stress, e, slenderness T) (T, error)`. `T` is `float64` or `float32`. For single precision, name the type: `stability.RankineStress[float32]`, then give the same arguments. The same section applies. All arguments have the same type.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `yield_stress` | `T` | stress | yield stress | Finite, above 0. |
  | `e` | `T` | see meaning | elastic modulus, same unit | Finite, above 0. |
  | `slenderness` | `T` | see meaning | no unit | Finite, 0 or more. |

- **Result:** `T`. The stress, in the unit of `yield_stress`. A slenderness of 0 gives the yield stress.
- **Errors:**
  - `*InvalidInputError` (`errors.Is(err, stability.ErrInvalidInput)`): `yield_stress` or `e` is 0 or less; `slenderness` is below 0; an input is not finite. Field `Name` gives the first input that fails. Correct that input.
  - `*NotFiniteError` (`errors.Is(err, stability.ErrNotFinite)`): the result is too large for the type. Use smaller values, or use `float64`.
- **Example:**

  ```go
  v, err := stability.RankineStress(250.0, 200000.0, 100.0)
  if err != nil {
  	fmt.Printf("error: %v\n", err)
  	return
  }
  fmt.Printf("rankine_stress: %.10g N/mm^2\n", v)
  ```

  ```text
  rankine_stress: 110.3015081 N/mm^2
  ```
- **Method:** Combines the yield stress and the Euler stress as the reverse of the sum of their reverses.

### `TangentModulus`

- **In plain words:** Tells you how stiff a material is at a given stress, when its stress-strain curve bends. Steel and aluminium without a clear yield point behave like this.
- **Call:** `func TangentModulus[T Float](e, sigma_02, n, sigma T) (T, error)`. `T` is `float64` or `float32`. For single precision, name the type: `stability.TangentModulus[float32]`, then give the same arguments. The same section applies. All arguments have the same type.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `e` | `T` | stress | elastic modulus | Finite, above 0. |
  | `sigma_02` | `T` | stress | stress at 0.2 percent permanent strain | Finite, above 0. |
  | `n` | `T` | no unit | shape number of the curve | Finite, above 1. |
  | `sigma` | `T` | stress | stress at which you want the stiffness | Finite, 0 or more. |

- **Result:** `T`. The tangent modulus, in the unit of `e`. At `sigma` = 0 it equals `e`.
- **Errors:**
  - `*InvalidInputError` (`errors.Is(err, stability.ErrInvalidInput)`): `e` or `sigma_02` is 0 or less; `n` is 1 or less; `sigma` is below 0; an input is not finite. Field `Name` gives the first input that fails. Correct that input.
  - `*NotFiniteError` (`errors.Is(err, stability.ErrNotFinite)`): the result is too large for the type. Use smaller values, or use `float64`.
- **Example:**

  ```go
  v, err := stability.TangentModulus(200000.0, 250.0, 10.0, 200.0)
  if err != nil {
  	fmt.Printf("error: %v\n", err)
  	return
  }
  fmt.Printf("tangent_modulus: %.10g N/mm^2\n", v)
  ```

  ```text
  tangent_modulus: 63542.82416 N/mm^2
  ```
- **Method:** The tangent of a Ramberg-Osgood stress-strain curve.

### `TangentModulusStress`

- **In plain words:** Tells you the stress at which a column of a given slenderness starts to bend sideways, when the material stiffness falls as the stress grows.
- **Call:** `func TangentModulusStress[T Float](e, sigma_02, n, slenderness T) (T, error)`. `T` is `float64` or `float32`. For single precision, name the type: `stability.TangentModulusStress[float32]`, then give the same arguments. The same section applies. All arguments have the same type.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `e` | `T` | stress | elastic modulus | Finite, above 0. |
  | `sigma_02` | `T` | stress | stress at 0.2 percent permanent strain | Finite, above 0. |
  | `n` | `T` | no unit | shape number of the curve | Finite, above 1. |
  | `slenderness` | `T` | no unit | effective length over radius of gyration | Finite, above 0. |

- **Result:** `T`. The critical stress, in the unit of `e`.
- **Errors:**
  - `*InvalidInputError` (`errors.Is(err, stability.ErrInvalidInput)`): `e`, `sigma_02` or `slenderness` is 0 or less; `n` is 1 or less; an input is not finite. Field `Name` gives the first input that fails. Correct that input.
  - `*NotFiniteError` (`errors.Is(err, stability.ErrNotFinite)`): the result is too large for the type. Use smaller values, or use `float64`.
  - `*NotConvergedError` (`errors.Is(err, stability.ErrNotConverged)`): the root search ended before it found a result. Field `Steps` gives the steps made. Check the inputs; they may be extreme.
- **Example:**

  ```go
  v, err := stability.TangentModulusStress(200000.0, 250.0, 10.0, 60.0)
  if err != nil {
  	fmt.Printf("error: %v\n", err)
  	return
  }
  fmt.Printf("tangent_modulus_stress: %.10g N/mm^2\n", v)
  ```

  ```text
  tangent_modulus_stress: 196.0729488 N/mm^2
  ```
- **Method:** Searches by bisection for the stress at which the Euler stress with the tangent modulus equals the stress.

### `KBraced`

- **In plain words:** Tells you how long a column behaves, as a share of its real length, when the frame cannot sway. Use the answer with `euler_load`.
- **Call:** `func KBraced[T Float](ga, gb T) (T, error)`. `T` is `float64` or `float32`. For single precision, name the type: `stability.KBraced[float32]`, then give the same arguments. The same section applies. All arguments have the same type.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ga` | `T` | no unit | stiffness ratio at one end, the sum of column stiffness over the sum of beam stiffness | Finite, above 0. Tested from 0.000001 to 1000000. |
  | `gb` | `T` | see meaning | same ratio at the other end | Finite, above 0. |

- **Result:** `T`. The effective length factor K (no unit).
- **Errors:**
  - `*InvalidInputError` (`errors.Is(err, stability.ErrInvalidInput)`): `ga` or `gb` is not finite or is 0 or less; or the result is not finite. Field `Name` gives the first input that fails. Correct that input.
  - `*NotConvergedError` (`errors.Is(err, stability.ErrNotConverged)`): the root search ended before it found a result. Field `Steps` gives the steps made. Check the inputs; they may be extreme.
- **Example:**

  ```go
  v, err := stability.KBraced(1.0, 1.0)
  if err != nil {
  	fmt.Printf("error: %v\n", err)
  	return
  }
  fmt.Printf("k_braced: %.10g\n", v)
  ```

  ```text
  k_braced: 0.7742650686
  ```
- **Method:** Solves the alignment chart equation for a frame that cannot sway, by a root search.

### `KSway`

- **In plain words:** Tells you how long a column behaves, as a share of its real length, when the frame can sway. The answer is more than 1.
- **Call:** `func KSway[T Float](ga, gb T) (T, error)`. `T` is `float64` or `float32`. For single precision, name the type: `stability.KSway[float32]`, then give the same arguments. The same section applies. All arguments have the same type.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ga` | `T` | no unit | stiffness ratio at one end | Finite, above 0. Tested from 0.000001 to 1000000. |
  | `gb` | `T` | see meaning | same ratio at the other end | Finite, above 0. |

- **Result:** `T`. The effective length factor K (no unit), above 1.
- **Errors:**
  - `*InvalidInputError` (`errors.Is(err, stability.ErrInvalidInput)`): `ga` or `gb` is not finite or is 0 or less; or the result is not finite. Field `Name` gives the first input that fails. Correct that input.
  - `*NotConvergedError` (`errors.Is(err, stability.ErrNotConverged)`): the root search ended before it found a result. Field `Steps` gives the steps made. Check the inputs; they may be extreme.
- **Example:**

  ```go
  v, err := stability.KSway(1.0, 1.0)
  if err != nil {
  	fmt.Printf("error: %v\n", err)
  	return
  }
  fmt.Printf("k_sway: %.10g\n", v)
  ```

  ```text
  k_sway: 1.317275103
  ```
- **Method:** Solves the alignment chart equation for a frame that can sway, by a root search.

### `GForKBraced`

- **In plain words:** Tells you what end stiffness ratio one end of a braced frame column needs to reach a target effective length factor. It is the reverse of `k_braced`.
- **Call:** `func GForKBraced[T Float](k, gb T) (T, error)`. `T` is `float64` or `float32`. For single precision, name the type: `stability.GForKBraced[float32]`, then give the same arguments. The same section applies. All arguments have the same type.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `k` | `T` | no unit | target effective length factor | Finite, above 0.5 and below 1. |
  | `gb` | `T` | no unit | end stiffness ratio of the other end | Finite, above 0. |

- **Result:** `T`. The end stiffness ratio of the first end (no unit).
- **Errors:**
  - `*InvalidInputError` (`errors.Is(err, stability.ErrInvalidInput)`): `k` is not above 0.5 and below 1; `gb` is 0 or less; an input is not finite; the target cannot be reached with this `gb`. Field `Name` gives the first input that fails. Correct that input.
  - `*NotFiniteError` (`errors.Is(err, stability.ErrNotFinite)`): the result is too large for the type. Use smaller values, or use `float64`.
- **Example:**

  ```go
  v, err := stability.GForKBraced(0.8, 1.0)
  if err != nil {
  	fmt.Printf("error: %v\n", err)
  	return
  }
  fmt.Printf("g_for_k_braced: %.10g\n", v)
  ```

  ```text
  g_for_k_braced: 1.54403179
  ```
- **Method:** Solves the alignment equation of the braced frame for the stiffness ratio of one end.

### `GForKSway`

- **In plain words:** Tells you what end stiffness ratio one end of a sway frame column needs to reach a target effective length factor. It is the reverse of `k_sway`.
- **Call:** `func GForKSway[T Float](k, gb T) (T, error)`. `T` is `float64` or `float32`. For single precision, name the type: `stability.GForKSway[float32]`, then give the same arguments. The same section applies. All arguments have the same type.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `k` | `T` | no unit | target effective length factor | Finite, above 1. |
  | `gb` | `T` | no unit | end stiffness ratio of the other end | Finite, above 0. |

- **Result:** `T`. The end stiffness ratio of the first end (no unit).
- **Errors:**
  - `*InvalidInputError` (`errors.Is(err, stability.ErrInvalidInput)`): `k` is not above 1; `gb` is 0 or less; an input is not finite; the target cannot be reached with this `gb`. Field `Name` gives the first input that fails. Correct that input.
  - `*NotFiniteError` (`errors.Is(err, stability.ErrNotFinite)`): the result is too large for the type. Use smaller values, or use `float64`.
- **Example:**

  ```go
  v, err := stability.GForKSway(1.5, 1.0)
  if err != nil {
  	fmt.Printf("error: %v\n", err)
  	return
  }
  fmt.Printf("g_for_k_sway: %.10g\n", v)
  ```

  ```text
  g_for_k_sway: 2.469126625
  ```
- **Method:** Solves the alignment equation of the sway frame for the stiffness ratio of one end.

### `Functions` (`stability_functions`)

- **In plain words:** Tells you the two stiffness numbers of a beam that carries a compression force. They change the stiffness of a member in a frame analysis when it is loaded in compression.
- **Call:** `func Functions[T Float](p T) ([2]T, error)`. `T` is `float64` or `float32`. For single precision, name the type: `stability.Functions[float32]`, then give the same arguments. The same section applies. All arguments have the same type.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `T` | no unit | compression force over the Euler force | Finite, 0 or more, and below 4. |

- **Result:** `[2]T` (no unit). Element 0 is `s`, the first stability function. Element 1 is the product `s` times `c`, where `c` is the second stability function. At `p` = 0 the result is `[4, 2]`.
- **Errors:**
  - `*InvalidInputError` (`errors.Is(err, stability.ErrInvalidInput)`): `p` is below 0, is 4 or more, or is not finite; or a result is not finite. Field `Name` gives the first input that fails. Correct that input.
- **Example:**

  ```go
  v, err := stability.Functions(0.5)
  if err != nil {
  	fmt.Printf("error: %v\n", err)
  	return
  }
  fmt.Printf("stability_functions: s=%.10g sc=%.10g\n", v[0], v[1])
  ```

  ```text
  stability_functions: s=3.294465474 sc=2.193645881
  ```
- **Method:** Closed formulas with sine and cosine of the load ratio; a series avoids loss of digits for small arguments.

### `AmplificationUniformLoad`

- **In plain words:** Tells you by how much a compression force makes the bending of a column grow, when the sideways load is spread along the column.
- **Call:** `func AmplificationUniformLoad[T Float](p T) (T, error)`. `T` is `float64` or `float32`. For single precision, name the type: `stability.AmplificationUniformLoad[float32]`, then give the same arguments. The same section applies. All arguments have the same type.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `T` | no unit | compression force over the Euler force of the column | Finite, 0 or more, and below 1. |

- **Result:** `T`. The factor by which the bending grows (no unit).
- **Errors:**
  - `*InvalidInputError` (`errors.Is(err, stability.ErrInvalidInput)`): `p` is below 0, is 1 or more, or is not finite. Field `Name` gives the first input that fails. Correct that input.
  - `*NotFiniteError` (`errors.Is(err, stability.ErrNotFinite)`): the result is too large for the type. Use smaller values, or use `float64`.
- **Example:**

  ```go
  v, err := stability.AmplificationUniformLoad(0.5)
  if err != nil {
  	fmt.Printf("error: %v\n", err)
  	return
  }
  fmt.Printf("amplification_uniform_load: %.10g\n", v)
  ```

  ```text
  amplification_uniform_load: 2.029944629
  ```
- **Method:** A closed formula from the beam-column equation for pinned ends.

### `AmplificationPointLoad`

- **In plain words:** Tells you by how much a compression force makes the bending of a column grow, when one sideways load acts at mid-span.
- **Call:** `func AmplificationPointLoad[T Float](p T) (T, error)`. `T` is `float64` or `float32`. For single precision, name the type: `stability.AmplificationPointLoad[float32]`, then give the same arguments. The same section applies. All arguments have the same type.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `T` | no unit | compression force over the Euler force | Finite, 0 or more, and below 1. |

- **Result:** `T`. The factor by which the bending grows (no unit).
- **Errors:**
  - `*InvalidInputError` (`errors.Is(err, stability.ErrInvalidInput)`): `p` is below 0, is 1 or more, or is not finite. Field `Name` gives the first input that fails. Correct that input.
  - `*NotFiniteError` (`errors.Is(err, stability.ErrNotFinite)`): the result is too large for the type. Use smaller values, or use `float64`.
- **Example:**

  ```go
  v, err := stability.AmplificationPointLoad(0.5)
  if err != nil {
  	fmt.Printf("error: %v\n", err)
  	return
  }
  fmt.Printf("amplification_point_load: %.10g\n", v)
  ```

  ```text
  amplification_point_load: 1.816828127
  ```
- **Method:** A closed formula from the beam-column equation for pinned ends.

### `AmplificationEndMoments`

- **In plain words:** Tells you by how much a compression force makes the bending of a column grow, when moments act at the two ends.
- **Call:** `func AmplificationEndMoments[T Float](p, beta T) (T, error)`. `T` is `float64` or `float32`. For single precision, name the type: `stability.AmplificationEndMoments[float32]`, then give the same arguments. The same section applies. All arguments have the same type.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `T` | no unit | compression force over the Euler force | Finite, 0 or more, and below 1. |
  | `beta` | `T` | no unit | ratio of the two end moments | Finite, from -1 to 1. |

- **Result:** `T`. The factor by which the bending grows (no unit).
- **Errors:**
  - `*InvalidInputError` (`errors.Is(err, stability.ErrInvalidInput)`): `p` is below 0, is 1 or more, or is not finite; `beta` is outside -1 to 1 or not finite. Field `Name` gives the first input that fails. Correct that input.
  - `*NotFiniteError` (`errors.Is(err, stability.ErrNotFinite)`): the result is too large for the type. Use smaller values, or use `float64`.
- **Example:**

  ```go
  v, err := stability.AmplificationEndMoments(0.5, 0.5)
  if err != nil {
  	fmt.Printf("error: %v\n", err)
  	return
  }
  fmt.Printf("amplification_end_moments: %.10g\n", v)
  ```

  ```text
  amplification_end_moments: 1.712017584
  ```
- **Method:** A closed formula from the beam-column equation for pinned ends.

### `AmplificationFixedUniformEnd`

- **In plain words:** Tells you by how much a compression force makes the bending at the ends of a column grow, when both ends are fixed and the sideways load is spread along the column.
- **Call:** `func AmplificationFixedUniformEnd[T Float](p T) (T, error)`. `T` is `float64` or `float32`. For single precision, name the type: `stability.AmplificationFixedUniformEnd[float32]`, then give the same arguments. The same section applies. All arguments have the same type.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `T` | no unit | compression force over the Euler force of the column | Finite, 0 or more, and below 4. |

- **Result:** `T`. The factor by which the bending at the ends grows (no unit).
- **Errors:**
  - `*InvalidInputError` (`errors.Is(err, stability.ErrInvalidInput)`): `p` is below 0, is 4 or more, or is not finite. Field `Name` gives the first input that fails. Correct that input.
  - `*NotFiniteError` (`errors.Is(err, stability.ErrNotFinite)`): the result is too large for the type. Use smaller values, or use `float64`.
- **Example:**

  ```go
  v, err := stability.AmplificationFixedUniformEnd(1.0)
  if err != nil {
  	fmt.Printf("error: %v\n", err)
  	return
  }
  fmt.Printf("amplification_fixed_uniform_end: %.10g\n", v)
  ```

  ```text
  amplification_fixed_uniform_end: 1.215854204
  ```
- **Method:** A closed formula from the beam-column equation.

### `AmplificationFixedUniformMid`

- **In plain words:** Tells you by how much a compression force makes the bending at mid-span of a column grow, when both ends are fixed and the sideways load is spread along the column.
- **Call:** `func AmplificationFixedUniformMid[T Float](p T) (T, error)`. `T` is `float64` or `float32`. For single precision, name the type: `stability.AmplificationFixedUniformMid[float32]`, then give the same arguments. The same section applies. All arguments have the same type.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `T` | no unit | compression force over the Euler force of the column | Finite, 0 or more, and below 4. |

- **Result:** `T`. The factor by which the bending at mid-span grows (no unit).
- **Errors:**
  - `*InvalidInputError` (`errors.Is(err, stability.ErrInvalidInput)`): `p` is below 0, is 4 or more, or is not finite. Field `Name` gives the first input that fails. Correct that input.
  - `*NotFiniteError` (`errors.Is(err, stability.ErrNotFinite)`): the result is too large for the type. Use smaller values, or use `float64`.
- **Example:**

  ```go
  v, err := stability.AmplificationFixedUniformMid(1.0)
  if err != nil {
  	fmt.Printf("error: %v\n", err)
  	return
  }
  fmt.Printf("amplification_fixed_uniform_mid: %.10g\n", v)
  ```

  ```text
  amplification_fixed_uniform_mid: 1.388010227
  ```
- **Method:** A closed formula from the beam-column equation.

### `AmplificationFixedPointLoad`

- **In plain words:** Tells you by how much a compression force makes the bending of a column grow, when both ends are fixed and one sideways load acts at mid-span.
- **Call:** `func AmplificationFixedPointLoad[T Float](p T) (T, error)`. `T` is `float64` or `float32`. For single precision, name the type: `stability.AmplificationFixedPointLoad[float32]`, then give the same arguments. The same section applies. All arguments have the same type.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `T` | no unit | compression force over the Euler force of the column | Finite, 0 or more, and below 4. |

- **Result:** `T`. The factor by which the bending grows (no unit).
- **Errors:**
  - `*InvalidInputError` (`errors.Is(err, stability.ErrInvalidInput)`): `p` is below 0, is 4 or more, or is not finite. Field `Name` gives the first input that fails. Correct that input.
  - `*NotFiniteError` (`errors.Is(err, stability.ErrNotFinite)`): the result is too large for the type. Use smaller values, or use `float64`.
- **Example:**

  ```go
  v, err := stability.AmplificationFixedPointLoad(1.0)
  if err != nil {
  	fmt.Printf("error: %v\n", err)
  	return
  }
  fmt.Printf("amplification_fixed_point_load: %.10g\n", v)
  ```

  ```text
  amplification_fixed_point_load: 1.273239545
  ```
- **Method:** A closed formula from the beam-column equation.

### `DeflectionAmplificationUniformLoad`

- **In plain words:** Tells you by how much a compression force makes the sideways deflection of a column grow, when the ends are pinned and the sideways load is spread along the column.
- **Call:** `func DeflectionAmplificationUniformLoad[T Float](p T) (T, error)`. `T` is `float64` or `float32`. For single precision, name the type: `stability.DeflectionAmplificationUniformLoad[float32]`, then give the same arguments. The same section applies. All arguments have the same type.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `T` | no unit | compression force over the Euler force of the column | Finite, 0 or more, and below 1. |

- **Result:** `T`. The factor by which the sideways deflection grows (no unit).
- **Errors:**
  - `*InvalidInputError` (`errors.Is(err, stability.ErrInvalidInput)`): `p` is below 0, is 1 or more, or is not finite. Field `Name` gives the first input that fails. Correct that input.
  - `*NotFiniteError` (`errors.Is(err, stability.ErrNotFinite)`): the result is too large for the type. Use smaller values, or use `float64`.
- **Example:**

  ```go
  v, err := stability.DeflectionAmplificationUniformLoad(0.5)
  if err != nil {
  	fmt.Printf("error: %v\n", err)
  	return
  }
  fmt.Printf("deflection_amplification_uniform_load: %.10g\n", v)
  ```

  ```text
  deflection_amplification_uniform_load: 2.003620011
  ```
- **Method:** A closed formula from the beam-column equation.

### `DeflectionAmplificationPointLoad`

- **In plain words:** Tells you by how much a compression force makes the sideways deflection of a column grow, when the ends are pinned and one sideways load acts at mid-span.
- **Call:** `func DeflectionAmplificationPointLoad[T Float](p T) (T, error)`. `T` is `float64` or `float32`. For single precision, name the type: `stability.DeflectionAmplificationPointLoad[float32]`, then give the same arguments. The same section applies. All arguments have the same type.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `T` | no unit | compression force over the Euler force of the column | Finite, 0 or more, and below 1. |

- **Result:** `T`. The factor by which the sideways deflection grows (no unit).
- **Errors:**
  - `*InvalidInputError` (`errors.Is(err, stability.ErrInvalidInput)`): `p` is below 0, is 1 or more, or is not finite. Field `Name` gives the first input that fails. Correct that input.
  - `*NotFiniteError` (`errors.Is(err, stability.ErrNotFinite)`): the result is too large for the type. Use smaller values, or use `float64`.
- **Example:**

  ```go
  v, err := stability.DeflectionAmplificationPointLoad(0.5)
  if err != nil {
  	fmt.Printf("error: %v\n", err)
  	return
  }
  fmt.Printf("deflection_amplification_point_load: %.10g\n", v)
  ```

  ```text
  deflection_amplification_point_load: 1.986287824
  ```
- **Method:** A closed formula from the beam-column equation.

### `DeflectionAmplificationFixedUniformLoad`

- **In plain words:** Tells you by how much a compression force makes the sideways deflection of a column grow, when both ends are fixed and the sideways load is spread along the column.
- **Call:** `func DeflectionAmplificationFixedUniformLoad[T Float](p T) (T, error)`. `T` is `float64` or `float32`. For single precision, name the type: `stability.DeflectionAmplificationFixedUniformLoad[float32]`, then give the same arguments. The same section applies. All arguments have the same type.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `T` | no unit | compression force over the Euler force of the column | Finite, 0 or more, and below 4. |

- **Result:** `T`. The factor by which the sideways deflection grows (no unit).
- **Errors:**
  - `*InvalidInputError` (`errors.Is(err, stability.ErrInvalidInput)`): `p` is below 0, is 4 or more, or is not finite. Field `Name` gives the first input that fails. Correct that input.
  - `*NotFiniteError` (`errors.Is(err, stability.ErrNotFinite)`): the result is too large for the type. Use smaller values, or use `float64`.
- **Example:**

  ```go
  v, err := stability.DeflectionAmplificationFixedUniformLoad(1.0)
  if err != nil {
  	fmt.Printf("error: %v\n", err)
  	return
  }
  fmt.Printf("deflection_amplification_fixed_uniform_load: %.10g\n", v)
  ```

  ```text
  deflection_amplification_fixed_uniform_load: 1.328877796
  ```
- **Method:** A closed formula from the beam-column equation.

### `DeflectionAmplificationFixedPointLoad`

- **In plain words:** Tells you by how much a compression force makes the sideways deflection of a column grow, when both ends are fixed and one sideways load acts at mid-span.
- **Call:** `func DeflectionAmplificationFixedPointLoad[T Float](p T) (T, error)`. `T` is `float64` or `float32`. For single precision, name the type: `stability.DeflectionAmplificationFixedPointLoad[float32]`, then give the same arguments. The same section applies. All arguments have the same type.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `T` | no unit | compression force over the Euler force of the column | Finite, 0 or more, and below 4. |

- **Result:** `T`. The factor by which the sideways deflection grows (no unit).
- **Errors:**
  - `*InvalidInputError` (`errors.Is(err, stability.ErrInvalidInput)`): `p` is below 0, is 4 or more, or is not finite. Field `Name` gives the first input that fails. Correct that input.
  - `*NotFiniteError` (`errors.Is(err, stability.ErrNotFinite)`): the result is too large for the type. Use smaller values, or use `float64`.
- **Example:**

  ```go
  v, err := stability.DeflectionAmplificationFixedPointLoad(1.0)
  if err != nil {
  	fmt.Printf("error: %v\n", err)
  	return
  }
  fmt.Printf("deflection_amplification_fixed_point_load: %.10g\n", v)
  ```

  ```text
  deflection_amplification_fixed_point_load: 1.328877796
  ```
- **Method:** A closed formula from the beam-column equation.

### `LtbMoment`

- **In plain words:** Tells you the bending moment at which a deep, narrow beam twists and falls sideways. You need it when a beam has no side support along its span.
- **Call:** `func LtbMoment[T Float](e, g, iy, j, cw, l, k, kw T) (T, error)`. `T` is `float64` or `float32`. For single precision, name the type: `stability.LtbMoment[float32]`, then give the same arguments. The same section applies. All arguments have the same type.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `e` | `T` | stress | elastic modulus | Finite, above 0. |
  | `g` | `T` | stress | shear modulus | Finite, above 0. |
  | `iy` | `T` | length to the power 4 | second moment of area about the weak axis | Finite, above 0. |
  | `j` | `T` | length to the power 4 | torsion constant | Finite, above 0. |
  | `cw` | `T` | length to the power 6 | warping constant | Finite, 0 or more. |
  | `l` | `T` | length | span between side supports | Finite, above 0. |
  | `k` | `T` | no unit | effective length factor for sideways bending | Finite, above 0. |
  | `kw` | `T` | no unit | effective length factor for warping | Finite, above 0. |

- **Result:** `T`. The critical moment (force times length).
- **Errors:**
  - `*InvalidInputError` (`errors.Is(err, stability.ErrInvalidInput)`): `cw` is below 0; any other input is 0 or less; an input is not finite. Field `Name` gives the first input that fails. Correct that input.
  - `*NotFiniteError` (`errors.Is(err, stability.ErrNotFinite)`): the result is too large for the type. Use smaller values, or use `float64`.
- **Example:**

  ```go
  v, err := stability.LtbMoment(200000.0, 77000.0, 1000000.0, 10000.0, 1000000000.0, 3000.0, 1.0, 1.0)
  if err != nil {
  	fmt.Printf("error: %v\n", err)
  	return
  }
  fmt.Printf("ltb_moment: %.10g N mm\n", v)
  ```

  ```text
  ltb_moment: 14730348.01 N mm
  ```
- **Method:** The elastic formula for a beam with equal end moments, with one term for twisting and one for warping.

### `LtbLength`

- **In plain words:** Tells you how long a beam may span between side supports before a given moment makes it fall sideways. It is the reverse of `ltb_moment` with both factors at 1.
- **Call:** `func LtbLength[T Float](e, g, iy, j, cw, m T) (T, error)`. `T` is `float64` or `float32`. For single precision, name the type: `stability.LtbLength[float32]`, then give the same arguments. The same section applies. All arguments have the same type.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `e` | `T` | stress | elastic modulus | Finite, above 0. |
  | `g` | `T` | stress | shear modulus | Finite, above 0. |
  | `iy` | `T` | length to the power 4 | weak axis second moment of area | Finite, above 0. |
  | `j` | `T` | length to the power 4 | torsion constant | Finite, above 0. |
  | `cw` | `T` | length to the power 6 | warping constant | Finite, 0 or more. |
  | `m` | `T` | force times length | target moment | Finite, above 0. |

- **Result:** `T`. The span (length).
- **Errors:**
  - `*InvalidInputError` (`errors.Is(err, stability.ErrInvalidInput)`): `cw` is below 0; any other input is 0 or less; an input is not finite. Field `Name` gives the first input that fails. Correct that input.
  - `*NotFiniteError` (`errors.Is(err, stability.ErrNotFinite)`): the result is too large for the type. Use smaller values, or use `float64`.
- **Example:**

  ```go
  v, err := stability.LtbLength(200000.0, 77000.0, 1000000.0, 10000.0, 1000000000.0, 10000000.0)
  if err != nil {
  	fmt.Printf("error: %v\n", err)
  	return
  }
  fmt.Printf("ltb_length: %.10g mm\n", v)
  ```

  ```text
  ltb_length: 4175.416181 mm
  ```
- **Method:** Solves the critical moment formula for the span.

### `LtbMomentMonosymmetric`

- **In plain words:** Tells you the bending moment at which a beam with unequal flanges twists and falls sideways. Use it when the section has one line of symmetry.
- **Call:** `func LtbMomentMonosymmetric[T Float](e, g, iy, j, cw, beta_x, l T) (T, error)`. `T` is `float64` or `float32`. For single precision, name the type: `stability.LtbMomentMonosymmetric[float32]`, then give the same arguments. The same section applies. All arguments have the same type.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `e` | `T` | stress | elastic modulus | Finite, above 0. |
  | `g` | `T` | stress | shear modulus | Finite, above 0. |
  | `iy` | `T` | length to the power 4 | second moment of area about the weak axis | Finite, above 0. |
  | `j` | `T` | length to the power 4 | torsion constant | Finite, above 0. |
  | `cw` | `T` | length to the power 6 | warping constant | Finite, 0 or more. |
  | `beta_x` | `T` | length | asymmetry length of the section | Finite; it may be negative. A positive value puts the larger flange in compression. |
  | `l` | `T` | length | span between side supports | Finite, above 0. |

- **Result:** `T`. The critical moment (force times length).
- **Errors:**
  - `*InvalidInputError` (`errors.Is(err, stability.ErrInvalidInput)`): `cw` is below 0; `e`, `g`, `iy`, `j` or `l` is 0 or less; an input is not finite. Field `Name` gives the first input that fails. Correct that input.
  - `*NotFiniteError` (`errors.Is(err, stability.ErrNotFinite)`): the result is too large for the type. Use smaller values, or use `float64`.
- **Example:**

  ```go
  v, err := stability.LtbMomentMonosymmetric(200000.0, 77000.0, 1000000.0, 10000.0, 1000000000.0, 50.0, 3000.0)
  if err != nil {
  	fmt.Printf("error: %v\n", err)
  	return
  }
  fmt.Printf("ltb_moment_monosymmetric: %.10g N mm\n", v)
  ```

  ```text
  ltb_moment_monosymmetric: 21200864.24 N mm
  ```
- **Method:** The elastic formula for a beam with one line of symmetry, with a term for the asymmetry of the section.

### `PlateKCompression`

- **In plain words:** Tells you the buckling coefficient of a flat rectangular plate that is pushed along its length. Use it before `plate_critical_stress`.
- **Call:** `func PlateKCompression[T Float](alpha T) ([2]T, error)`. `T` is `float64` or `float32`. For single precision, name the type: `stability.PlateKCompression[float32]`, then give the same arguments. The same section applies. All arguments have the same type.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `alpha` | `T` | no unit | length over width of the plate | Finite, above 0. Tested from 0.1 to 1000000. |

- **Result:** `[2]T`. Element 0 is the buckling coefficient `k` (no unit). Element 1 is the number of half waves `m` (no unit, as a float).
- **Errors:**
  - `*InvalidInputError` (`errors.Is(err, stability.ErrInvalidInput)`): `alpha` is not finite or is 0 or less. Field `Name` gives the first input that fails. Correct that input.
  - `*NotFiniteError` (`errors.Is(err, stability.ErrNotFinite)`): the result is too large for the type. Use smaller values, or use `float64`.
- **Example:**

  ```go
  v, err := stability.PlateKCompression(2.4)
  if err != nil {
  	fmt.Printf("error: %v\n", err)
  	return
  }
  fmt.Printf("plate_k_compression: k=%.10g m=%.10g\n", v[0], v[1])
  ```

  ```text
  plate_k_compression: k=4.134444444 m=2
  ```
- **Method:** Takes the lowest coefficient over the whole numbers of half waves, for a plate with simply supported edges.

### `PlateKBiaxial`

- **In plain words:** Tells you the buckling coefficient of a flat plate that is pushed along its length and also pushed or pulled across its width.
- **Call:** `func PlateKBiaxial[T Float](alpha, phi T) ([2]T, error)`. `T` is `float64` or `float32`. For single precision, name the type: `stability.PlateKBiaxial[float32]`, then give the same arguments. The same section applies. All arguments have the same type.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `alpha` | `T` | no unit | length over width | Finite, above 0. Tested from 0.1 to 1000000. |
  | `phi` | `T` | no unit | cross stress over length stress | Finite, at most 2. A negative value means a pull. |

- **Result:** `[2]T`. Element 0 is the buckling coefficient `k` (no unit). Element 1 is the number of half waves `m` (no unit, as a float).
- **Errors:**
  - `*InvalidInputError` (`errors.Is(err, stability.ErrInvalidInput)`): `alpha` is 0 or less; `phi` is above 2; an input is not finite. Field `Name` gives the first input that fails. Correct that input.
  - `*NotFiniteError` (`errors.Is(err, stability.ErrNotFinite)`): the result is too large for the type. Use smaller values, or use `float64`.
- **Example:**

  ```go
  v, err := stability.PlateKBiaxial(2.4, 0.5)
  if err != nil {
  	fmt.Printf("error: %v\n", err)
  	return
  }
  fmt.Printf("plate_k_biaxial: k=%.10g m=%.10g\n", v[0], v[1])
  ```

  ```text
  plate_k_biaxial: k=2.044745132 m=1
  ```
- **Method:** Takes the lowest coefficient over the whole numbers of half waves, with the cross stress added.

### `PlateCriticalStress`

- **In plain words:** Tells you the stress at which a flat plate starts to buckle, when you know its coefficient, material, thickness and width.
- **Call:** `func PlateCriticalStress[T Float](k, e, nu, t, b T) (T, error)`. `T` is `float64` or `float32`. For single precision, name the type: `stability.PlateCriticalStress[float32]`, then give the same arguments. The same section applies. All arguments have the same type.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `k` | `T` | no unit | buckling coefficient | Finite, above 0. |
  | `e` | `T` | stress | elastic modulus | Finite, above 0. |
  | `nu` | `T` | no unit | Poisson's ratio of the material, how much it gets thinner when you stretch it | Finite, above -1 and at most 0.5. |
  | `t` | `T` | length | plate thickness | Finite, above 0. |
  | `b` | `T` | length, same unit as `t` | plate width | Finite, above 0. |

- **Result:** `T`. The critical stress, in the unit of `e`.
- **Errors:**
  - `*InvalidInputError` (`errors.Is(err, stability.ErrInvalidInput)`): `k`, `e`, `t` or `b` is 0 or less; `nu` is outside its range; an input is not finite. Field `Name` gives the first input that fails. Correct that input.
  - `*NotFiniteError` (`errors.Is(err, stability.ErrNotFinite)`): the result is too large for the type. Use smaller values, or use `float64`.
- **Example:**

  ```go
  v, err := stability.PlateCriticalStress(4.0, 200000.0, 0.3, 10.0, 200.0)
  if err != nil {
  	fmt.Printf("error: %v\n", err)
  	return
  }
  fmt.Printf("plate_critical_stress: %.10g N/mm^2\n", v)
  ```

  ```text
  plate_critical_stress: 1807.619854 N/mm^2
  ```
- **Method:** The classic plate buckling formula: `k` times a stiffness term times thickness over width, squared.

### `PlateKCompressionClamped`

- **In plain words:** Tells you the buckling coefficient of a plate that is pressed on two opposite edges and clamped on its long sides, and the number of half waves.
- **Call:** `func PlateKCompressionClamped[T Float](alpha T) ([2]T, error)`. `T` is `float64` or `float32`. For single precision, name the type: `stability.PlateKCompressionClamped[float32]`, then give the same arguments. The same section applies. All arguments have the same type.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `alpha` | `T` | no unit | plate length over plate width | Finite, above 0. |

- **Result:** `[2]T`. Element 0 is the buckling coefficient `k` (no unit). Element 1 is the number of half waves `m` (no unit, as a float).
- **Errors:**
  - `*InvalidInputError` (`errors.Is(err, stability.ErrInvalidInput)`): `alpha` is 0 or less or is not finite. Field `Name` gives the first input that fails. Correct that input.
  - `*NotFiniteError` (`errors.Is(err, stability.ErrNotFinite)`): the result is too large for the type. Use smaller values, or use `float64`.
  - `*NotConvergedError` (`errors.Is(err, stability.ErrNotConverged)`): the root search ended before it found a result. Field `Steps` gives the steps made. Check the inputs; they may be extreme.
- **Example:**

  ```go
  v, err := stability.PlateKCompressionClamped(2.4)
  if err != nil {
  	fmt.Printf("error: %v\n", err)
  	return
  }
  fmt.Printf("plate_k_compression_clamped: k=%.10g m=%.10g\n", v[0], v[1])
  ```

  ```text
  plate_k_compression_clamped: k=7.055214638 m=4
  ```
- **Method:** Solves the buckling equation of the clamped plate for each half-wave count and takes the lowest coefficient.

### `PlateKCompressionFreeEdge`

- **In plain words:** Tells you the buckling coefficient of a plate that is pressed on two opposite edges, held on one long side and free on the other.
- **Call:** `func PlateKCompressionFreeEdge[T Float](alpha, nu T) (T, error)`. `T` is `float64` or `float32`. For single precision, name the type: `stability.PlateKCompressionFreeEdge[float32]`, then give the same arguments. The same section applies. All arguments have the same type.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `alpha` | `T` | no unit | plate length over plate width | Finite, above 0. |
  | `nu` | `T` | no unit | Poisson's ratio | Finite, 0 or more and at most 0.5. |

- **Result:** `T`. The buckling coefficient `k` (no unit).
- **Errors:**
  - `*InvalidInputError` (`errors.Is(err, stability.ErrInvalidInput)`): `alpha` is 0 or less; `nu` is outside 0 to 0.5; an input is not finite. Field `Name` gives the first input that fails. Correct that input.
  - `*NotFiniteError` (`errors.Is(err, stability.ErrNotFinite)`): the result is too large for the type. Use smaller values, or use `float64`.
  - `*NotConvergedError` (`errors.Is(err, stability.ErrNotConverged)`): the root search ended before it found a result. Field `Steps` gives the steps made. Check the inputs; they may be extreme.
- **Example:**

  ```go
  v, err := stability.PlateKCompressionFreeEdge(2.4, 0.3)
  if err != nil {
  	fmt.Printf("error: %v\n", err)
  	return
  }
  fmt.Printf("plate_k_compression_free_edge: %.10g\n", v)
  ```

  ```text
  plate_k_compression_free_edge: 0.5938289385
  ```
- **Method:** Finds the lowest root of the buckling equation of the plate with one free edge.

### `TorsionalLoad`

- **In plain words:** Tells you the force at which a thin open section, such as an angle or a channel, starts to twist along its length.
- **Call:** `func TorsionalLoad[T Float](e, g, j, cw, l_z, r0 T) (T, error)`. `T` is `float64` or `float32`. For single precision, name the type: `stability.TorsionalLoad[float32]`, then give the same arguments. The same section applies. All arguments have the same type.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `e` | `T` | stress | elastic modulus | Finite, above 0. |
  | `g` | `T` | stress | shear modulus | Finite, above 0. |
  | `j` | `T` | length to the power 4 | torsion constant | Finite, above 0. |
  | `cw` | `T` | length to the power 6 | warping constant | Finite, 0 or more. |
  | `l_z` | `T` | length | effective length for twisting | Finite, above 0. |
  | `r0` | `T` | length | polar radius of gyration about the shear centre | Finite, above 0. |

- **Result:** `T`. The force at which twisting starts.
- **Errors:**
  - `*InvalidInputError` (`errors.Is(err, stability.ErrInvalidInput)`): `cw` is below 0; any other input is 0 or less; an input is not finite. Field `Name` gives the first input that fails. Correct that input.
  - `*NotFiniteError` (`errors.Is(err, stability.ErrNotFinite)`): the result is too large for the type. Use smaller values, or use `float64`.
- **Example:**

  ```go
  v, err := stability.TorsionalLoad(200000.0, 77000.0, 10000.0, 1000000000.0, 3000.0, 100.0)
  if err != nil {
  	fmt.Printf("error: %v\n", err)
  	return
  }
  fmt.Printf("torsional_load: %.10g N\n", v)
  ```

  ```text
  torsional_load: 98932.45422 N
  ```
- **Method:** Adds the twist stiffness of the section and its warping stiffness, then divides by the polar radius squared.

### `FlexuralTorsionalSymmetric`

- **In plain words:** Tells you the buckling force of a column that bends and twists together, when the section has one line of symmetry.
- **Call:** `func FlexuralTorsionalSymmetric[T Float](py, pz, h T) (T, error)`. `T` is `float64` or `float32`. For single precision, name the type: `stability.FlexuralTorsionalSymmetric[float32]`, then give the same arguments. The same section applies. All arguments have the same type.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `py` | `T` | force | Euler force for bending | Finite, above 0. |
  | `pz` | `T` | force | force for pure twisting | Finite, above 0. |
  | `h` | `T` | no unit | shape factor | Above 0 and at most 1. |

- **Result:** `T`. The smaller force at which bending and twisting buckle together.
- **Errors:**
  - `*InvalidInputError` (`errors.Is(err, stability.ErrInvalidInput)`): `py`, `pz` or `h` is 0 or less; `h` is above 1; an input is not finite. Field `Name` gives the first input that fails. Correct that input.
  - `*NotFiniteError` (`errors.Is(err, stability.ErrNotFinite)`): the result is too large for the type. Use smaller values, or use `float64`.
- **Example:**

  ```go
  v, err := stability.FlexuralTorsionalSymmetric(1000.0, 800.0, 0.8)
  if err != nil {
  	fmt.Printf("error: %v\n", err)
  	return
  }
  fmt.Printf("flexural_torsional_symmetric: %.10g N\n", v)
  ```

  ```text
  flexural_torsional_symmetric: 609.6117968 N
  ```
- **Method:** Solves a quadratic equation and takes the smaller root.

### `FlexuralTorsionalLoad`

- **In plain words:** Tells you the buckling force of a column that bends and twists together, when the section has no line of symmetry.
- **Call:** `func FlexuralTorsionalLoad[T Float](px, py, pz, x0, y0, r0 T) (T, error)`. `T` is `float64` or `float32`. For single precision, name the type: `stability.FlexuralTorsionalLoad[float32]`, then give the same arguments. The same section applies. All arguments have the same type.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `px` | `T` | force | Euler force about the first axis | Finite, above 0. |
  | `py` | `T` | force | Euler force about the second axis | Finite, above 0. |
  | `pz` | `T` | force | force for pure twisting | Finite, above 0. |
  | `x0` | `T` | length | shear centre offset in the first direction | Finite; it may be negative. |
  | `y0` | `T` | length | shear centre offset in the second direction | Finite; it may be negative. |
  | `r0` | `T` | length | polar radius about the shear centre | Finite, above 0. Its square must be above `x0` squared plus `y0` squared. |

- **Result:** `T`. The smallest force at which bending and twisting buckle together.
- **Errors:**
  - `*InvalidInputError` (`errors.Is(err, stability.ErrInvalidInput)`): A force or `r0` is 0 or less; an offset is not finite. Field `Name` gives the first input that fails. Correct that input.
  - `*NotFiniteError` (`errors.Is(err, stability.ErrNotFinite)`): the result is too large for the type. Use smaller values, or use `float64`.
  - `*NotConvergedError` (`errors.Is(err, stability.ErrNotConverged)`): the root search ended before it found a result. Field `Steps` gives the steps made. Check the inputs; they may be extreme.
- **Example:**

  ```go
  v, err := stability.FlexuralTorsionalLoad(1000.0, 900.0, 800.0, 10.0, 5.0, 100.0)
  if err != nil {
  	fmt.Printf("error: %v\n", err)
  	return
  }
  fmt.Printf("flexural_torsional_load: %.10g N\n", v)
  ```

  ```text
  flexural_torsional_load: 764.4207776 N
  ```
- **Method:** Finds the lowest root of the coupled cubic equation by a root search.

## Errors

Every function returns an `error` as its last value. The error is `nil` when the call worked. There are three kinds:

| Kind | Test with `errors.Is` | Type for `errors.As` | Fields | Text |
|---|---|---|---|---|
| Invalid input | `stability.ErrInvalidInput` | `*stability.InvalidInputError` | `Name` (input name), `Reason` | `invalid input {name}: {reason}` |
| Result not finite | `stability.ErrNotFinite` | `*stability.NotFiniteError` | none | `the result is not finite in the type` |
| Search failed | `stability.ErrNotConverged` | `*stability.NotConvergedError` | `Steps` (`uint32`) | `no convergence after {steps} steps` |

- Invalid input means a value that is not finite, or outside the limits of the function. The error names the first input that fails.
- Not finite means the result is too large for the type.
- Search failed means a root search ended before it found a result.
- Both checks also work for an error that your code wraps.

## Number types

- Every function takes `float64` or `float32`, and named types with these underlying types. The type set is `stability.Float`.
- All arguments of one call have the same type. Go infers `float64` from constants such as `200e9`. Name the type, as in `stability.EulerLoad[float32]`, to choose single precision.
- A function returns `(T, error)`. A pair function returns `([2]T, error)`.
- `stability.Version` is the version of the Rust crate that this package follows.
- A Go result can differ from the Rust result in the last bits.

## Accuracy

The library checks its results against an independent reference. The reference is mpmath, a Python library that works with 60 digits. For many rows, numpy and scipy give a second check.

- The [validation report](https://github.com/ricemath/ricemath-stability/blob/main/docs/validation-report.json) records 656 rows for `float64` (double precision) and 655 rows for `float32` (single precision).
- Of these rows, 72 and 76 check that the function gives an error for bad input.
- Each row has its own bound: the result may differ from the reference by `k * eps * scale`. Here `eps` is the smallest step between two numbers of the type, and `scale` is the size of the expected result.
- The largest error is 4709 times `eps * scale` for `float64` (function `secant_max_stress`) and 4991 times `eps * scale` for `float32` (function `secant_max_stress`).
- Near a critical load, a small change of an input can change the result a lot. The error then grows.
- The report is evidence for the tested cases. It is not a promise for every input.
- The Go tests hold every result inside the bound of its row. A Go result can differ from the Rust result in the last bits, because Go `math` does not use the same routines as Rust.

The batch functions are in the Rust library only.

Not in this language: euler_load_batch, euler_stress_batch, euler_slenderness_batch, batch_kernel, batch_force_scalar

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-stability/blob/main/CHANGELOG.md).

### Unreleased

- A Go package in `go/` has every function, for `float64` and `float32`. Build it from a checkout, as the Install section shows. `go get` does not work yet.
- New plain-language pages explain each function, its inputs, its result and when it gives an error.

### 0.1.1 (Rust, 2026-12-08)

- The Rust crate `ricemath-stability` 0.1.1 has the same functions as 0.1.0. The Go package follows the version of the crate.

### 0.1.0 (Rust, 2026-12-08)

- First release of the Rust crate that the Go package ports. It has the functions for Euler columns, offset loads, yield-based column stress, frame effective length, twisting, beam sideways buckling, plate buckling and beam-columns.

## Help

To report a fault or to ask a question, open an issue on the [issues page](https://github.com/ricemath/ricemath-stability/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-stability/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-stability/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Technical notes

For maintainers of the Go package.

- Package comments in `go/` give the argument order, the domains and the error details of each function. The pure Go port follows the steps of the Rust code.
- `float32` calls compute the transcendental operations in `float64` and then round to `float32`. A product that feeds a sum is written `T(x*y) + z`. The conversion rounds the product, so no architecture fuses it into an FMA (fused multiply-add).
- The optional package `ricemath.com/stability/cgo` (package name `stabilitycgo`) gives the Rust results through the C library. It has the 21 functions that the C header declares, with `F32` variants. Build the static library first: `cargo build --release -p ricemath-stability-capi`. It needs cgo and a C compiler. With `CGO_ENABLED=0` only the package documentation is built.
- Tests replay the case files of the repository for both precisions. They check result bounds, error kinds and input names. `tools/gate.sh` runs `go build`, `go vet`, `gofumpt`, `goimports`, `staticcheck`, `golangci-lint`, `go test -race` and cross builds for the targets in the Install section.
- `TestModuleReadmeExamples` in `go/docs_test.go` extracts each example of this page, runs it and compares its output with the block that follows it.
- More detail: [docs/go.md](https://github.com/ricemath/ricemath-stability/blob/main/docs/go.md).
