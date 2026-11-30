//! The bounded search for the largest moment and the largest deflection of any beam type.
//!
//! Status: planned. Row `EXTREME-VALUES-SEARCH` writes this module, its test file
//! `tests/search.rs`, and sets `status: implemented` in the spec files named below. Nothing
//! else is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the load case, the input
//! rules, the fixture argument order and the routes):
//!
//! ```text
//! pub fn search_extremes<T: Float, B: Beam<T>>(beam: &B, e: T, i: T, couples: &[T]) -> Result<Extremes<T>, Error>
//! ```
//!
//! | Function | Spec |
//! |---|---|
//! | `search_extremes` | `spec/search_extremes.yaml` |
//!
//! The search is design point B8 of `PLAN.md`; the checked form is `search_extremes` in
//! `tools/oracle/formulas.py` (the constants `SEARCH_PANELS = 64` and `SEARCH_STEPS = 200`). It
//! checks `e` and `i` first, then each couple position (finite and inside the beam; error name
//! `"couples"`). It calls `beam.at` at 65 panel ends, bisects each panel where the shear or the
//! slope changes its sign, and adds the two sides of each couple position. The number of calls of
//! `beam.at` has a fixed upper limit, and the function allocates nothing. A beam type with a
//! closed form gives the same extreme values through `ClosedFormExtremes`; the search is for the
//! types that have none (`SimplePartialUniform`, `SimpleCouple`, `SimpleEndMoments`,
//! `ProppedPoint`, `OverhangUniform`, `LoadedBeam`).
