// Package beams provides Euler-Bernoulli beam analysis, porting the Rust crate
// ricemath-beams in this repository. It has no units: give lengths, forces,
// e (the modulus of elasticity), and i (the second moment of area) in one
// consistent unit system.
package beams

// Version is the version of the Rust crate ported by this module.
const Version = "0.1.0"

// Float admits both supported floating-point precisions and their named types.
type Float interface{ ~float32 | ~float64 }
