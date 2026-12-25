# Go library

`go/` is a pure Go port of every public function of the Rust crate. Results describe mechanics, not design strengths. The package uses
only the Go standard library and does not call Rust or C.

## Status

| Part | Content | Status |
|---|---|---|
| 1 | Module, floating-point helpers, errors and fixtures | Done |
| 2 | Euler columns and foundation and stepped columns | Done |
| 3 | Secant formulas, including unequal end eccentricities | Done |
| 4 | Johnson, Rankine and tangent modulus | Done |
| 5 | Alignment factors, inverse factors and stability functions | Done |
| 6 | Lateral-torsional buckling and beam-column amplification | Done |
| 7 | Plate and torsional buckling; complete API coverage | Done |
| 8 | This document, checked examples and README link | Done |
| 9 | cgo package | Done |

## Use

Use Go 1.24 or newer. The module path is `ricemath.com/stability`; its package name is `stability`. Install it from the module proxy:

```sh
go get ricemath.com/stability@latest
```

The file [`go/README.md`](../go/README.md) is the README of the module.

Import `stability "ricemath.com/stability"` in your program.

## cgo package

The optional package `ricemath.com/stability/cgo` (package name `stabilitycgo`) gives the Rust results through
the C library. It wraps all 21 calculation functions currently declared in the C header, with `float64` signatures and `F32` variants
for `float32`. Functions without a C entry point remain available in the pure Go package; the cgo package comment lists them.
Errors use the types of package `stability`, and each call owns its error detail record, including concurrent calls.

Build the static library from the repository root before building or testing the cgo package:

```sh
cargo build --release -p ricemath-stability-capi
```

Then import `stabilitycgo "ricemath.com/stability/cgo"` and call, for example,
`stabilitycgo.EulerLoad(200e9, 8e-6, 4.0)`. This requires cgo and a C compiler. With `CGO_ENABLED=0`, only the package documentation is
built; calculation functions are unavailable. The configured link flags target the repository's static archive and Linux system libraries.

One benchmark run on an 11th Gen Intel(R) Core(TM) i7-11850H @ 2.50GHz, using the first good fixture row for each function:

```sh
cd go && go test -run '^$' -bench . -benchtime 1x ./cgo/
```

| Benchmark | ns/op |
|---|---:|
| `BenchmarkEulerLoadGo` | 840.0 |
| `BenchmarkEulerLoadCgo` | 9119 |
| `BenchmarkPlateKCompressionGo` | 530.0 |
| `BenchmarkPlateKCompressionCgo` | 5694 |

These single-iteration measurements include startup effects and are not steady-state performance estimates. Choose pure Go by default
for portability, cross compilation and avoiding C call overhead. Choose cgo when the exact Rust results are needed. Fixture agreement
tests check both precisions against the oracle bounds; equal bits are reported separately because pure Go math can round differently.

## API

All 40 functions accept `float32` and `float64`, including named types with those underlying types, through the type set `Float`
(`~float32 | ~float64`). Every argument in a call has the same type. Select it explicitly, for example
`stability.EulerLoad[float32](200e9, 8e-6, 4)`, or let Go infer `float64` from floating-point constants. Functions return `(T, error)`,
except the coefficient and mode pairs, which return `([2]T, error)`. Use results only when the error is nil.

Use one consistent unit system; angles are in radians. In the table, F is force, L is length and 1 means dimensionless. Stress and
moduli have units F/L²; second moments and torsion constants have units L⁴, and warping constants L⁶. Section properties and effective
lengths are caller inputs. The module comments in [`go/`](../go/) give argument order, domains and error details.

| Rust function | Go function | Result units |
|---|---|---|
| `euler_load` | `EulerLoad` | F |
| `euler_stress` | `EulerStress` | F/L² |
| `euler_slenderness` | `EulerSlenderness` | 1 |
| `euler_load_foundation` | `EulerLoadFoundation` | [F, 1] (load, half-wave count) |
| `stepped_column_factor` | `SteppedColumnFactor` | 1 (multiplier of supplied segment forces) |
| `secant_max_stress` | `SecantMaxStress` | F/L² |
| `secant_yield_stress` | `SecantYieldStress` | F/L² |
| `secant_max_stress_unequal` | `SecantMaxStressUnequal` | F/L² |
| `secant_yield_stress_unequal` | `SecantYieldStressUnequal` | F/L² |
| `johnson_transition` | `JohnsonTransition` | 1 |
| `johnson_stress` | `JohnsonStress` | F/L² |
| `rankine_stress` | `RankineStress` | F/L² |
| `tangent_modulus` | `TangentModulus` | F/L² |
| `tangent_modulus_stress` | `TangentModulusStress` | F/L² |
| `k_braced` | `KBraced` | 1 |
| `k_sway` | `KSway` | 1 |
| `g_for_k_braced` | `GForKBraced` | 1 |
| `g_for_k_sway` | `GForKSway` | 1 |
| `stability_functions` | `Functions` | [1, 1] (s, s c) |
| `ltb_moment` | `LtbMoment` | F·L |
| `ltb_length` | `LtbLength` | L |
| `ltb_moment_monosymmetric` | `LtbMomentMonosymmetric` | F·L |
| `plate_k_compression` | `PlateKCompression` | [1, 1] (k, half-wave count) |
| `plate_k_biaxial` | `PlateKBiaxial` | [1, 1] (k, half-wave count) |
| `plate_critical_stress` | `PlateCriticalStress` | F/L² |
| `plate_k_compression_clamped` | `PlateKCompressionClamped` | [1, 1] (k, half-wave count) |
| `plate_k_compression_free_edge` | `PlateKCompressionFreeEdge` | 1 |
| `torsional_load` | `TorsionalLoad` | F |
| `flexural_torsional_symmetric` | `FlexuralTorsionalSymmetric` | F |
| `flexural_torsional_load` | `FlexuralTorsionalLoad` | F |
| `amplification_uniform_load` | `AmplificationUniformLoad` | 1 |
| `amplification_point_load` | `AmplificationPointLoad` | 1 |
| `amplification_end_moments` | `AmplificationEndMoments` | 1 |
| `amplification_fixed_uniform_end` | `AmplificationFixedUniformEnd` | 1 |
| `amplification_fixed_uniform_mid` | `AmplificationFixedUniformMid` | 1 |
| `amplification_fixed_point_load` | `AmplificationFixedPointLoad` | 1 |
| `deflection_amplification_uniform_load` | `DeflectionAmplificationUniformLoad` | 1 |
| `deflection_amplification_point_load` | `DeflectionAmplificationPointLoad` | 1 |
| `deflection_amplification_fixed_uniform_load` | `DeflectionAmplificationFixedUniformLoad` | 1 |
| `deflection_amplification_fixed_point_load` | `DeflectionAmplificationFixedPointLoad` | 1 |

| Rust type, constant or error variant | Go name |
|---|---|
| `Float` | `Float` |
| `f32`, `f64` | `float32`, `float64` |
| `VERSION` | `Version` |
| `Error` | Standard `error` interface |
| `Error::InvalidInput { name, reason }` | `*InvalidInputError { Name, Reason }`, `ErrInvalidInput` |
| `Error::NotFinite` | `*NotFiniteError`, `ErrNotFinite` |
| `Error::NotConverged { steps }` | `*NotConvergedError { Steps }`, `ErrNotConverged` |

## Errors

Use `errors.Is` with the three sentinels `stability.ErrInvalidInput`, `stability.ErrNotFinite` and `stability.ErrNotConverged` to check
the kind. Use `errors.As` to obtain `*stability.InvalidInputError` (fields `Name`, `Reason`), `*stability.NotFiniteError` (no fields),
or `*stability.NotConvergedError` (field `Steps`, a `uint32`). Both checks also work through wrapped errors.

Invalid input includes nonfinite values and values outside the function's domain. The input error identifies the first failing check. A
nonfinite computed result returns `ErrNotFinite`; a failed root search returns `ErrNotConverged`. The concrete error types preserve the
Rust `Display` texts:

| Error | Text |
|---|---|
| Invalid input | `invalid input {name}: {reason}` |
| Nonfinite result | `the result is not finite in the type` |
| Failed search | `no convergence after {steps} steps` |

## Results and bits

The Go functions take the steps of the Rust code. Go's `math` transcendental functions do not use the Rust `libm` algorithms, and the Go
port computes the `float32` transcendental operations in `float64` before rounding back to `float32`. A Go result can differ from Rust
in the last bits: results are not bit-identical. The Go tests hold every replayed result within each fixture row's tolerance, using the
same bounds as the Rust tests: `|y - o| <= k * eps * scale`. The independent route X check also includes the stored difference between X
and O. Bounds and precision are recorded in each file.

Products that feed a sum are written `T(x*y) + z`. The explicit conversion rounds the product to the selected type, so no architecture
fuses the operations into an FMA (fused multiply-add).

## Tests

Tests replay `tests/fixtures/cases.tsv` and `cases_f32.tsv`, plus both the `.tsv` and `_f32.tsv` files under `tests/data/` for
`foundation`, `stepped_column`, `secant_unequal`, `tangent_modulus`, `alignment_inverse`, `ltb_mono`, `beamcolumn_fixed`,
`beamcolumn_deflection`, `plate_clamped` and `plate_free`. They check both precisions, result bounds, error kinds and input names, with
additional property and input-domain tests. Fixtures come from the oracle generators; Go tests do not regenerate them.

Run the project gate from the repository root with `tools/gate.sh`. Its Go steps run these commands from `go/` (format checks run from
the root):

```sh
go build ./...
go vet ./...
gofumpt -l go                 # from the repository root; prints nothing
goimports -l go              # from the repository root; prints nothing
staticcheck ./...
golangci-lint run ./...       # uses go/.golangci.yml from this directory
CGO_ENABLED=1 go test -race -count=1 ./...
CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  CGO_ENABLED=0 GOOS=${pair%/*} GOARCH=${pair#*/} go build ./...
done
CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...
```

The last target checks big-endian builds. Cross builds compile the library; they do not run target executables. The gate skips optional
lint tools when unavailable. Without a C compiler it runs tests without the race detector, with `CGO_ENABLED=0`. No third-party Go
module is needed.

## Example

[`go/example_test.go`](../go/example_test.go) has five examples checked by `go test`: Euler load, secant maximum stress, braced K,
uniform-load amplification and errors. Each uses the first corresponding good row of `cases.tsv`, or its first error row for the error
example. Numeric results use 10 significant digits.

The marked Euler example uses N and m. Run this code inside a function with the `fmt` and `stability` imports:

```go
// Use N and m: E is in N/m², I in m⁴, and effective length in m.
load, err := stability.EulerLoad(200e9, 8e-6, 4.0)
if err != nil {
	fmt.Printf("error: %v\n", err)
	return
}
fmt.Printf("euler_load: %.10g N\n", load)
```

The marked error example also imports `errors`:

```go
_, err := stability.EulerLoad(0.0, 1.0, 1.0)
fmt.Printf("invalid input: %t\n", errors.Is(err, stability.ErrInvalidInput))
var input *stability.InvalidInputError
if errors.As(err, &input) {
	fmt.Printf("argument: %s\n", input.Name)
	fmt.Printf("error: %s\n", input)
}
```

Combined output: `TestDocsGoHoldsTheExample` checks their code and output against this document; `TestDocsGoNamesEveryFunction` checks
the 40 function names against the API map.

<!-- expected output of go/example_test.go -->
```text
euler_load: 986960.4401 N
invalid input: true
argument: e
error: invalid input e: must be finite and greater than 0
```

## Uncertainty

The [guide on numbers with an uncertainty](https://github.com/ricemath/ricemath-stability/blob/main/docs/guide/numbers-with-an-uncertainty.md) shows the plain call and the uncertain call side by side. The plain call does not change.

Plain calls do not change. `stability.EulerLoad` and every other plain function keep their signatures, return types, error messages and
result bits. The uncertain forms are separate functions with a `U` or a `Propagate` suffix, so a program that never calls them is not
affected.

Each function has two uncertain forms. The `U` form takes one `Measured` value for each input, in the plain argument order, and returns
the value, the standard deviation and an optional warning. The `Propagate` form takes slices of values and standard deviations and an
optional correlation matrix, and also returns the gradient. The value of an uncertain call has the bits of the plain result. Functions
with two outputs return one result for each output; an output that has no single slope near a formula change is marked with `Err` and
holds NaN, and the call fails only when no output is available.

The plain call and the uncertain call side by side:

```go
// Plain call: the value only.
plain, _ := stability.EulerLoad(200e9, 8e-6, 4.0)
// Uncertain call: E has a standard deviation of 1 %; I and the length are exact.
e, _ := stability.NewMeasured(200e9, 2e9)
r, err := stability.EulerLoadU(e, stability.Exact(8e-6), stability.Exact(4.0))
if err != nil {
	fmt.Printf("error: %v\n", err)
	return
}
fmt.Printf("plain: %.10g N\n", plain)
fmt.Printf("uncertain: %.10g N, std_dev %.10g N\n", r.Value, r.StdDev)
```

The code is `ExampleEulerLoadU` in `go/uncertain_example_test.go`; it prints:

```console
plain: 986960.4401 N
uncertain: 986960.4401 N, std_dev 9869.604401 N
```

The scope of the uncertain forms is listed in [`uncertainty-scope.md`](uncertainty-scope.md). The Go tests replay
`tests/data/uncertain_reference.tsv` through every `Propagate` form and check that no function of that list is missing.
