//! The superposition engine: a caller slice of loads on one span with a named support pair,
//! evaluated with singularity functions.
//!
//! Status: planned. Two rows write this module. Row `SUPERPOSITION-ENGINE-SIMPLE-SPAN` writes
//! the type `LoadedBeam` for a span with a simple support at each end, its test file
//! `tests/superposition.rs`, and sets `status: implemented` in `spec/loaded_beam.yaml`. Then row
//! `SUPERPOSITION-OTHER-SUPPORT-PAIRS` adds the constructor `new` with a support pair, its test
//! file `tests/superposition_supports.rs`, and sets `status: implemented` in
//! `spec/loaded_beam_supports.yaml`. Nothing else is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the input rules, the
//! fixture argument order and the routes):
//!
//! ```text
//! pub struct LoadedBeam<'a, T> { /* private fields */ }
//! impl<'a, T: Float> LoadedBeam<'a, T> {
//!     // row SUPERPOSITION-ENGINE-SIMPLE-SPAN
//!     pub fn simple(length: T, loads: &'a [Load<T>]) -> Result<Self, Error>
//!     // row SUPERPOSITION-OTHER-SUPPORT-PAIRS
//!     pub fn new(length: T, supports: Supports, loads: &'a [Load<T>]) -> Result<Self, Error>
//! }
//! impl<T: Float> Beam<T> for LoadedBeam<'_, T>
//! ```
//!
//! | Item | Spec | Checked form (`tools/oracle/formulas.py`) |
//! |---|---|---|
//! | `LoadedBeam::simple` | `spec/loaded_beam.yaml` | `load_terms`, `_start` (sup = 0), `engine_react`, `engine_at` |
//! | `LoadedBeam::new` | `spec/loaded_beam_supports.yaml` | `_start` (sup = 1, 2, 3), `engine_react`, `engine_at` |
//!
//! `Load` and `Supports` are in `crate::types` (re-exported at the crate root). The constructor
//! checks `length` first (error name `"length"`), then each load: every number that the load
//! uses is finite, each position is inside the beam, and a distributed load has `a2 > a1`. A
//! bad load gives `Error::InvalidInput` with the name `"loads"`. An empty slice is valid and
//! gives 0 in every field.
//!
//! Design point B7 of `PLAN.md`: each load gives four singularity terms at `x` (its part of the
//! shear, the moment, `E I` slope and `E I` deflection of a beam that is free at the left end);
//! `crate::singularity::bracket` is the helper `<x - a>^n`. The sums of the terms at
//! `x = length` and the support conditions give the reaction of the left support, the moment at
//! the left support and the start slope. The engine divides by `e` and by `i` at the end
//! (`value / e / i`); it does not form the product `e * i`. The engine allocates nothing: every
//! sum is a loop over the slice. A result that is not finite gives `Error::NoValue`.
//!
//! The engine has no closed form for its extreme values: use `crate::search::search_extremes`
//! with the positions of the `Load::Couple` loads.
