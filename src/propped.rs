//! A propped cantilever (fixed at `x = 0`, simple support at `x = span`) with a point force at
//! any position, and with a full uniform load.
//!
//! Status: planned. Row `PROPPED-POINT-AND-UNIFORM` writes this module, its test file
//! `tests/propped.rs`, and sets `status: implemented` in the spec files named below. Nothing
//! else is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the load case, the input
//! rules, the fixture argument order and the routes):
//!
//! ```text
//! pub struct ProppedPoint<T> { /* private fields: span, a, p */ }
//! impl<T: Float> ProppedPoint<T> { pub fn new(span: T, a: T, p: T) -> Result<Self, Error> }
//! impl<T: Float> Beam<T> for ProppedPoint<T>
//! pub struct ProppedUniform<T> { /* private fields: span, w */ }
//! impl<T: Float> ProppedUniform<T> { pub fn new(span: T, w: T) -> Result<Self, Error> }
//! impl<T: Float> Beam<T> for ProppedUniform<T>
//! impl<T: Float> ClosedFormExtremes<T> for ProppedUniform<T>
//! ```
//!
//! | Item | Spec | Checked form (`tools/oracle/formulas.py`) | Extreme values |
//! |---|---|---|---|
//! | `ProppedPoint` | `spec/propped_point.yaml` | `propped_point_react`, `propped_point_at` | `search_extremes` (no closed form in 0.1) |
//! | `ProppedUniform` | `spec/propped_uniform.yaml` | `propped_uniform_react`, `propped_uniform_at`, `propped_uniform_ext` | closed form |
//!
//! Each type has private fields and derives `Clone, Copy, Debug, PartialEq`. Each constructor
//! checks its inputs first, in the order of its arguments, with the helpers of `crate::input`
//! (input rules I1 to I7 of `PLAN.md`). `at` calls `crate::input::check_at` first. Each formula
//! mirrors the operations of its checked form in `tools/oracle/formulas.py` (`fac_force` and
//! `fac_moment` there are `Factors::from_force` and `Factors::from_moment` of `crate::types`;
//! `M.sqrt` is `Float::sqrt`; `M.num(3)` is `T::from_f64(3.0)`), allocates nothing, and returns
//! through `Factors::response` or `.checked()`, so that a result that is not finite gives
//! `Error::NoValue`. `src/simple.rs` is the model.
