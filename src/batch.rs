//! Batch functions: the influence lines of a simple span for many inputs in one call.
//!
//! Each function takes slices and writes one `Result` for each lane into `out`. A lane has the
//! same bits, or the same error, as the scalar function with the inputs of that lane. A wrong
//! slice length gives a [`BatchError`] and nothing is written. The functions allocate nothing:
//! they work in chunks of at most 64 lanes on the stack.
//!
//! Influence functions use fixed arithmetic. Search functions have no batch form.
use crate::float::Float;
#[cfg(doc)]
use crate::influence::{
    influence_moment, influence_reaction_a, influence_reaction_b, influence_shear,
};
use crate::input::Error;
use core::fmt;
pub(crate) mod kernel;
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
/// The name of the lane kernel in use: `"scalar"`, `"avx2"`, or `"neon"`.
/// AVX2 needs `simd`, `std`, and an AVX2 processor. NEON needs `simd` and ARM64.
/// Set `RICEMATH_BEAMS_FORCE_SCALAR` at compile time to test the scalar kernel.
/// Use it in a test or a benchmark to log which kernel ran.
///
/// # Usage
/// Call this function to identify the lane kernel.
///
/// # How it fits
/// The [SIMD](https://en.wikipedia.org/wiki/SIMD) kernels give the same results as the scalar
/// kernel. The batch functions, such as [`influence_reaction_a_batch`], use the kernel.
///
/// # See also
/// [`crate::influence`] defines the scalar influence functions.
///
/// # Examples
/// ```
/// assert!(["scalar", "avx2", "neon"].contains(&ricemath_beams::batch_kernel()));
/// ```
///
/// # References
///
/// Method: `docs/methods/batch.md#batch_kernel`.
/// Source: derived in this repository, see the method section.
#[must_use]
pub fn batch_kernel() -> &'static str {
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
/// Computes [`influence_reaction_a`] for each lane.
/// Use it when you need many influence values at once.
///
/// # Errors
///
/// Returns a length error before writing if `load_x` or `out` differs from `span`.
/// Each lane stores the scalar result or error.
/// # Usage
/// Pass one input slice per scalar argument.
/// # How it fits
/// This is the batch form of [`influence_reaction_a`]. See also [`BatchError`] and
/// [`batch_kernel`].
///
/// # See also
/// [`crate::influence`] defines the scalar functions.
/// # Examples
/// ```
/// let mut out = [Ok(0.0_f64); 2];
/// ricemath_beams::influence_reaction_a_batch(&[4.0, 4.0], &[2.0, 1.0], &mut out)?;
/// assert_eq!(out, [Ok(0.5), Ok(0.75)]);
/// # Ok::<(), ricemath_beams::BatchError>(())
/// ```
///
/// # References
///
/// Same method as `influence_reaction_a`.
pub fn influence_reaction_a_batch<T: Float>(
    span: &[T],
    load_x: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    same("load_x", span.len(), load_x.len())?;
    same("out", span.len(), out.len())?;
    kernel::lanes(kernel::Op::A, span, load_x, None, out);
    Ok(())
}
/// Computes [`influence_reaction_b`] for each lane.
/// Use it when you need many influence values at once.
///
/// # Errors
///
/// Returns a length error before writing if `load_x` or `out` differs from `span`.
/// Each lane stores the scalar result or error.
/// # Usage
/// Pass one input slice per scalar argument.
/// # How it fits
/// This is the batch form of [`influence_reaction_b`]. See also [`BatchError`] and
/// [`batch_kernel`].
///
/// # See also
/// [`crate::influence`] defines the scalar functions.
/// # Examples
/// ```
/// let mut out = [Ok(0.0_f64); 2];
/// ricemath_beams::influence_reaction_b_batch(&[4.0, 4.0], &[2.0, 1.0], &mut out)?;
/// assert_eq!(out, [Ok(0.5), Ok(0.25)]);
/// # Ok::<(), ricemath_beams::BatchError>(())
/// ```
///
/// # References
///
/// Same method as `influence_reaction_b`.
pub fn influence_reaction_b_batch<T: Float>(
    span: &[T],
    load_x: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    same("load_x", span.len(), load_x.len())?;
    same("out", span.len(), out.len())?;
    kernel::lanes(kernel::Op::B, span, load_x, None, out);
    Ok(())
}
/// Computes [`influence_shear`] for each lane.
/// Use it when you need many influence values at once.
///
/// # Errors
///
/// Returns a length error before writing if any slice differs from `span`.
/// Each lane stores the scalar result or error.
/// # Usage
/// Pass one input slice per scalar argument.
/// # How it fits
/// This is the batch form of [`influence_shear`]. See also [`BatchError`] and [`batch_kernel`].
///
/// # See also
/// [`crate::influence`] defines the scalar functions.
/// # Examples
/// ```
/// let mut out = [Ok(0.0_f64); 1];
/// ricemath_beams::influence_shear_batch(&[4.0], &[1.0], &[2.0], &mut out)?;
/// assert_eq!(out, [Ok(0.5)]);
/// # Ok::<(), ricemath_beams::BatchError>(())
/// ```
///
/// # References
///
/// Same method as `influence_shear`.
pub fn influence_shear_batch<T: Float>(
    span: &[T],
    section: &[T],
    load_x: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    same("section", span.len(), section.len())?;
    same("load_x", span.len(), load_x.len())?;
    same("out", span.len(), out.len())?;
    kernel::lanes(kernel::Op::Shear, span, load_x, Some(section), out);
    Ok(())
}
/// Computes [`influence_moment`] for each lane.
/// Use it when you need many influence values at once.
///
/// # Errors
///
/// Returns a length error before writing if any slice differs from `span`.
/// Each lane stores the scalar result or error.
/// # Usage
/// Pass one input slice per scalar argument.
/// # How it fits
/// This is the batch form of [`influence_moment`]. See also [`BatchError`] and [`batch_kernel`].
///
/// # See also
/// [`crate::influence`] defines the scalar functions.
/// # Examples
/// ```
/// let mut out = [Ok(0.0_f64); 1];
/// ricemath_beams::influence_moment_batch(&[4.0], &[2.0], &[2.0], &mut out)?;
/// assert_eq!(out, [Ok(1.0)]);
/// # Ok::<(), ricemath_beams::BatchError>(())
/// ```
///
/// # References
///
/// Same method as `influence_moment`.
pub fn influence_moment_batch<T: Float>(
    span: &[T],
    section: &[T],
    load_x: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    same("section", span.len(), section.len())?;
    same("load_x", span.len(), load_x.len())?;
    same("out", span.len(), out.len())?;
    kernel::lanes(kernel::Op::Moment, span, load_x, Some(section), out);
    Ok(())
}

#[rustfmt::skip]
#[path = "generated/batch.rs"]
mod forms;
pub use forms::*;
