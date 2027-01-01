//! Exact inputs for the generated rounded C forms.
use ricemath_beams::{Error, ExactNumber};

/// A signed ratio supplied by the caller. A zero denominator is an input error.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RmRatio {
    /// Numerator, held exactly as an integer.
    pub num: i64,
    /// Denominator; negative values are allowed.
    pub den: i64,
}

fn refused(name: &'static str) -> Error {
    Error::InvalidInput {
        name,
        reason: "requires a nonzero denominator and an integer that double holds exactly",
    }
}

pub(super) fn integer_real(value: i64, name: &'static str) -> Result<f64, Error> {
    value.to_f64().ok_or_else(|| refused(name))
}

pub(super) fn ratio_real(value: RmRatio, name: &'static str) -> Result<f64, Error> {
    let fraction = (value.num, value.den)
        .to_fraction()
        .ok_or_else(|| refused(name))?;
    if fraction.denom() == 1 {
        let size = fraction.numer().unsigned_abs();
        if 128 - size.leading_zeros() > 53 + size.trailing_zeros() {
            return Err(refused(name));
        }
    }
    fraction.to_f64().ok_or_else(|| refused(name))
}
