// Copyright (c) 2026 Kevin J. Rice
//! Moving loads: ctypes `moving_max_moment*` of `pyrmathbeams._functions` over the crate module
//! `moving`.

use crate::values::{Scalar, record, twin};
use pyo3::prelude::*;
use ricemath_beams::{self as rb, MovingMoment};

/// The C argument names of `rm_beams_moving_max_moment_at`, for the error position.
const AT: &[&str] = &[
    "span",
    "section",
    "axles",
    "axle_count",
    "spacings",
    "spacing_count",
];
/// The C argument names of `rm_beams_moving_max_moment`, for the error position.
const MAX: &[&str] = &["span", "axles", "axle_count", "spacings", "spacing_count"];

/// The `pyrmathbeams.MovingMoment` record of a result.
fn moving<T: Scalar>(py: Python<'_>, m: &MovingMoment<T>) -> PyResult<Py<PyAny>> {
    record(py, "MovingMoment", &[m.value, m.section, m.front])
}

twin! {
    moving_max_moment_at moving_max_moment_at_f32
        [span: T, section: T, axles: slice, spacings: slice] AT
        => rb::moving_max_moment_at::<T>(span, section, &axles, &spacings), moving;
    moving_max_moment moving_max_moment_f32 [span: T, axles: slice, spacings: slice] MAX
        => rb::moving_max_moment::<T>(span, &axles, &spacings), moving;
}
