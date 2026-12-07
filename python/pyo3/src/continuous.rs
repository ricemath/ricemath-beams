// Copyright (c) 2026 Kevin J. Rice
//! Continuous beams: ctypes `continuous_*` of `pyrmbeams._functions` over the crate module
//! `continuous`, with the C library limit of 16 spans.

use crate::core_error_at;
use crate::values::{Scalar, record, spans, twin};
use pyo3::prelude::*;
use pyo3::types::PyTuple;
use ricemath_beams::{Error, Response, SpanEnds, SpanLoad};

/// The C argument names of `rm_beams_continuous_span_ends`, for the error position.
const ENDS: &[&str] = &["spans", "n", "out"];
/// The C argument names of `rm_beams_continuous_at`, for the error position.
const AT: &[&str] = &["spans", "n", "span", "x", "e", "i", "out"];

/// The error of the C library for more than 16 spans.
fn span_limit() -> Error {
    Error::InvalidInput {
        name: "spans",
        reason: "has more than 16 spans (C library limit)",
    }
}

/// Call the const generic core with the span count of the slice (0 to 16).
macro_rules! dispatch {
    ($spans:ident, $array:ident, $call:expr; $($n:literal),*) => {
        match $spans.len() {
            $($n => {
                let $array = <&[SpanLoad<T>; $n]>::try_from($spans).map_err(|_| span_limit())?;
                $call
            })*
            _ => Err(span_limit()),
        }
    };
}

/// The span end values of each span (an error for no span, as the C library).
fn ends_core<T: Scalar>(spans: &[SpanLoad<T>]) -> Result<Vec<SpanEnds<T>>, Error> {
    let ends: Vec<SpanEnds<T>> = dispatch!(spans, a, ricemath_beams::continuous_span_ends(a).map(|e| e.to_vec()); 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16)?;
    if ends.is_empty() {
        return Err(span_limit());
    }
    Ok(ends)
}

/// The response at one point of one span.
fn at_core<T: Scalar>(
    spans: &[SpanLoad<T>],
    span: usize,
    x: T,
    e: T,
    i: T,
) -> Result<Response<T>, Error> {
    dispatch!(spans, a, ricemath_beams::continuous_at(a, span, x, e, i); 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16)
}

/// Span end moments and shears, without the GIL.
fn span_ends<T: Scalar>(py: Python<'_>, rows: &Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    let rows = spans::<T>(rows)?;
    let result = py.detach(|| ends_core(&rows));
    let ends = result.map_err(|e| core_error_at(py, &e, ENDS))?;
    let records = ends
        .iter()
        .map(|v| {
            record(
                py,
                "SpanEnds",
                &[v.moment_left, v.moment_right, v.shear_left, v.shear_right],
            )
        })
        .collect::<PyResult<Vec<_>>>()?;
    Ok(PyTuple::new(py, records)?.into_any().unbind())
}

/// The response at one point, without the GIL.
fn at<T: Scalar>(
    py: Python<'_>,
    rows: &Bound<'_, PyAny>,
    span: usize,
    x: T,
    e: T,
    i: T,
) -> PyResult<Py<PyAny>> {
    let rows = spans::<T>(rows)?;
    let result = py.detach(|| at_core(&rows, span, x, e, i));
    let r = result.map_err(|err| core_error_at(py, &err, AT))?;
    Ok(record(py, "Response", &[r.shear, r.moment, r.slope, r.deflection])?.unbind())
}

twin!(
    "Evaluate `continuous_span_ends`; raise `BeamsError` on failure.",
    continuous_span_ends,
    continuous_span_ends_f32,
    span_ends,
    (spans: obj)
);
twin!(
    "Evaluate `continuous_at`; raise `BeamsError` on failure.",
    continuous_at,
    continuous_at_f32,
    at,
    (spans: obj, span: usize, x: T, e: T, i: T)
);

/// Add the functions of this group to the module.
pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(continuous_span_ends, m)?)?;
    m.add_function(wrap_pyfunction!(continuous_span_ends_f32, m)?)?;
    m.add_function(wrap_pyfunction!(continuous_at, m)?)?;
    m.add_function(wrap_pyfunction!(continuous_at_f32, m)?)?;
    Ok(())
}
