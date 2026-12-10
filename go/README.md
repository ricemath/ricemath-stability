# stability

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/stability.svg)](https://pkg.go.dev/ricemath.com/stability)

This package calculates elastic stability mechanics for structural members: Euler columns, secant formulas, Johnson and Rankine stress, alignment factors, lateral-torsional buckling, plate and torsional buckling, and beam-column amplification. It is a port of the Rust crate of this repository.

## Install

```sh
go get ricemath.com/stability@latest
```

Use the Go version of the `go` line of [go.mod](go.mod). The package needs no cgo and no other module.

## Example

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

## Functions

| Function or type | Use |
|---|---|
| `EulerLoad`, `EulerStress`, `EulerSlenderness` | Euler column load, stress and slenderness. |
| `EulerLoadFoundation` | Euler load of a column on an elastic foundation. |
| `SteppedColumnFactor` | Load multiplier of a stepped column. |
| `SecantMaxStress`, `SecantYieldStress` | Secant formula for an eccentric column. |
| `SecantMaxStressUnequal`, `SecantYieldStressUnequal` | Secant formula with unequal end eccentricities. |
| `JohnsonTransition`, `JohnsonStress` | Johnson parabola. |
| `RankineStress` | Rankine-Gordon stress. |
| `TangentModulus`, `TangentModulusStress` | Tangent modulus stress. |
| `KBraced`, `KSway`, `GForKBraced`, `GForKSway` | Alignment factors and their inverses. |
| `Functions` | Stability functions of a beam-column. |
| `LtbMoment`, `LtbLength`, `LtbMomentMonosymmetric` | Lateral-torsional buckling. |
| `PlateKCompression`, `PlateKBiaxial`, `PlateCriticalStress`, `PlateKCompressionClamped`, `PlateKCompressionFreeEdge` | Plate buckling. |
| `TorsionalLoad`, `FlexuralTorsionalSymmetric`, `FlexuralTorsionalLoad` | Torsional and flexural-torsional buckling. |
| `AmplificationUniformLoad`, `AmplificationPointLoad`, `AmplificationEndMoments`, `AmplificationFixedUniformEnd`, `AmplificationFixedUniformMid`, `AmplificationFixedPointLoad` | Moment amplification. |
| `DeflectionAmplificationUniformLoad`, `DeflectionAmplificationPointLoad`, `DeflectionAmplificationFixedUniformLoad`, `DeflectionAmplificationFixedPointLoad` | Deflection amplification. |
| `Float` | Type set `~float32 \| ~float64`. |
| `Version` | Version of the Rust crate that this package ports. |

## Errors

Functions return an `error`. Use `errors.Is` with `ErrInvalidInput`, `ErrNotFinite` or `ErrNotConverged` to find the kind. Use `errors.As` to get `*InvalidInputError` (fields `Name`, `Reason`), `*NotFiniteError` or `*NotConvergedError` (field `Steps`).

## Accuracy

A Go result can differ from the Rust result in the last bits. Go `math` functions do not use the Rust `libm` algorithms. The tests hold every result within the tolerance of its fixture row.

## Versions

Each release is the git tag `go/vX.Y.Z`. The version is the version of the Rust crate. Version v0 makes no stability promise. See [CHANGELOG.md](CHANGELOG.md).

## Documentation

- https://pkg.go.dev/ricemath.com/stability
- https://github.com/ricemath/ricemath-stability/blob/HEAD/docs/go.md

## Licence

MIT OR Apache-2.0. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
