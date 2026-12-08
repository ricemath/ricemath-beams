// Copyright (c) 2026 Kevin J. Rice
//! Influence ordinates: ctypes `influence_*` of `pyrmathbeams._functions` over the crate module
//! `influence`.

use crate::values::{float, twin};
use pyo3::prelude::*;
use ricemath_beams as rb;

/// The C argument names of the two-argument functions, for the error position.
const TWO: &[&str] = &["span", "load_x", "out"];
/// The C argument names of the three-argument functions, for the error position.
const THREE: &[&str] = &["span", "section", "load_x", "out"];

twin! {
    influence_reaction_a influence_reaction_a_f32 [span: T, load_x: T] TWO
        => rb::influence_reaction_a::<T>(span, load_x), float;
    influence_reaction_b influence_reaction_b_f32 [span: T, load_x: T] TWO
        => rb::influence_reaction_b::<T>(span, load_x), float;
    influence_shear influence_shear_f32 [span: T, section: T, load_x: T] THREE
        => rb::influence_shear::<T>(span, section, load_x), float;
    influence_moment influence_moment_f32 [span: T, section: T, load_x: T] THREE
        => rb::influence_moment::<T>(span, section, load_x), float;
}
