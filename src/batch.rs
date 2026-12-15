//! Batch functions: the influence lines of a simple span for many inputs in one call.
//!
//! Each function takes slices and writes one `Result` for each lane into `out`. A lane has the
//! same bits, or the same error, as the scalar function with the inputs of that lane. A wrong
//! slice length gives a [`BatchError`] and nothing is written. The functions allocate nothing:
//! they work in chunks of at most 64 lanes on the stack.
//!
//! These functions were chosen because their work is a fixed sequence of arithmetic (subtract,
//! multiply, divide). Functions with an early stop or with a search, and the functions whose
//! time is mostly in a square root or a library call, gain little and have no batch form.

use core::fmt;

use crate::float::Float;
use crate::influence::{
    influence_moment, influence_reaction_a, influence_reaction_b, influence_shear,
};
use crate::input::Error;

mod kernel;

/// Why a batch function did not run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum BatchError {
    /// A slice does not have the length of the first input slice.
    LengthMismatch {
        /// The name of the slice.
        name: &'static str,
        /// The length that is needed.
        expected: usize,
        /// The length of the slice.
        found: usize,
    },
}

impl fmt::Display for BatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LengthMismatch {
                name,
                expected,
                found,
            } => write!(f, "slice {name} has length {found}, needed is {expected}"),
        }
    }
}

impl core::error::Error for BatchError {}

/// The name of the lane kernel in use: `"scalar"`.
///
/// # Usage
/// Call this function to identify the lane kernel.
///
/// # See also
/// [`crate::influence`] defines the scalar influence functions.
///
/// # Examples
/// ```
/// assert_eq!(ricemath_beams::batch_kernel(), "scalar");
/// ```
#[must_use]
pub const fn batch_kernel() -> &'static str {
    kernel::name()
}

fn same(name: &'static str, expected: usize, found: usize) -> Result<(), BatchError> {
    if expected == found {
        Ok(())
    } else {
        Err(BatchError::LengthMismatch {
            name,
            expected,
            found,
        })
    }
}

/// Batch form of [`influence_reaction_a`]: lane `k` of `out` is
/// `influence_reaction_a(span[k], load_x[k])`.
///
/// # Errors
///
/// [`BatchError::LengthMismatch`]: `load_x` or `out` is not as long as `span`. Nothing is
/// written then. The error of a lane is the error of the scalar function, in `out`.
///
/// # Usage
/// Call this function with one input slice per scalar argument.
///
/// # See also
/// [`crate::influence`] defines the scalar influence functions.
///
/// # Examples
/// ```
/// use ricemath_beams::influence_reaction_a_batch;
/// let mut out = [Ok(0.0_f64); 2];
/// influence_reaction_a_batch(&[4.0, 4.0], &[2.0, 1.0], &mut out)?;
/// assert_eq!(out, [Ok(0.5), Ok(0.75)]);
/// # Ok::<(), ricemath_beams::BatchError>(())
/// ```
pub fn influence_reaction_a_batch<T: Float>(
    span: &[T],
    load_x: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    same("load_x", span.len(), load_x.len())?;
    same("out", span.len(), out.len())?;
    kernel::lanes2(span, load_x, out, influence_reaction_a::<T>);
    Ok(())
}

/// Batch form of [`influence_reaction_b`]: lane `k` of `out` is
/// `influence_reaction_b(span[k], load_x[k])`.
///
/// # Errors
///
/// [`BatchError::LengthMismatch`]: `load_x` or `out` is not as long as `span`. Nothing is
/// written then. The error of a lane is the error of the scalar function, in `out`.
///
/// # Usage
/// Call this function with one input slice per scalar argument.
///
/// # See also
/// [`crate::influence`] defines the scalar influence functions.
///
/// # Examples
/// ```
/// use ricemath_beams::influence_reaction_b_batch;
/// let mut out = [Ok(0.0_f64); 2];
/// influence_reaction_b_batch(&[4.0, 4.0], &[2.0, 1.0], &mut out)?;
/// assert_eq!(out, [Ok(0.5), Ok(0.25)]);
/// # Ok::<(), ricemath_beams::BatchError>(())
/// ```
pub fn influence_reaction_b_batch<T: Float>(
    span: &[T],
    load_x: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    same("load_x", span.len(), load_x.len())?;
    same("out", span.len(), out.len())?;
    kernel::lanes2(span, load_x, out, influence_reaction_b::<T>);
    Ok(())
}

/// Batch form of [`influence_shear`]: lane `k` of `out` is
/// `influence_shear(span[k], section[k], load_x[k])`.
///
/// # Errors
///
/// [`BatchError::LengthMismatch`]: `section`, `load_x` or `out` is not as long as `span`.
/// Nothing is written then. The error of a lane is the error of the scalar function, in `out`.
///
/// # Usage
/// Call this function with one input slice per scalar argument.
///
/// # See also
/// [`crate::influence`] defines the scalar influence functions.
///
/// # Examples
/// ```
/// use ricemath_beams::influence_shear_batch;
/// let mut out = [Ok(0.0_f64); 1];
/// influence_shear_batch(&[4.0], &[1.0], &[2.0], &mut out)?;
/// assert_eq!(out, [Ok(0.5)]);
/// # Ok::<(), ricemath_beams::BatchError>(())
/// ```
pub fn influence_shear_batch<T: Float>(
    span: &[T],
    section: &[T],
    load_x: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    same("section", span.len(), section.len())?;
    same("load_x", span.len(), load_x.len())?;
    same("out", span.len(), out.len())?;
    kernel::lanes3(span, section, load_x, out, influence_shear::<T>);
    Ok(())
}

/// Batch form of [`influence_moment`]: lane `k` of `out` is
/// `influence_moment(span[k], section[k], load_x[k])`.
///
/// # Errors
///
/// [`BatchError::LengthMismatch`]: `section`, `load_x` or `out` is not as long as `span`.
/// Nothing is written then. The error of a lane is the error of the scalar function, in `out`.
///
/// # Usage
/// Call this function with one input slice per scalar argument.
///
/// # See also
/// [`crate::influence`] defines the scalar influence functions.
///
/// # Examples
/// ```
/// use ricemath_beams::influence_moment_batch;
/// let mut out = [Ok(0.0_f64); 1];
/// influence_moment_batch(&[4.0], &[2.0], &[2.0], &mut out)?;
/// assert_eq!(out, [Ok(1.0)]);
/// # Ok::<(), ricemath_beams::BatchError>(())
/// ```
pub fn influence_moment_batch<T: Float>(
    span: &[T],
    section: &[T],
    load_x: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    same("section", span.len(), section.len())?;
    same("load_x", span.len(), load_x.len())?;
    same("out", span.len(), out.len())?;
    kernel::lanes3(span, section, load_x, out, influence_moment::<T>);
    Ok(())
}
