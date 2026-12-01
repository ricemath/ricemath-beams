//! The error type of every function, and the shared input checks.
//!
//! Design point B3 and the input rules I1 to I7 (`PLAN.md`). The checks are crate-internal: a
//! constructor or a function calls the checks of its inputs first, in the order of its
//! arguments. Some checks are used only by the rows of `PLAN.md`; until those rows exist
//! they are unused in the library, so this module allows dead code (the report row removes
//! that line).

use core::fmt;

use crate::float::Float;

/// Why a function gave no value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// An input is not valid: NaN, infinite, or outside its domain (for example a span
    /// that is not greater than 0, or a load position outside the beam). Rules I1 to I5 of
    /// `PLAN.md`.
    InvalidInput {
        /// The name of the input (`"span"`, `"a"`, `"x"`, `"e"`, ...).
        name: &'static str,
        /// What is wrong.
        reason: &'static str,
    },
    /// A slice does not have the length that another input needs (rule I6).
    LengthMismatch {
        /// The name of the slice (`"spacings"`, ...).
        name: &'static str,
        /// The length that is needed.
        expected: usize,
        /// The length of the slice.
        found: usize,
    },
    /// The inputs are valid, but a result is not finite in the type (an overflow of the
    /// type; rule I7).
    NoValue {
        /// Why.
        reason: &'static str,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput { name, reason } => write!(f, "invalid input {name}: {reason}"),
            Self::LengthMismatch {
                name,
                expected,
                found,
            } => write!(f, "slice {name} has length {found}, needed is {expected}"),
            Self::NoValue { reason } => write!(f, "no value: {reason}"),
        }
    }
}

impl core::error::Error for Error {}

fn invalid(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

/// Rule I1: `v` is finite (a load, an end moment).
pub(crate) fn check_finite<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() {
        Ok(())
    } else {
        Err(invalid(name, "must be finite"))
    }
}

/// Rules I2 and I4: `v` is finite and greater than 0 (a length, `e`, `i`).
pub(crate) fn check_positive<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() && v > T::ZERO {
        Ok(())
    } else {
        Err(invalid(name, "must be finite and greater than 0"))
    }
}

/// Rule I5: `v` is finite and at least 0 (an axle load).
pub(crate) fn check_non_negative<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() && v >= T::ZERO {
        Ok(())
    } else {
        Err(invalid(name, "must be finite and at least 0"))
    }
}

/// Rule I3: a position is finite and inside the beam, `0 <= v <= length`.
pub(crate) fn check_position<T: Float>(name: &'static str, v: T, length: T) -> Result<(), Error> {
    if v.is_finite() && v >= T::ZERO && v <= length {
        Ok(())
    } else {
        Err(invalid(name, "must be finite and inside the beam"))
    }
}

/// Rule I4 for the call inputs of `Beam::at`: `x` inside the beam, `e` and `i` greater than 0.
pub(crate) fn check_at<T: Float>(x: T, length: T, e: T, i: T) -> Result<(), Error> {
    check_position("x", x, length)?;
    check_stiffness(e, i)
}

/// Rule I4: `e` and `i` are finite and greater than 0.
pub(crate) fn check_stiffness<T: Float>(e: T, i: T) -> Result<(), Error> {
    check_positive("e", e)?;
    check_positive("i", i)
}

/// Rule I6: a slice has the length `expected`.
pub(crate) fn check_len<T>(name: &'static str, s: &[T], expected: usize) -> Result<(), Error> {
    if s.len() == expected {
        Ok(())
    } else {
        Err(Error::LengthMismatch {
            name,
            expected,
            found: s.len(),
        })
    }
}

/// Rule I7: returns `v` when it is finite, else [`Error::NoValue`].
pub(crate) fn value<T: Float>(v: T) -> Result<T, Error> {
    if v.is_finite() {
        Ok(v)
    } else {
        Err(Error::NoValue {
            reason: "a result is not finite in the type",
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{
        Error, check_at, check_finite, check_len, check_non_negative, check_position,
        check_positive, value,
    };

    #[test]
    #[expect(
        clippy::cognitive_complexity,
        reason = "lint standard v1 baseline: refactory clears it"
    )]
    fn checks() {
        assert_eq!(check_finite("p", -1.0_f64), Ok(()));
        assert!(matches!(
            check_finite("p", f64::NAN),
            Err(Error::InvalidInput { name: "p", .. })
        ));
        assert_eq!(check_positive("span", 1.0_f32), Ok(()));
        assert!(check_positive("span", 0.0_f64).is_err());
        assert!(check_positive("span", f64::INFINITY).is_err());
        assert_eq!(check_non_negative("axles", 0.0_f64), Ok(()));
        assert!(check_non_negative("axles", -1.0_f64).is_err());
        assert_eq!(check_position("a", 0.0_f64, 2.0), Ok(()));
        assert_eq!(check_position("a", 2.0_f64, 2.0), Ok(()));
        assert!(matches!(
            check_position("a", 2.5_f64, 2.0),
            Err(Error::InvalidInput { name: "a", .. })
        ));
        assert!(check_position("a", -0.1_f32, 2.0).is_err());
        assert!(matches!(
            check_at(1.0_f64, 2.0, 0.0, 1.0),
            Err(Error::InvalidInput { name: "e", .. })
        ));
        assert!(matches!(
            check_at(1.0_f64, 2.0, 1.0, f64::NAN),
            Err(Error::InvalidInput { name: "i", .. })
        ));
        assert!(matches!(
            check_at(3.0_f64, 2.0, 0.0, 1.0),
            Err(Error::InvalidInput { name: "x", .. })
        ));
        assert!(matches!(
            check_len("spacings", &[1.0_f64], 2),
            Err(Error::LengthMismatch {
                name: "spacings",
                expected: 2,
                found: 1
            })
        ));
        assert_eq!(value(-0.5_f64), Ok(-0.5));
        assert!(matches!(value(f32::INFINITY), Err(Error::NoValue { .. })));
    }

    #[cfg(feature = "std")]
    #[test]
    fn errors_display() {
        use std;
        use std::string::ToString;
        let e = Error::InvalidInput {
            name: "span",
            reason: "x",
        };
        assert_eq!(e.to_string(), "invalid input span: x");
        let m = Error::LengthMismatch {
            name: "spacings",
            expected: 2,
            found: 1,
        };
        assert_eq!(m.to_string(), "slice spacings has length 1, needed is 2");
        assert_eq!(Error::NoValue { reason: "r" }.to_string(), "no value: r");
        let e: &dyn core::error::Error = &e;
        assert!(e.source().is_none());
    }
}
