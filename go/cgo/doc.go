// Package stabilitycgo calls the Rust stability code itself through the C library of capi/.
//
// It needs cgo, a C compiler and the static library target/release/libricemath_stability_capi.a, built first with
// "cargo build --release -p ricemath-stability-capi". Without cgo only this file is built and the package is empty.
//
// It is for tests in a clone of this repository. Build the C library first ("cargo build --release" of the capi crate, as tools/gate.sh does).
// Then run "go test -tags ricemath_capi ./cgo/..." in go/. It does not work from the module cache.
//
// Every function has the name and signature of package stability for float64, and the suffix F32 for float32.
// A status of the C library maps to the error types of package stability; each call has its own error record.
//
// It covers the 21 Rust functions that the C header declares: EulerLoad, EulerStress, EulerSlenderness, SecantMaxStress,
// SecantYieldStress, JohnsonTransition, JohnsonStress, RankineStress, KBraced, KSway, TorsionalLoad,
// FlexuralTorsionalSymmetric, FlexuralTorsionalLoad, LtbMoment, LtbLength, PlateKCompression, PlateKBiaxial,
// PlateCriticalStress, AmplificationUniformLoad, AmplificationPointLoad and AmplificationEndMoments.
// The other 19 functions have no C function and exist only in package stability: EulerLoadFoundation, SteppedColumnFactor,
// SecantMaxStressUnequal, SecantYieldStressUnequal, TangentModulus, TangentModulusStress, GForKBraced, GForKSway,
// Functions, LtbMomentMonosymmetric, PlateKCompressionClamped, PlateKCompressionFreeEdge, AmplificationFixedUniformEnd,
// AmplificationFixedUniformMid, AmplificationFixedPointLoad and the four DeflectionAmplification functions.
//
// The pure Go package stability is the default choice: it needs no C compiler and cross-compiles.
package stabilitycgo
