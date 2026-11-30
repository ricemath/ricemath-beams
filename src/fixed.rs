//! A span that is fixed at each end, with a point force at any position, and with a full uniform
//! load.
//!
//! Status: planned. Row `FIXED-FIXED-POINT-AND-UNIFORM` writes this module, its test file
//! `tests/fixed.rs`, and sets `status: implemented` in the spec files named below. Nothing
//! else is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the load case, the input
//! rules, the fixture argument order and the routes):
//!
//! ```text
//! pub struct FixedPoint<T> { /* private fields: span, a, p */ }
//! impl<T: Float> FixedPoint<T> { pub fn new(span: T, a: T, p: T) -> Result<Self, Error> }
//! impl<T: Float> Beam<T> for FixedPoint<T>
//! impl<T: Float> ClosedFormExtremes<T> for FixedPoint<T>
//! pub struct FixedUniform<T> { /* private fields: span, w */ }
//! impl<T: Float> FixedUniform<T> { pub fn new(span: T, w: T) -> Result<Self, Error> }
//! impl<T: Float> Beam<T> for FixedUniform<T>
//! impl<T: Float> ClosedFormExtremes<T> for FixedUniform<T>
//! ```
//!
//! | Item | Spec | Checked form (`tools/oracle/formulas.py`) | Extreme values |
//! |---|---|---|---|
//! | `FixedPoint` | `spec/fixed_point.yaml` | `fixed_point_react`, `fixed_point_at`, `fixed_point_ext` | closed form |
//! | `FixedUniform` | `spec/fixed_uniform.yaml` | `fixed_uniform_react`, `fixed_uniform_at`, `fixed_uniform_ext` | closed form |
//!
//! Each type has private fields and derives `Clone, Copy, Debug, PartialEq`. Each constructor
//! checks its inputs first, in the order of its arguments, with the helpers of `crate::input`
//! (input rules I1 to I7 of `PLAN.md`). `at` calls `crate::input::check_at` first. Each formula
//! mirrors the operations of its checked form in `tools/oracle/formulas.py` (`fac_force` and
//! `fac_moment` there are `Factors::from_force` and `Factors::from_moment` of `crate::types`;
//! `M.sqrt` is `Float::sqrt`; `M.num(3)` is `T::from_f64(3.0)`), allocates nothing, and returns
//! through `Factors::response` or `.checked()`, so that a result that is not finite gives
//! `Error::NoValue`. `src/simple.rs` is the model.
