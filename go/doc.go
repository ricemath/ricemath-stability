// Package stability calculates elastic stability mechanics for structural
// members: column buckling loads, secant and Johnson-Rankine column stresses,
// effective-length alignment factors, lateral-torsional buckling, plate
// buckling, torsional buckling and beam-column amplification.
//
// The package is a port of the Rust crate ricemath-stability. It is pure Go
// and uses the standard library only. It does not call Rust or C. Results
// describe elastic mechanics, without design-code strength factors.
//
// # Units
//
// Use one consistent unit system, for example newtons and millimeters.
// Angles are in radians.
//
// # Types
//
// All functions accept float32 and float64, and named types with those
// underlying types, through the type set [Float]. Every argument in a call has
// the same type. Functions return (T, error). The coefficient and mode pairs
// return ([2]T, error). Use a result only when the error is nil. [Version] is
// the version of the Rust crate that this package ports.
//
// # Errors
//
// Errors are values. Use [errors.Is] with [ErrInvalidInput], [ErrNotFinite]
// and [ErrNotConverged] to find the kind of an error. Use [errors.As] to get
// an [*InvalidInputError], a [*NotFiniteError] or a [*NotConvergedError].
//
// # Examples
//
// See the examples in example_test.go, for example [EulerLoad] and
// [SecantMaxStress]. The file docs/go.md of the repository holds the full
// function table.
package stability
