// Copyright (c) 2026 Kevin J. Rice
//! The pyo3 extension module `pyrmathbeams._native_pyo3`.
//!
//! It defines the exception classes of `python/pyrmathbeams/_errors.py` (same names, bases and
//! fields) and maps each error of the crate to the class that the ctypes layer raises for the
//! same C status. Status layout (as in the C library): the low 8 bits are the error kind; the
//! bits above hold the argument position plus 1, or 0 when there is no position.

use pyo3::exceptions::{PyArithmeticError, PyException, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyTuple, PyType};
use ricemath_beams::Error;

mod keep;
mod values;

mod continuous;
mod influence;
mod moving;
mod stiffness;

/// The full name of this module, also the `__module__` of each class.
const MODULE: &str = "pyrmathbeams._native_pyo3";

/// The exception classes, indexed by the error kind (`status & 255`), as `ERRORS` in `_errors.py`.
const CLASSES: [&str; 7] = [
    "BeamsError",
    "InvalidInputError",
    "LengthMismatchError",
    "NoValueError",
    "NullPointerError",
    "PanicError",
    "UnknownError",
];

/// The kind names of the C library (`rm_beams_status_name`), indexed by the error kind.
const KIND_NAMES: [&str; 9] = [
    "ok",
    "invalid_input",
    "length_mismatch",
    "no_value",
    "null_pointer",
    "panic",
    "unknown_error",
    "unavailable",
    "non_finite",
];

/// The fallback class index for a kind with no class (as `_errors.check`).
const FALLBACK: usize = 6;

/// The detail record of one error: the fields of the C detail record that the C library fills.
#[derive(Debug, Default, Clone, Copy)]
struct Detail<'a> {
    field: &'a str,
    reason: &'a str,
    expected: Option<u64>,
    found: Option<u64>,
}

/// The error kind of a complete status (the low 8 bits).
const fn kind(status: i32) -> i32 {
    status & 255
}

/// The kind name of a complete status, `"unknown"` for a kind with no name.
fn kind_name(status: i32) -> &'static str {
    usize::try_from(kind(status))
        .ok()
        .and_then(|k| KIND_NAMES.get(k))
        .copied()
        .unwrap_or("unknown")
}

/// The class name for a complete status, with the fallback class for an unknown kind.
fn class_name(status: i32) -> &'static str {
    let index = usize::try_from(kind(status))
        .ok()
        .filter(|k| *k < CLASSES.len())
        .unwrap_or(FALLBACK);
    CLASSES.get(index).copied().unwrap_or("UnknownError")
}

/// The C status of a crate error (as `error_status` of the C library), without a position.
fn error_status(e: &Error) -> i32 {
    match e {
        Error::InvalidInput { .. } => 1,
        Error::LengthMismatch { .. } => 2,
        Error::NoValue { .. } => 3,
        _ => 6,
    }
}

/// The detail record of a crate error (as the C library fills it).
fn error_detail(e: &Error) -> Detail<'static> {
    match e {
        Error::InvalidInput { name, reason } => Detail {
            field: name,
            reason,
            ..Detail::default()
        },
        Error::LengthMismatch {
            name,
            expected,
            found,
        } => Detail {
            field: name,
            expected: u64::try_from(*expected).ok(),
            found: u64::try_from(*found).ok(),
            ..Detail::default()
        },
        Error::NoValue { reason } => Detail {
            reason,
            ..Detail::default()
        },
        _ => Detail::default(),
    }
}

/// Make the exception instance for a nonzero status, with the fields of `BeamsError`.
fn status_error(py: Python<'_>, status: i32, detail: &Detail<'_>) -> PyResult<PyErr> {
    let class = py.import(MODULE)?.getattr(class_name(status))?;
    let name = kind_name(status);
    let value = class.call1((format!("{name}: {}: {}", detail.field, detail.reason),))?;
    value.setattr("status", status)?;
    value.setattr("kind", kind(status))?;
    value.setattr("kind_name", name)?;
    value.setattr("name", detail.field)?;
    value.setattr("reason", detail.reason)?;
    let position = status >> 8;
    value.setattr("position", (position != 0).then(|| position - 1))?;
    if let Some(v) = detail.expected {
        value.setattr("expected", v)?;
    }
    if let Some(v) = detail.found {
        value.setattr("found", v)?;
    }
    Ok(PyErr::from_value(value))
}

/// Map a crate error to the exception that the ctypes layer raises for the same C status.
fn core_error(py: Python<'_>, e: &Error) -> PyErr {
    status_error(py, error_status(e), &error_detail(e)).unwrap_or_else(|err| err)
}

/// Map a crate error of one call to the exception of the ctypes layer, with the C argument
/// position of the named input (as the C library encodes it in the status).
pub(crate) fn core_error_at(py: Python<'_>, e: &Error, args: &[&str]) -> PyErr {
    let name = match e {
        Error::InvalidInput { name, .. } | Error::LengthMismatch { name, .. } => Some(*name),
        _ => None,
    };
    let position = name.and_then(|name| {
        args.iter()
            .position(|arg| *arg == name)
            .or_else(|| args.iter().position(|arg| *arg == "beam"))
    });
    let status = error_status(e)
        + position
            .and_then(|p| i32::try_from(p).ok())
            .map_or(0, |p| 256 * (p + 1));
    status_error(py, status, &error_detail(e)).unwrap_or_else(|err| err)
}

/// Raise the class selected by a nonzero C status, as `_errors.check`; return for status 0.
#[pyfunction]
#[pyo3(signature = (status, field = "", reason = "", expected = None, found = None))]
fn check(
    py: Python<'_>,
    status: i32,
    field: &str,
    reason: &str,
    expected: Option<u64>,
    found: Option<u64>,
) -> PyResult<()> {
    if status == 0 {
        return Ok(());
    }
    let detail = Detail {
        field,
        reason,
        expected,
        found,
    };
    Err(status_error(py, status, &detail)?)
}

/// Raise the exception of one crate error variant: `"invalid_input"`, `"length_mismatch"` or
/// `"no_value"`, with the given name, reason and lengths.
#[pyfunction]
#[pyo3(signature = (variant, name = "", reason = "", expected = 0, found = 0))]
fn raise_core_error(
    py: Python<'_>,
    variant: &str,
    name: &str,
    reason: &str,
    expected: usize,
    found: usize,
) -> PyResult<()> {
    // The crate error holds static texts: leak the two short texts of this test helper.
    let name: &'static str = Box::leak(name.into());
    let reason: &'static str = Box::leak(reason.into());
    let e = match variant {
        "invalid_input" => Error::InvalidInput { name, reason },
        "length_mismatch" => Error::LengthMismatch {
            name,
            expected,
            found,
        },
        "no_value" => Error::NoValue { reason },
        _ => return Err(PyValueError::new_err(format!("unknown variant {variant}"))),
    };
    Err(core_error(py, &e))
}

/// Make one class with `type(name, bases, namespace)`.
fn make_class<'py>(
    py: Python<'py>,
    name: &str,
    bases: &Bound<'py, PyTuple>,
    doc: Option<&str>,
) -> PyResult<Bound<'py, PyAny>> {
    let namespace = PyDict::new(py);
    namespace.set_item("__module__", MODULE)?;
    namespace.set_item("__doc__", doc)?;
    py.get_type::<PyType>().call1((name, bases, namespace))
}

/// The module `pyrmathbeams._native_pyo3`.
#[cfg_attr(not(feature = "free-threaded"), pymodule(name = "_native_pyo3"))]
#[cfg_attr(
    feature = "free-threaded",
    pymodule(name = "_native_pyo3", gil_used = false)
)]
fn native_pyo3(m: &Bound<'_, PyModule>) -> PyResult<()> {
    // The reference keeps every C export in this shared library (see keep.rs).
    let kept = core::hint::black_box(keep::KEEP.first());
    if kept.is_none() {
        return Err(PyException::new_err("the C library exports are missing"));
    }
    let py = m.py();
    let base = make_class(
        py,
        "BeamsError",
        &PyTuple::new(py, [py.get_type::<PyException>()])?,
        Some("A C status and its independent detail record."),
    )?;
    let value_error = py.get_type::<PyValueError>().into_any();
    let arithmetic_error = py.get_type::<PyArithmeticError>().into_any();
    let mut classes = vec![base.clone()];
    for name in CLASSES.iter().skip(1) {
        let bases = match *name {
            "InvalidInputError" | "LengthMismatchError" | "NullPointerError" => {
                PyTuple::new(py, [base.clone(), value_error.clone()])?
            }
            "NoValueError" => PyTuple::new(py, [base.clone(), arithmetic_error.clone()])?,
            _ => PyTuple::new(py, [base.clone()])?,
        };
        classes.push(make_class(py, name, &bases, None)?);
    }
    for (name, class) in CLASSES.iter().zip(&classes) {
        m.add(*name, class)?;
    }
    m.add("ERRORS", PyTuple::new(py, classes)?)?;
    m.add("ABI_TAG", "cp311-abi3")?;
    m.add_function(wrap_pyfunction!(check, m)?)?;
    m.add_function(wrap_pyfunction!(raise_core_error, m)?)?;
    influence::register(m)?;
    moving::register(m)?;
    continuous::register(m)?;
    stiffness::register(m)?;
    Ok(())
}
