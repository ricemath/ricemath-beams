package beams

// Version is the version of the Rust crate ported by this module.
const Version = "0.1.1"

// Float admits both supported floating-point precisions and their named types.
type Float interface{ ~float32 | ~float64 }
