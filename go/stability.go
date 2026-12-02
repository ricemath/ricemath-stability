// Package stability provides elastic stability mechanics for structural members.
// It ports the Rust crate ricemath-stability in this repository. Inputs use one
// consistent unit system (for example newtons and millimetres); angles use radians.
// Results describe elastic mechanics, without design-code strength factors.
package stability

// Version is the version of the Rust crate ported by this package.
const Version = "0.1.0"

// Float accepts the two floating-point precisions and their named types.
type Float interface {
	~float32 | ~float64
}
