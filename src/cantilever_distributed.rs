//! A cantilever (fixed at `x = 0`, free at `x = length`) with a partial uniform load, and with a
//! triangular load.
//!
//! Status: planned. Row `CANTILEVER-PARTIAL-UNIFORM-AND-TRIANGULAR` writes this module, its test file
//! `tests/cantilever_distributed.rs`, and sets `status: implemented` in the spec files named below. Nothing
//! else is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the load case, the input
//! rules, the fixture argument order and the routes):
//!
//! ```text
//! pub struct CantileverPartialUniform<T> { /* private fields: length, a1, a2, w */ }
//! impl<T: Float> CantileverPartialUniform<T> { pub fn new(length: T, a1: T, a2: T, w: T) -> Result<Self, Error> }
//! impl<T: Float> Beam<T> for CantileverPartialUniform<T>
//! impl<T: Float> ClosedFormExtremes<T> for CantileverPartialUniform<T>
//! pub struct CantileverTriangular<T> { /* private fields: length, w */ }
//! impl<T: Float> CantileverTriangular<T> { pub fn new(length: T, w: T) -> Result<Self, Error> }
//! impl<T: Float> Beam<T> for CantileverTriangular<T>
//! impl<T: Float> ClosedFormExtremes<T> for CantileverTriangular<T>
//! ```
//!
//! | Item | Spec | Checked form (`tools/oracle/formulas.py`) | Extreme values |
//! |---|---|---|---|
//! | `CantileverPartialUniform` | `spec/cantilever_partial_uniform.yaml` | `cantilever_partial_uniform_react`, `cantilever_partial_uniform_at`, `cantilever_partial_uniform_ext` | closed form |
//! | `CantileverTriangular` | `spec/cantilever_triangular.yaml` | `cantilever_triangular_react`, `cantilever_triangular_at`, `cantilever_triangular_ext` | closed form |
//!
//! Each type has private fields and derives `Clone, Copy, Debug, PartialEq`. Each constructor
//! checks its inputs first, in the order of its arguments, with the helpers of `crate::input`
//! (input rules I1 to I7 of `PLAN.md`). `at` calls `crate::input::check_at` first. Each formula
//! mirrors the operations of its checked form in `tools/oracle/formulas.py` (`fac_force` and
//! `fac_moment` there are `Factors::from_force` and `Factors::from_moment` of `crate::types`;
//! `M.sqrt` is `Float::sqrt`; `M.num(3)` is `T::from_f64(3.0)`), allocates nothing, and returns
//! through `Factors::response` or `.checked()`, so that a result that is not finite gives
//! `Error::NoValue`. `src/simple.rs` is the model.
