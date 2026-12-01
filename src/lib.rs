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
//! This crate is at its start: `PLAN.md` in the repository lists the rows that build it.
//! Today the module [`simple`] is written: [`SimplePoint`] and [`SimpleUniform`], with the
//! traits [`Beam`] and [`ClosedFormExtremes`]. Each other module holds the description of the
//! items that a row writes.
//!
//! The crate is `no_std` without the default feature `std`. It allocates nothing. The square
//! root goes through `libm`, so results are the same bits on every platform.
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
#![cfg_attr(not(feature = "std"), no_std)]

mod float;
mod input;
mod singularity;
mod types;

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
pub mod superposition;

pub use float::Float;
pub use input::Error;
pub use types::{
    Beam, ClosedFormExtremes, Extreme, Extremes, Load, MovingMoment, Reactions, Response, SpanEnds,
    SpanLoad, Supports,
};

// Root-level re-exports of the beam types and functions. A function row adds nothing here: the
// report row of release 0.1 adds the re-exports of the items that the other rows wrote.
pub use simple::{SimplePoint, SimpleUniform};

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert!(!super::VERSION.is_empty());
    }
}
