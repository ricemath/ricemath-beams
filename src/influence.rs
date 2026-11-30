//! Influence lines of a simply supported span: the two reactions, the shear at a section and the
//! moment at a section, as functions of the position of a unit force.
//!
//! Status: planned. Row `INFLUENCE-LINES` writes this module, its test file
//! `tests/influence.rs`, and sets `status: implemented` in the spec files named below. Nothing
//! else is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the load case, the input
//! rules, the fixture argument order and the routes):
//!
//! ```text
//! pub fn influence_reaction_a<T: Float>(span: T, load_x: T) -> Result<T, Error>
//! pub fn influence_reaction_b<T: Float>(span: T, load_x: T) -> Result<T, Error>
//! pub fn influence_shear<T: Float>(span: T, section: T, load_x: T) -> Result<T, Error>
//! pub fn influence_moment<T: Float>(span: T, section: T, load_x: T) -> Result<T, Error>
//! ```
//!
//! | Function | Spec |
//! |---|---|
//! | `influence_reaction_a` | `spec/influence_reaction_a.yaml` |
//! | `influence_reaction_b` | `spec/influence_reaction_b.yaml` |
//! | `influence_shear` | `spec/influence_shear.yaml` |
//! | `influence_moment` | `spec/influence_moment.yaml` |
//!
//! Each function checks its inputs first, in the order of its arguments, with the helpers of
//! `crate::input` (input rules I2 and I3 of `PLAN.md`; the error names are `"span"`, `"section"`
//! and `"load_x"`), computes the formula of its spec, and returns `crate::input::value(v)`. The
//! value at `load_x = section` follows sign rule S4: the force at the section counts, so the
//! shear is the value on the right side.
