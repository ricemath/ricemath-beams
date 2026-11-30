//! A simply supported span with a partial uniform load, and with a triangular load.
//!
//! Status: planned. Row `SIMPLE-PARTIAL-UNIFORM-AND-TRIANGULAR` writes this module, its test file
//! `tests/simple_distributed.rs`, and sets `status: implemented` in the spec files named below. Nothing
//! else is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the load case, the input
//! rules, the fixture argument order and the routes):
//!
//! ```text
//! pub struct SimplePartialUniform<T> { /* private fields: span, a1, a2, w */ }
//! impl<T: Float> SimplePartialUniform<T> { pub fn new(span: T, a1: T, a2: T, w: T) -> Result<Self, Error> }
//! impl<T: Float> Beam<T> for SimplePartialUniform<T>
//! pub struct SimpleTriangular<T> { /* private fields: span, w */ }
//! impl<T: Float> SimpleTriangular<T> { pub fn new(span: T, w: T) -> Result<Self, Error> }
//! impl<T: Float> Beam<T> for SimpleTriangular<T>
//! impl<T: Float> ClosedFormExtremes<T> for SimpleTriangular<T>
//! ```
//!
//! | Item | Spec | Checked form (`tools/oracle/formulas.py`) | Extreme values |
//! |---|---|---|---|
//! | `SimplePartialUniform` | `spec/simple_partial_uniform.yaml` | `simple_partial_uniform_react`, `simple_partial_uniform_at` | `search_extremes` (no closed form in 0.1) |
//! | `SimpleTriangular` | `spec/simple_triangular.yaml` | `simple_triangular_react`, `simple_triangular_at`, `simple_triangular_ext` | closed form |
//!
//! Each type has private fields and derives `Clone, Copy, Debug, PartialEq`. Each constructor
//! checks its inputs first, in the order of its arguments, with the helpers of `crate::input`
//! (input rules I1 to I7 of `PLAN.md`). `at` calls `crate::input::check_at` first. Each formula
//! mirrors the operations of its checked form in `tools/oracle/formulas.py` (`fac_force` and
//! `fac_moment` there are `Factors::from_force` and `Factors::from_moment` of `crate::types`;
//! `M.sqrt` is `Float::sqrt`; `M.num(3)` is `T::from_f64(3.0)`), allocates nothing, and returns
//! through `Factors::response` or `.checked()`, so that a result that is not finite gives
//! `Error::NoValue`. `src/simple.rs` is the model.
