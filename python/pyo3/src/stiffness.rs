// Copyright (c) 2026 Kevin J. Rice
//! General stiffness method: `stiffness_*` over the crate module `stiffness`, with the C library
//! limit of 16 spans. The inputs are read and checked in the order of the C library.

use crate::values::{Scalar, floats, record};
use pyo3::exceptions::PyTypeError;
use pyo3::prelude::*;
use pyo3::types::PyTuple;
use ricemath_beams::stiffness::{NodeSupport, SpanSolution, StiffnessSpan};
use ricemath_beams::{self as rb, Error, Load, Response};

/// The C argument names of `rm_beams_stiffness_solve`, for the error position.
const SOLVE: &[&str] = &["spans", "n", "supports", "support_count", "out"];
/// The C argument names of `rm_beams_stiffness_at`, for the error position.
const AT: &[&str] = &["spans", "n", "supports", "support_count", "span", "x", "out"];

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
fn values<'py>(item: Bound<'py, PyAny>) -> PyResult<Vec<Bound<'py, PyAny>>> {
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
            let loads = loads.try_iter()?.map(|l| load(&l?)).collect::<PyResult<_>>()?;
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
        let items = raw.iter().map(|&(kind, [a, b, c, _])| match kind {
            0 => Ok(Load::Point { a, p: b }),
            1 => Ok(Load::Couple { a, c: b }),
            2 => Ok(Load::Distributed { a, b, w1: c, w2: raw_w2(raw, a, b, c) }),
            _ => Err(Error::InvalidInput {
                name: "loads",
                reason: "unknown load kind",
            }),
        });
        loads.push(items.collect::<Result<Vec<_>, _>>()?);
    }
    let core: Vec<_> = spans
        .iter()
        .zip(&loads)
        .map(|(&(length, e, i, _), loads)| StiffnessSpan { length, e, i, loads })
        .collect();
    let nodes = [NodeSupport::Free, NodeSupport::Pinned, NodeSupport::Fixed];
    let supports = codes
        .iter()
        .map(|&code| {
            nodes.get(code as usize).copied().ok_or(Error::InvalidInput {
                name: "supports",
                reason: "unknown node support",
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    run(&core, &supports)
}
