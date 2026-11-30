//! A cantilever (fixed at `x = 0`, free at `x = length`) with a point force at any position, and
//! with a full uniform load.
//!
//! Status: planned. Row `CANTILEVER-POINT-AND-UNIFORM` writes this module, its test file
//! `tests/cantilever.rs`, and sets `status: implemented` in the spec files named below. Nothing
//! else is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the load case, the input
//! rules, the fixture argument order and the routes):
//!
//! ```text
//! pub struct CantileverPoint<T> { /* private fields: length, a, p */ }
//! impl<T: Float> CantileverPoint<T> { pub fn new(length: T, a: T, p: T) -> Result<Self, Error> }
//! impl<T: Float> Beam<T> for CantileverPoint<T>
//! impl<T: Float> ClosedFormExtremes<T> for CantileverPoint<T>
//! pub struct CantileverUniform<T> { /* private fields: length, w */ }
//! impl<T: Float> CantileverUniform<T> { pub fn new(length: T, w: T) -> Result<Self, Error> }
//! impl<T: Float> Beam<T> for CantileverUniform<T>
//! impl<T: Float> ClosedFormExtremes<T> for CantileverUniform<T>
//! ```
//!
//! | Item | Spec | Checked form (`tools/oracle/formulas.py`) | Extreme values |
//! |---|---|---|---|
//! | `CantileverPoint` | `spec/cantilever_point.yaml` | `cantilever_point_react`, `cantilever_point_at`, `cantilever_point_ext` | closed form |
//! | `CantileverUniform` | `spec/cantilever_uniform.yaml` | `cantilever_uniform_react`, `cantilever_uniform_at`, `cantilever_uniform_ext` | closed form |
//!
//! Each type has private fields and derives `Clone, Copy, Debug, PartialEq`. Each constructor
//! checks its inputs first, in the order of its arguments, with the helpers of `crate::input`
//! (input rules I1 to I7 of `PLAN.md`). `at` calls `crate::input::check_at` first. Each formula
//! mirrors the operations of its checked form in `tools/oracle/formulas.py` (`fac_force` and
//! `fac_moment` there are `Factors::from_force` and `Factors::from_moment` of `crate::types`;
//! `M.sqrt` is `Float::sqrt`; `M.num(3)` is `T::from_f64(3.0)`), allocates nothing, and returns
//! through `Factors::response` or `.checked()`, so that a result that is not finite gives
//! `Error::NoValue`. `src/simple.rs` is the model.
