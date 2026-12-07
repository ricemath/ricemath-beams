// Copyright (c) 2026 Kevin J. Rice
//! Influence ordinates: ctypes `influence_*` of `pyrmbeams._functions` over the crate module
//! `influence`.

use crate::core_error_at;
use crate::values::{Scalar, float, twin};
use pyo3::prelude::*;

/// The C argument names of the two-argument functions, for the error position.
const TWO: &[&str] = &["span", "load_x", "out"];
/// The C argument names of the three-argument functions, for the error position.
const THREE: &[&str] = &["span", "section", "load_x", "out"];

/// Reaction A ordinate, without the GIL.
fn reaction_a<T: Scalar>(py: Python<'_>, span: T, load_x: T) -> PyResult<Py<PyAny>> {
    let value = py.detach(|| ricemath_beams::influence_reaction_a(span, load_x));
    Ok(float(py, value.map_err(|e| core_error_at(py, &e, TWO))?))
}

/// Reaction B ordinate, without the GIL.
fn reaction_b<T: Scalar>(py: Python<'_>, span: T, load_x: T) -> PyResult<Py<PyAny>> {
    let value = py.detach(|| ricemath_beams::influence_reaction_b(span, load_x));
    Ok(float(py, value.map_err(|e| core_error_at(py, &e, TWO))?))
}

/// Shear ordinate, without the GIL.
fn shear<T: Scalar>(py: Python<'_>, span: T, section: T, load_x: T) -> PyResult<Py<PyAny>> {
    let value = py.detach(|| ricemath_beams::influence_shear(span, section, load_x));
    Ok(float(py, value.map_err(|e| core_error_at(py, &e, THREE))?))
}

/// Moment ordinate, without the GIL.
fn moment<T: Scalar>(py: Python<'_>, span: T, section: T, load_x: T) -> PyResult<Py<PyAny>> {
    let value = py.detach(|| ricemath_beams::influence_moment(span, section, load_x));
    Ok(float(py, value.map_err(|e| core_error_at(py, &e, THREE))?))
}

twin!(
    "Evaluate `influence_reaction_a`; raise `BeamsError` on failure.",
    influence_reaction_a,
    influence_reaction_a_f32,
    reaction_a,
    (span: T, load_x: T)
);
twin!(
    "Evaluate `influence_reaction_b`; raise `BeamsError` on failure.",
    influence_reaction_b,
    influence_reaction_b_f32,
    reaction_b,
    (span: T, load_x: T)
);
twin!(
    "Evaluate `influence_shear`; raise `BeamsError` on failure.",
    influence_shear,
    influence_shear_f32,
    shear,
    (span: T, section: T, load_x: T)
);
twin!(
    "Evaluate `influence_moment`; raise `BeamsError` on failure.",
    influence_moment,
    influence_moment_f32,
    moment,
    (span: T, section: T, load_x: T)
);

/// Add the functions of this group to the module.
pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(influence_reaction_a, m)?)?;
    m.add_function(wrap_pyfunction!(influence_reaction_a_f32, m)?)?;
    m.add_function(wrap_pyfunction!(influence_reaction_b, m)?)?;
    m.add_function(wrap_pyfunction!(influence_reaction_b_f32, m)?)?;
    m.add_function(wrap_pyfunction!(influence_shear, m)?)?;
    m.add_function(wrap_pyfunction!(influence_shear_f32, m)?)?;
    m.add_function(wrap_pyfunction!(influence_moment, m)?)?;
    m.add_function(wrap_pyfunction!(influence_moment_f32, m)?)?;
    Ok(())
}
