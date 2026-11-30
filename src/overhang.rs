//! A span with one overhang (supports at `x = 0` and `x = span`, free end at `x = span +
//! overhang`) with a point force at the free end, and with a uniform load on the full length.
//!
//! Status: planned. Row `OVERHANG-POINT-AND-UNIFORM` writes this module, its test file
//! `tests/overhang.rs`, and sets `status: implemented` in the spec files named below. Nothing
//! else is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the load case, the input
//! rules, the fixture argument order and the routes):
//!
//! ```text
//! pub struct OverhangPoint<T> { /* private fields: span, overhang, p */ }
//! impl<T: Float> OverhangPoint<T> { pub fn new(span: T, overhang: T, p: T) -> Result<Self, Error> }
//! impl<T: Float> Beam<T> for OverhangPoint<T>
//! impl<T: Float> ClosedFormExtremes<T> for OverhangPoint<T>
//! pub struct OverhangUniform<T> { /* private fields: span, overhang, w */ }
//! impl<T: Float> OverhangUniform<T> { pub fn new(span: T, overhang: T, w: T) -> Result<Self, Error> }
//! impl<T: Float> Beam<T> for OverhangUniform<T>
//! ```
//!
//! | Item | Spec | Checked form (`tools/oracle/formulas.py`) | Extreme values |
//! |---|---|---|---|
//! | `OverhangPoint` | `spec/overhang_point.yaml` | `overhang_point_react`, `overhang_point_at`, `overhang_point_ext` | closed form |
//! | `OverhangUniform` | `spec/overhang_uniform.yaml` | `overhang_uniform_react`, `overhang_uniform_at` | `search_extremes` (no closed form in 0.1) |
//!
//! Each type has private fields and derives `Clone, Copy, Debug, PartialEq`. Each constructor
//! checks its inputs first, in the order of its arguments, with the helpers of `crate::input`
//! (input rules I1 to I7 of `PLAN.md`). `at` calls `crate::input::check_at` first. Each formula
//! mirrors the operations of its checked form in `tools/oracle/formulas.py` (`fac_force` and
//! `fac_moment` there are `Factors::from_force` and `Factors::from_moment` of `crate::types`;
//! `M.sqrt` is `Float::sqrt`; `M.num(3)` is `T::from_f64(3.0)`), allocates nothing, and returns
//! through `Factors::response` or `.checked()`, so that a result that is not finite gives
//! `Error::NoValue`. `src/simple.rs` is the model.
