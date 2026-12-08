// Copyright (c) 2026 Kevin J. Rice
//! Continuous beams: ctypes `continuous_*` of `pyrmathbeams._functions` over the crate module
//! `continuous`, with the C library limit of 16 spans.

use crate::values::{Scalar, record, twin};
use pyo3::prelude::*;
use pyo3::types::PyTuple;
use ricemath_beams::{self as rb, Error, Response, SpanEnds, SpanLoad};

/// The C argument names of `rm_beams_continuous_span_ends`, for the error position.
const ENDS: &[&str] = &["spans", "n", "out"];
/// The C argument names of `rm_beams_continuous_at`, for the error position.
const AT: &[&str] = &["spans", "n", "span", "x", "e", "i", "out"];

/// The error of the C library for no span or more than 16 spans.
const SPAN_LIMIT: Error = Error::InvalidInput {
    name: "spans",
    reason: "has more than 16 spans (C library limit)",
};

/// Call the const generic core with the span count of the slice (0 to 16).
macro_rules! dispatch {
    ($spans:ident, $array:ident => $call:expr) => {
        dispatch!(@n $spans, $array, $call; 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16)
    };
    (@n $spans:ident, $array:ident, $call:expr; $($n:literal),*) => {
        match $spans.len() {
            $($n => {
                let $array = <&[SpanLoad<T>; $n]>::try_from($spans).map_err(|_| SPAN_LIMIT)?;
                $call
            })*
            _ => Err(SPAN_LIMIT),
        }
    };
}

/// The span end values of each span (an error for no span, as the C library).
fn ends<T: Scalar>(spans: &[SpanLoad<T>]) -> Result<Vec<SpanEnds<T>>, Error> {
    let ends = dispatch!(spans, a => rb::continuous_span_ends(a).map(|e| e.to_vec()))?;
    if ends.is_empty() {
        Err(SPAN_LIMIT)
    } else {
        Ok(ends)
    }
}

/// The response at one point of one span.
fn at<T: Scalar>(s: &[SpanLoad<T>], span: usize, x: T, e: T, i: T) -> Result<Response<T>, Error> {
    dispatch!(s, a => rb::continuous_at(a, span, x, e, i))
}

/// The tuple of `pyrmathbeams.SpanEnds` records.
fn ends_out<T: Scalar>(py: Python<'_>, ends: &[SpanEnds<T>]) -> PyResult<Py<PyAny>> {
    let fields = |v: &SpanEnds<T>| [v.moment_left, v.moment_right, v.shear_left, v.shear_right];
    let items = ends.iter().map(|v| record(py, "SpanEnds", &fields(v)));
    Ok(PyTuple::new(py, items.collect::<PyResult<Vec<_>>>()?)?
        .into_any()
        .unbind())
}

/// The `pyrmathbeams.Response` record.
fn at_out<T: Scalar>(py: Python<'_>, r: &Response<T>) -> PyResult<Py<PyAny>> {
    record(py, "Response", &[r.shear, r.moment, r.slope, r.deflection])
}

twin! {
    continuous_span_ends continuous_span_ends_f32 [spans: spans] ENDS
        => ends::<T>(&spans), ends_out;
    continuous_at continuous_at_f32 [spans: spans, span: usize, x: T, e: T, i: T] AT
        => at::<T>(&spans, span, x, e, i), at_out;
}
