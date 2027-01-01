//! Closed-form beam analysis for `f32` and `f64`: shear force, bending moment, slope and
//! deflection of Euler-Bernoulli beams with a constant stiffness `E I`, for standard supports
//! and loads.
//!
//! The crate has no units: give lengths, forces, `e` (the modulus of elasticity) and `i` (the
//! second moment of area) in one consistent unit system. The sign rules are the same in every
//! function (`PLAN.md`, S1 to S7):
//!
//! - `x` is measured from the left end of the beam.
//! - A positive force and a positive distributed load act downward. A positive couple acts
//!   clockwise.
//! - A support force is positive upward.
//! - A positive bending moment is a sagging moment (tension at the bottom). The shear force is
//!   `V = dM/dx`. At a point force the shear is the value on the right side.
//! - A positive deflection is upward, so a downward load on a simple span gives a negative
//!   deflection. The slope is the derivative of the deflection.
//!
//! Standard load cases, superposition, influence lines, moving loads and continuous beams
//! are available through the modules and crate root. Use [`search_extremes`] for bounded
//! extreme-value searches, or [`ClosedFormExtremes`] where a closed form is available.
//!
//! # How the parts fit together
//!
//! - Make a beam with a type that matches the supports and the load, such as [`SimplePoint`],
//!   [`CantileverUniform`], [`FixedPoint`], [`ProppedUniform`] or [`OverhangPoint`]. For several
//!   loads, use [`LoadedBeam`].
//! - Read it with [`Beam::length`], [`Beam::reactions`] and [`Beam::at`]. Get the peaks with
//!   [`ClosedFormExtremes::extremes`] when the type has it, and with [`search_extremes`] when not.
//! - For one unit force that moves along a simple span, use [`influence_moment`] and the other
//!   [influence line](https://en.wikipedia.org/wiki/Influence_line) functions. For a train of axles, use
//!   [`moving_max_moment`].
//! - For a beam over three or more supports, use [`continuous_span_ends`] and [`continuous_at`].
//!
//! The model is [Euler-Bernoulli beam theory](https://en.wikipedia.org/wiki/Euler%E2%80%93Bernoulli_beam_theory).
//!
//! The crate is `no_std` without the default feature `std`. It allocates nothing. The square
//! root goes through `libm`, so results are the same bits on every platform.
//! The `_f32` forms take `f32`. The `_ratio` forms take integers and exact ratios ([`ExactNumber`]).
//!
//! ```
//! use ricemath_beams::{Beam, ClosedFormExtremes, SimpleUniform};
//! // A span of 6 m with 10 kN/m; E = 210e6 kN/m2, I = 8.0e-5 m4.
//! let beam = SimpleUniform::new(6.0_f64, 10.0).unwrap();
//! let r = beam.reactions().unwrap();
//! assert_eq!((r.force_a, r.force_b), (30.0, 30.0));
//! let ext = beam.extremes(210.0e6, 8.0e-5).unwrap();
//! assert_eq!((ext.moment.value, ext.moment.x), (45.0, 3.0)); // w L^2 / 8 at the middle
//! assert!((ext.deflection.value + 0.010044642857142857).abs() < 1e-15); // 10 mm downward
//! ```
//! Given root exports, this example constructs a loaded span and searches its extremes.
//! ```
//! use ricemath_beams::{SimpleTriangular, SimpleCouple, CantileverPoint,
//!     CantileverEndCouple, CantileverTriangular, FixedPoint, ProppedUniform,
//!     OverhangPoint, LoadedBeam, Load, Supports, influence_moment,
//!     moving_max_moment, continuous_span_ends, search_extremes};
//! let loads = [Load::Point { a: 3.0, p: 10.0 }];
//! let beam = LoadedBeam::new(6.0_f64, Supports::SimpleSimple, &loads).unwrap();
//! let extremes = search_extremes(&beam, 210.0e6, 8.0e-5, &[]).unwrap();
//! assert_eq!(extremes.moment.value, 15.0);
//! assert_eq!(extremes.moment.x, 3.0);
//! assert!(extremes.deflection.value < 0.0);
//! ```
#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]
#![cfg_attr(feature = "simd", deny(unsafe_code))]
#![cfg_attr(not(feature = "std"), no_std)]

#[cfg(feature = "simd")]
#[cfg_attr(
    any(target_arch = "x86_64", target_arch = "aarch64"),
    expect(
        unsafe_code,
        reason = "SIMD kernels: std::arch intrinsics, scalar kernels are the reference"
    )
)]
mod simd;

mod float;
mod input;
mod number;
mod numeric_slope;
mod singularity;
mod types;

pub mod batch;
pub mod cantilever;
pub mod cantilever_couple;
pub mod cantilever_distributed;
pub mod continuous;
pub mod fixed;
pub mod influence;
pub mod moving;
pub mod overhang;
pub mod propped;
pub mod search;
pub mod simple;
pub mod simple_distributed;
pub mod simple_moments;
pub mod stiffness;
pub mod superposition;
pub mod uncertain;
pub mod whole_task;

pub use float::Float;
pub use input::Error;
pub use number::{ExactNumber, Fraction};
pub use types::{
    Beam, ClosedFormExtremes, Extreme, Extremes, Load, MovingMoment, Reactions, Response, SpanEnds,
    SpanLoad, Supports,
};

pub use batch::{
    BatchError, batch_kernel, influence_moment_batch, influence_reaction_a_batch,
    influence_reaction_b_batch, influence_shear_batch,
};
pub use cantilever::{CantileverPoint, CantileverUniform};
pub use cantilever_couple::CantileverEndCouple;
pub use cantilever_distributed::{CantileverPartialUniform, CantileverTriangular};
pub use continuous::{continuous_at, continuous_span_ends};
pub use fixed::{FixedPoint, FixedUniform};
pub use influence::{
    influence_moment, influence_reaction_a, influence_reaction_b, influence_shear,
};
pub use moving::{moving_max_moment, moving_max_moment_at};
pub use overhang::{OverhangPoint, OverhangUniform};
pub use propped::{ProppedPoint, ProppedUniform};
pub use search::search_extremes;
pub use simple::{SimplePoint, SimpleUniform};
pub use simple_distributed::{SimplePartialUniform, SimpleTriangular};
pub use simple_moments::{SimpleCouple, SimpleEndMoments};
pub use superposition::LoadedBeam;

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_ne!(super::VERSION, "");
    }
}
