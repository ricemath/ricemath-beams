//! Influence lines of a simply supported span: the two reactions, the shear at a section and the
//! moment at a section, for a unit downward force at `load_x`.
//!
//! The supports are at `x = 0` (A) and `x = span` (B). A support force is positive upward. The
//! shear follows sign rule S4 of `PLAN.md`: a force at the section counts, so the shear is the
//! value on the right side of that force. A positive moment sags.

use crate::float::Float;
use crate::input::{Error, check_position, check_positive, value};

/// Influence value of the upward force of support A (`x = 0`) for a unit force at `load_x`.
///
/// `(span - load_x) / span`. A support force is positive upward (sign rule S3).
///
/// # Errors
///
/// [`Error::InvalidInput`]: `"span"` is not finite or not greater than 0; `"load_x"` is not
/// finite or not in `0 <= load_x <= span`. [`Error::NoValue`]: the result is not finite (I7).
///
/// ```
/// use ricemath_beams::influence::influence_reaction_a;
/// // A unit force at midspan: support A carries one half.
/// assert_eq!(influence_reaction_a(4.0_f64, 2.0).unwrap(), 0.5);
/// ```
pub fn influence_reaction_a<T: Float>(span: T, load_x: T) -> Result<T, Error> {
    check_positive("span", span)?;
    check_position("load_x", load_x, span)?;
    value((span - load_x) / span)
}

/// Influence value of the upward force of support B (`x = span`) for a unit force at `load_x`.
///
/// `load_x / span`. A support force is positive upward (sign rule S3).
///
/// # Errors
///
/// [`Error::InvalidInput`]: `"span"` is not finite or not greater than 0; `"load_x"` is not
/// finite or not in `0 <= load_x <= span`. [`Error::NoValue`]: the result is not finite (I7).
///
/// ```
/// use ricemath_beams::influence::influence_reaction_b;
/// // A unit force at midspan: support B carries one half.
/// assert_eq!(influence_reaction_b(4.0_f64, 2.0).unwrap(), 0.5);
/// ```
pub fn influence_reaction_b<T: Float>(span: T, load_x: T) -> Result<T, Error> {
    check_positive("span", span)?;
    check_position("load_x", load_x, span)?;
    value(load_x / span)
}

/// Influence value of the shear at `section` for a unit downward force at `load_x`.
///
/// `load_x <= section`: `-(load_x / span)`; otherwise `(span - load_x) / span`. Sign rule S4:
/// the force at the section counts, so the shear there is the value on the right side.
///
/// # Errors
///
/// [`Error::InvalidInput`]: `"span"` is not finite or not greater than 0; `"section"` or
/// `"load_x"` is not finite or not in `0` to `span`. [`Error::NoValue`]: the result is not
/// finite (I7).
///
/// ```
/// use ricemath_beams::influence::influence_shear;
/// // The unit force is at the section, so the shear is the right-side value.
/// assert_eq!(influence_shear(4.0_f64, 2.0, 2.0).unwrap(), -0.5);
/// ```
pub fn influence_shear<T: Float>(span: T, section: T, load_x: T) -> Result<T, Error> {
    check_positive("span", span)?;
    check_position("section", section, span)?;
    check_position("load_x", load_x, span)?;
    let v = if load_x <= section {
        -(load_x / span)
    } else {
        (span - load_x) / span
    };
    value(v)
}

/// Influence value of the sagging moment at `section` for a unit downward force at `load_x`.
///
/// `load_x <= section`: `load_x * ((span - section) / span)`; otherwise
/// `section * ((span - load_x) / span)`. A positive moment sags (sign rule S5).
///
/// # Errors
///
/// [`Error::InvalidInput`]: `"span"` is not finite or not greater than 0; `"section"` or
/// `"load_x"` is not finite or not in `0` to `span`. [`Error::NoValue`]: the result is not
/// finite (I7).
///
/// ```
/// use ricemath_beams::influence::influence_moment;
/// // A unit force at midspan: the moment there is `span / 4`.
/// assert_eq!(influence_moment(4.0_f64, 2.0, 2.0).unwrap(), 1.0);
/// ```
pub fn influence_moment<T: Float>(span: T, section: T, load_x: T) -> Result<T, Error> {
    check_positive("span", span)?;
    check_position("section", section, span)?;
    check_position("load_x", load_x, span)?;
    let v = if load_x <= section {
        load_x * ((span - section) / span)
    } else {
        section * ((span - load_x) / span)
    };
    value(v)
}
