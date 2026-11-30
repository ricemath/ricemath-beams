//! Moving loads on a simply supported span: the largest moment at a given section and the
//! absolute largest moment of the span, for a train of axle loads.
//!
//! Status: planned. Row `MOVING-LOADS` writes this module, its test file
//! `tests/moving.rs`, and sets `status: implemented` in the spec files named below. Nothing
//! else is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the load case, the input
//! rules, the fixture argument order and the routes):
//!
//! ```text
//! pub fn moving_max_moment_at<T: Float>(span: T, section: T, axles: &[T], spacings: &[T]) -> Result<MovingMoment<T>, Error>
//! pub fn moving_max_moment<T: Float>(span: T, axles: &[T], spacings: &[T]) -> Result<MovingMoment<T>, Error>
//! ```
//!
//! | Function | Spec |
//! |---|---|
//! | `moving_max_moment_at` | `spec/moving_max_moment_at.yaml` |
//! | `moving_max_moment` | `spec/moving_max_moment.yaml` |
//!
//! Axle 0 is the front axle, at the position `front`. Axle `k` is at `front` minus the sum of the
//! first `k` spacings. An axle outside the span carries no load. The functions check their inputs
//! in this order: `span`, `section`, the axle loads (at least one; each finite and at least 0;
//! error name `"axles"`), the length of `spacings` (`axles.len() - 1`; `Error::LengthMismatch`
//! with the name `"spacings"`), the spacings (each finite and greater than 0; error name
//! `"spacings"`). They allocate nothing: every sum is a loop over the two slices. Each function
//! mirrors the candidate rule of its checked form in `tools/oracle/formulas.py`
//! (`moving_at_candidates`, `moving_abs_candidates`, `_best`) and uses
//! `crate::influence::influence_moment` for the moment of one axle. A tie of two fronts gives the
//! smaller front.
