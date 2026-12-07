// Copyright (c) 2026 Kevin J. Rice
//! Input and output values: slices through the buffer protocol, span records and result records.

use pyo3::buffer::{Element, PyBuffer};
use pyo3::exceptions::PyTypeError;
use pyo3::prelude::*;
use pyo3::types::{PyFloat, PyTuple};
use ricemath_beams::{Float, SpanLoad};

/// A float type of the C library: `f64` (no suffix) or `f32` (suffix `_f32`).
pub(crate) trait Scalar: Float + Element + Copy + Send + Sync + 'static {
    /// Convert one Python number, as a ctypes scalar does.
    fn extract_one(obj: &Bound<'_, PyAny>) -> PyResult<Self>;
    /// The value as a Python float value.
    fn wide(self) -> f64;
}

impl Scalar for f64 {
    fn extract_one(obj: &Bound<'_, PyAny>) -> PyResult<Self> {
        obj.extract()
    }
    fn wide(self) -> f64 {
        self
    }
}

impl Scalar for f32 {
    fn extract_one(obj: &Bound<'_, PyAny>) -> PyResult<Self> {
        obj.extract()
    }
    fn wide(self) -> f64 {
        f64::from(self)
    }
}

/// Read a slice input: a C-contiguous buffer of the same float type is copied through the buffer
/// protocol; any other object (another format, a strided view, a list) is read item by item, as
/// the ctypes layer does, so both layers accept and reject the same inputs.
pub(crate) fn floats<T: Scalar>(obj: &Bound<'_, PyAny>) -> PyResult<Vec<T>> {
    if let Ok(buffer) = PyBuffer::<T>::get(obj) {
        if buffer.is_c_contiguous() {
            return buffer.to_vec(obj.py());
        }
    }
    obj.try_iter()?
        .map(|item| T::extract_one(&item?))
        .collect()
}

/// Read the span records: each is a `SpanLoad` or a sequence of at most 4 numbers (missing
/// numbers are 0), as the ctypes layer reads them.
pub(crate) fn spans<T: Scalar>(obj: &Bound<'_, PyAny>) -> PyResult<Vec<SpanLoad<T>>> {
    obj.try_iter()?
        .map(|item| {
            let item = item?;
            let values = if item.hasattr("__dict__")? {
                item.getattr("__dict__")?.call_method0("values")?
            } else {
                item
            };
            let numbers = floats::<T>(&values)?;
            if numbers.len() > 4 {
                return Err(PyTypeError::new_err("too many initializers"));
            }
            let mut it = numbers.into_iter();
            let mut next = || it.next().unwrap_or(T::ZERO);
            Ok(SpanLoad {
                length: next(),
                w: next(),
                p: next(),
                a: next(),
            })
        })
        .collect()
}

/// One Python float.
pub(crate) fn float<T: Scalar>(py: Python<'_>, value: T) -> Py<PyAny> {
    PyFloat::new(py, value.wide()).into_any().unbind()
}

/// One result record of the package (`pyrmbeams.<class>`), the class the ctypes layer returns.
pub(crate) fn record<'py, T: Scalar>(
    py: Python<'py>,
    class: &str,
    fields: &[T],
) -> PyResult<Bound<'py, PyAny>> {
    let args = PyTuple::new(py, fields.iter().map(|v| v.wide()))?;
    py.import("pyrmbeams")?.getattr(class)?.call1(args)
}

/// Make the f64 and the f32 Python function of one generic implementation. A parameter kind is
/// `T` (a float of the form), `obj` (a slice or record input) or `usize`.
macro_rules! twin {
    ($doc:literal, $f64:ident, $f32:ident, $imp:ident, ($($arg:ident: $kind:tt),*)) => {
        $crate::values::twin!(@one $doc, $f64, f64, $imp, ($($arg: $kind),*));
        $crate::values::twin!(@one $doc, $f32, f32, $imp, ($($arg: $kind),*));
    };
    (@one $doc:literal, $name:ident, $t:ty, $imp:ident, ($($arg:ident: $kind:tt),*)) => {
        #[doc = $doc]
        #[pyfunction]
        #[pyo3(signature = ($($arg),*))]
        fn $name(py: Python<'_>, $($arg: $crate::values::twin!(@ty $kind, $t)),*) -> PyResult<Py<PyAny>> {
            $imp::<$t>(py, $($arg),*)
        }
    };
    (@ty T, $t:ty) => { $t };
    (@ty obj, $t:ty) => { &Bound<'_, PyAny> };
    (@ty usize, $t:ty) => { usize };
}
pub(crate) use twin;
