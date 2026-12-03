// Package beamscgo calls the Rust beam library through its C API. It requires
// cgo, a C compiler and target/release/libricemath_beams_capi.a; build that
// library with cargo build --release -p ricemath-beams-capi first.
// It covers the 17 C beam kinds, loaded beams, reaction/shear/moment influence
// lines, moving loads, search and continuous span ends and responses, in both
// precisions. Beam values implement the pure Go Beam interface. Functions use
// float64; names ending in F32 use float32. Continuous beams have at most 16 spans.
// FixedPartialUniform, ProppedPartialUniform, OverhangBothUniform,
// OverhangBothPoint, InfluenceDeflection, InfluenceSlope and ContinuousExtremes
// have no C entry point and remain in the pure Go package only.
// The pure Go package beams is the default: it needs neither cgo nor Rust.
package beamscgo
