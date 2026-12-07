// Copyright (c) 2026 Kevin J. Rice
//! Input and output values: slices through the buffer protocol, span records and result records.

use pyo3::IntoPyObjectExt;
use pyo3::buffer::{Element, PyBuffer};
use pyo3::exceptions::PyTypeError;
use pyo3::prelude::*;
use pyo3::types::PyTuple;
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
    obj.try_iter()?.map(|item| T::extract_one(&item?)).collect()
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
pub(crate) fn float<T: Scalar>(py: Python<'_>, value: &T) -> PyResult<Py<PyAny>> {
    value.wide().into_py_any(py)
}

/// One result record of the package (`pyrmbeams.<class>`), the class the ctypes layer returns.
pub(crate) fn record<T: Scalar>(py: Python<'_>, class: &str, fields: &[T]) -> PyResult<Py<PyAny>> {
    let args = PyTuple::new(py, fields.iter().map(|v| v.wide()))?;
    Ok(py
        .import("pyrmbeams")?
        .getattr(class)?
        .call1(args)?
        .unbind())
}

/// Make the f64 and f32 Python function of each row, and `register` for the group. A row: f64
/// name, f32 name, `[parameter: kind, ...]`, the C argument names (for the error position), the
/// core call (run without the GIL) and the output conversion. A kind is `T` (a float of the
/// form), `slice` (floats through the buffer protocol), `spans` or `usize`.
macro_rules! twin {
    ($($f64:ident $f32:ident [$($arg:ident: $kind:tt),*] $c:ident => $call:expr, $out:ident;)*) => {
        $(
            $crate::values::twin!(@one $f64, f64, [$($arg: $kind),*], $c, $call, $out);
            $crate::values::twin!(@one $f32, f32, [$($arg: $kind),*], $c, $call, $out);
        )*
        /// Add the functions of this group to the module.
        pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
            $(
                m.add_function(wrap_pyfunction!($f64, m)?)?;
                m.add_function(wrap_pyfunction!($f32, m)?)?;
            )*
            Ok(())
        }
    };
    (@one $name:ident, $t:ty, [$($arg:ident: $kind:tt),*], $c:ident, $call:expr, $out:ident) => {
        #[doc = concat!("Evaluate `", stringify!($name), "`; raise `BeamsError` on failure.")]
        #[pyfunction]
        #[pyo3(signature = ($($arg),*))]
        fn $name(py: Python<'_>, $($arg: $crate::values::twin!(@ty $kind, $t)),*) -> PyResult<Py<PyAny>> {
            type T = $t;
            $(let $arg = $crate::values::twin!(@in $kind, $arg);)*
            let value = py.detach(|| $call).map_err(|e| $crate::core_error_at(py, &e, $c))?;
            $out::<T>(py, &value)
        }
    };
    (@ty T, $t:ty) => { $t };
    (@ty usize, $t:ty) => { usize };
    (@ty $other:tt, $t:ty) => { &Bound<'_, PyAny> };
    (@in slice, $arg:ident) => { $crate::values::floats::<T>($arg)? };
    (@in spans, $arg:ident) => { $crate::values::spans::<T>($arg)? };
    (@in $other:tt, $arg:ident) => { $arg };
}
pub(crate) use twin;
