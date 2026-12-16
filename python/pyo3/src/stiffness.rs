// Copyright (c) 2026 Kevin J. Rice
//! General stiffness method: `stiffness_*` over the crate module `stiffness`, with the C library
//! limit of 16 spans. The inputs are read and checked in the order of the C library.

use crate::values::{Scalar, record, twin};
use pyo3::exceptions::PyTypeError;
use pyo3::prelude::*;
use pyo3::types::PyTuple;
use ricemath_beams::stiffness::{NodeSupport, SpanSolution, StiffnessSpan};
use ricemath_beams::{self as rb, Error, Load, Response};

/// The C argument names of `rm_beams_stiffness_solve`, for the error position.
const SOLVE: &[&str] = &["spans", "n", "supports", "support_count", "out"];
/// The C argument names of `rm_beams_stiffness_at`, for the error position.
const AT: &[&str] = &[
    "spans",
    "n",
    "supports",
    "support_count",
    "span",
    "x",
    "out",
];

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
                let $array = <&[StiffnessSpan<'_, T>; $n]>::try_from($spans).map_err(|_| SPAN_LIMIT)?;
                $call
            })*
            _ => Err(SPAN_LIMIT),
        }
    };
}

/// One load before its kind is checked: the kind code and at most 4 numbers.
type RawLoad<T> = (u32, [T; 4]);
/// One span: length, E, I and the loads.
type RawSpan<T> = (T, T, T, Vec<RawLoad<T>>);

/// The values of a record (`StiffnessSpan`) or of a plain sequence.
fn values(item: Bound<'_, PyAny>) -> PyResult<Vec<Bound<'_, PyAny>>> {
    let item = if item.hasattr("__dict__")? {
        item.getattr("__dict__")?.call_method0("values")?
    } else {
        item
    };
    item.try_iter()?.collect()
}

/// Read one load: `(kind, value, ...)`, missing numbers are 0.
fn load<T: Scalar>(item: &Bound<'_, PyAny>) -> PyResult<RawLoad<T>> {
    let parts: Vec<Bound<'_, PyAny>> = item.try_iter()?.collect::<PyResult<_>>()?;
    let Some((kind, numbers)) = parts.split_first() else {
        return Err(PyTypeError::new_err("a load is (kind, value, ...)"));
    };
    let mut args = [T::ZERO; 4];
    if numbers.len() > args.len() {
        return Err(PyTypeError::new_err("too many initializers"));
    }
    for (arg, number) in args.iter_mut().zip(numbers) {
        *arg = T::from_f64(number.extract()?);
    }
    Ok((kind.extract()?, args))
}

/// Read the span records: `StiffnessSpan` or `(length, e, i, loads)`.
fn raw_spans<T: Scalar>(obj: &Bound<'_, PyAny>) -> PyResult<Vec<RawSpan<T>>> {
    obj.try_iter()?
        .map(|item| {
            let parts = values(item?)?;
            let [length, e, i, loads] = parts.as_slice() else {
                return Err(PyTypeError::new_err("a span is (length, e, i, loads)"));
            };
            let number = |v: &Bound<'_, PyAny>| v.extract().map(T::from_f64);
            let loads = loads
                .try_iter()?
                .map(|l| load(&l?))
                .collect::<PyResult<_>>()?;
            Ok((number(length)?, number(e)?, number(i)?, loads))
        })
        .collect()
}

/// Check the span count, the load kinds and the node codes, then call `run` with the core inputs.
fn with_inputs<T: Scalar, R>(
    spans: &[RawSpan<T>],
    codes: &[u32],
    run: impl FnOnce(&[StiffnessSpan<'_, T>], &[NodeSupport]) -> Result<R, Error>,
) -> Result<R, Error> {
    if spans.len() > 16 {
        return Err(SPAN_LIMIT);
    }
    let mut loads = Vec::with_capacity(spans.len());
    for (.., raw) in spans {
        let items = raw.iter().map(|&(kind, [a, b, c, d])| match kind {
            0 => Ok(Load::Point { a, p: b }),
            1 => Ok(Load::Couple { a, m: b }),
            2 => Ok(Load::Distributed {
                a1: a,
                a2: b,
                w1: c,
                w2: d,
            }),
            _ => Err(Error::InvalidInput {
                name: "loads",
                reason: "has a load kind that is not 0, 1 or 2",
            }),
        });
        loads.push(items.collect::<Result<Vec<_>, _>>()?);
    }
    let core: Vec<_> = spans
        .iter()
        .zip(&loads)
        .map(|(&(length, e, i, _), loads)| StiffnessSpan {
            length,
            e,
            i,
            loads,
        })
        .collect();
    let nodes = [NodeSupport::Free, NodeSupport::Pinned, NodeSupport::Fixed];
    let supports = codes
        .iter()
        .map(|&code| {
            nodes
                .get(code as usize)
                .copied()
                .ok_or(Error::InvalidInput {
                    name: "supports",
                    reason: "is not a node support code (0 to 2)",
                })
        })
        .collect::<Result<Vec<_>, _>>()?;
    run(&core, &supports)
}

/// The solution of each span (an error for no span, as the C library).
fn solve<T: Scalar>(spans: &[RawSpan<T>], codes: &[u32]) -> Result<Vec<SpanSolution<T>>, Error> {
    with_inputs(spans, codes, |s, n| {
        let all = dispatch!(s, a => rb::stiffness::stiffness_solve(a, n).map(|v| v.to_vec()))?;
        if all.is_empty() {
            Err(SPAN_LIMIT)
        } else {
            Ok(all)
        }
    })
}

/// The response at one point of one span.
fn at<T: Scalar>(
    spans: &[RawSpan<T>],
    codes: &[u32],
    span: usize,
    x: T,
) -> Result<Response<T>, Error> {
    with_inputs(
        spans,
        codes,
        |s, n| dispatch!(s, a => rb::stiffness::stiffness_at(a, n, span, x)),
    )
}

/// The tuple of `pyrmathbeams.SpanSolution` records.
fn solve_out<T: Scalar>(py: Python<'_>, all: &[SpanSolution<T>]) -> PyResult<Py<PyAny>> {
    let fields = |v: &SpanSolution<T>| {
        let e = &v.ends;
        [
            e.force_a,
            e.force_b,
            e.moment_a,
            e.moment_b,
            v.deflection_a,
            v.slope_a,
            v.deflection_b,
            v.slope_b,
        ]
    };
    let items = all.iter().map(|v| record(py, "SpanSolution", &fields(v)));
    Ok(PyTuple::new(py, items.collect::<PyResult<Vec<_>>>()?)?
        .into_any()
        .unbind())
}

/// The `pyrmathbeams.Response` record.
fn at_out<T: Scalar>(py: Python<'_>, r: &Response<T>) -> PyResult<Py<PyAny>> {
    record(py, "Response", &[r.shear, r.moment, r.slope, r.deflection])
}

/// The node support codes (the same conversion for both float forms).
fn codes(obj: &Bound<'_, PyAny>) -> PyResult<Vec<u32>> {
    obj.try_iter()?.map(|v| v?.extract()).collect()
}

twin! {
    stiffness_solve stiffness_solve_f32 [spans: beam, supports: codes] SOLVE
        => solve::<T>(&spans, &supports), solve_out;
    stiffness_at stiffness_at_f32 [spans: beam, supports: codes, span: usize, x: T] AT
        => at::<T>(&spans, &supports, span, x), at_out;
}
