package stability

// Version is the version of the Rust crate ported by this package.
const Version = "0.1.1"

// Float accepts the two floating-point precisions and their named types.
type Float interface {
	~float32 | ~float64
}
