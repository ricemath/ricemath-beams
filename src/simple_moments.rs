//! A simply supported span with an applied couple at any position, and with end moments.
//!
//! Status: planned. Row `SIMPLE-COUPLE-AND-END-MOMENTS` writes this module, its test file
//! `tests/simple_moments.rs`, and sets `status: implemented` in the spec files named below. Nothing
//! else is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the load case, the input
//! rules, the fixture argument order and the routes):
//!
//! ```text
//! pub struct SimpleCouple<T> { /* private fields: span, a, m */ }
//! impl<T: Float> SimpleCouple<T> { pub fn new(span: T, a: T, m: T) -> Result<Self, Error> }
//! impl<T: Float> Beam<T> for SimpleCouple<T>
//! pub struct SimpleEndMoments<T> { /* private fields: span, ma, mb */ }
//! impl<T: Float> SimpleEndMoments<T> { pub fn new(span: T, ma: T, mb: T) -> Result<Self, Error> }
//! impl<T: Float> Beam<T> for SimpleEndMoments<T>
//! ```
//!
//! | Item | Spec | Checked form (`tools/oracle/formulas.py`) | Extreme values |
//! |---|---|---|---|
//! | `SimpleCouple` | `spec/simple_couple.yaml` | `simple_couple_react`, `simple_couple_at` | `search_extremes` (no closed form in 0.1) |
//! | `SimpleEndMoments` | `spec/simple_end_moments.yaml` | `simple_end_moments_react`, `simple_end_moments_at` | `search_extremes` (no closed form in 0.1) |
//!
//! Each type has private fields and derives `Clone, Copy, Debug, PartialEq`. Each constructor
//! checks its inputs first, in the order of its arguments, with the helpers of `crate::input`
//! (input rules I1 to I7 of `PLAN.md`). `at` calls `crate::input::check_at` first. Each formula
//! mirrors the operations of its checked form in `tools/oracle/formulas.py` (`fac_force` and
//! `fac_moment` there are `Factors::from_force` and `Factors::from_moment` of `crate::types`;
//! `M.sqrt` is `Float::sqrt`; `M.num(3)` is `T::from_f64(3.0)`), allocates nothing, and returns
//! through `Factors::response` or `.checked()`, so that a result that is not finite gives
//! `Error::NoValue`. `src/simple.rs` is the model.
