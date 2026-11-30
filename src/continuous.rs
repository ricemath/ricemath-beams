//! A continuous beam of N spans on simple supports by the three-moment equation, with a uniform
//! load and one point force in each span.
//!
//! Status: planned. Row `CONTINUOUS-BEAM-THREE-MOMENT` writes this module, its test file
//! `tests/continuous.rs`, and sets `status: implemented` in the spec files named below. Nothing
//! else is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the load case, the input
//! rules, the fixture argument order and the routes):
//!
//! ```text
//! pub fn continuous_span_ends<T: Float, const N: usize>(spans: &[SpanLoad<T>; N]) -> Result<[SpanEnds<T>; N], Error>
//! pub fn continuous_at<T: Float, const N: usize>(spans: &[SpanLoad<T>; N], span: usize, x: T, e: T, i: T) -> Result<Response<T>, Error>
//! ```
//!
//! | Function | Spec |
//! |---|---|
//! | `continuous_span_ends` | `spec/continuous_span_ends.yaml` |
//! | `continuous_at` | `spec/continuous_at.yaml` |
//!
//! `SpanLoad` and `SpanEnds` are in `crate::types` (re-exported at the crate root).
//! `continuous_span_ends` checks each span first (a bad span gives `Error::InvalidInput` with the
//! name `"spans"`; `N = 0` also), then solves the three-moment equation in place with the Thomas
//! algorithm in arrays of the length `N` (design point B9 of `PLAN.md`; the checked form is
//! `continuous_ends` in `tools/oracle/formulas.py`). `continuous_at` checks the spans, then the
//! span index (`"span"`), then `x`, `e` and `i` with the length of that span, and returns the sum
//! of the three results of `SimpleUniform`, `SimplePoint` and `SimpleEndMoments` on that span.
//! The general stiffness method is release 0.2.
