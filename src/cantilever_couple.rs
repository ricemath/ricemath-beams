//! A cantilever (fixed at `x = 0`, free at `x = length`) with a couple at the free end.
//!
//! Status: planned. Row `CANTILEVER-END-COUPLE` writes this module, its test file
//! `tests/cantilever_couple.rs`, and sets `status: implemented` in the spec files named below. Nothing
//! else is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the load case, the input
//! rules, the fixture argument order and the routes):
//!
//! ```text
//! pub struct CantileverEndCouple<T> { /* private fields: length, m */ }
//! impl<T: Float> CantileverEndCouple<T> { pub fn new(length: T, m: T) -> Result<Self, Error> }
//! impl<T: Float> Beam<T> for CantileverEndCouple<T>
//! impl<T: Float> ClosedFormExtremes<T> for CantileverEndCouple<T>
//! ```
//!
//! | Item | Spec | Checked form (`tools/oracle/formulas.py`) | Extreme values |
//! |---|---|---|---|
//! | `CantileverEndCouple` | `spec/cantilever_end_couple.yaml` | `cantilever_end_couple_react`, `cantilever_end_couple_at`, `cantilever_end_couple_ext` | closed form |
//!
//! Each type has private fields and derives `Clone, Copy, Debug, PartialEq`. Each constructor
//! checks its inputs first, in the order of its arguments, with the helpers of `crate::input`
//! (input rules I1 to I7 of `PLAN.md`). `at` calls `crate::input::check_at` first. Each formula
//! mirrors the operations of its checked form in `tools/oracle/formulas.py` (`fac_force` and
//! `fac_moment` there are `Factors::from_force` and `Factors::from_moment` of `crate::types`;
//! `M.sqrt` is `Float::sqrt`; `M.num(3)` is `T::from_f64(3.0)`), allocates nothing, and returns
//! through `Factors::response` or `.checked()`, so that a result that is not finite gives
//! `Error::NoValue`. `src/simple.rs` is the model.
