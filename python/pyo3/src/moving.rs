// Copyright (c) 2026 Kevin J. Rice
//! Moving loads: ctypes `moving_max_moment*` of `pyrmbeams._functions` over the crate module
//! `moving`.

use crate::core_error_at;
use crate::values::{Scalar, floats, record, twin};
use pyo3::prelude::*;
use ricemath_beams::MovingMoment;

/// The C argument names of `rm_beams_moving_max_moment_at`, for the error position.
const AT: &[&str] = &[
    "span",
    "section",
    "axles",
    "axle_count",
    "spacings",
    "spacing_count",
    "out",
];
/// The C argument names of `rm_beams_moving_max_moment`, for the error position.
const MAX: &[&str] = &[
    "span",
    "axles",
    "axle_count",
    "spacings",
    "spacing_count",
    "out",
];

/// The `pyrmbeams.MovingMoment` record of a result.
fn moving<T: Scalar>(py: Python<'_>, m: &MovingMoment<T>) -> PyResult<Py<PyAny>> {
    Ok(record(py, "MovingMoment", &[m.value, m.section, m.front])?.unbind())
}

/// Largest moment at one section, without the GIL.
fn max_at<T: Scalar>(
    py: Python<'_>,
    span: T,
    section: T,
    axles: &Bound<'_, PyAny>,
    spacings: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let axles = floats::<T>(axles)?;
    let spacings = floats::<T>(spacings)?;
    let result =
        py.detach(|| ricemath_beams::moving_max_moment_at(span, section, &axles, &spacings));
    moving(py, &result.map_err(|e| core_error_at(py, &e, AT))?)
}

/// Absolute largest moment of the span, without the GIL.
fn max<T: Scalar>(
    py: Python<'_>,
    span: T,
    axles: &Bound<'_, PyAny>,
    spacings: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let axles = floats::<T>(axles)?;
    let spacings = floats::<T>(spacings)?;
    let result = py.detach(|| ricemath_beams::moving_max_moment(span, &axles, &spacings));
    moving(py, &result.map_err(|e| core_error_at(py, &e, MAX))?)
}

twin!(
    "Evaluate `moving_max_moment_at`; raise `BeamsError` on failure.",
    moving_max_moment_at,
    moving_max_moment_at_f32,
    max_at,
    (span: T, section: T, axles: obj, spacings: obj)
);
twin!(
    "Evaluate `moving_max_moment`; raise `BeamsError` on failure.",
    moving_max_moment,
    moving_max_moment_f32,
    max,
    (span: T, axles: obj, spacings: obj)
);

/// Add the functions of this group to the module.
pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(moving_max_moment_at, m)?)?;
    m.add_function(wrap_pyfunction!(moving_max_moment_at_f32, m)?)?;
    m.add_function(wrap_pyfunction!(moving_max_moment, m)?)?;
    m.add_function(wrap_pyfunction!(moving_max_moment_f32, m)?)?;
    Ok(())
}
