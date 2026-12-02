//! Influence lines of a simply supported span: the two reactions, the shear at a section and the
//! moment, deflection and slope at a section, for a unit downward force at `load_x`.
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
/// # Usage
/// For the left support of a simple span; for the right one use [`influence_reaction_b`].
/// `span > 0` and `0 <= load_x <= span`, in one length unit, `load_x` from support A. The result
/// is per unit force: multiply it by the force.
///
/// # Errors
///
/// [`Error::InvalidInput`]: `"span"` is not finite or not greater than 0; `"load_x"` is not
/// finite or not in `0 <= load_x <= span`. [`Error::NoValue`]: the result is not finite (I7).
///
/// # Examples
/// ```
/// use ricemath_beams::influence_reaction_a;
/// // A unit force at midspan: support A carries one half.
/// assert_eq!(influence_reaction_a(4.0_f64, 2.0)?, 0.5);
/// # Ok::<(), ricemath_beams::Error>(())
/// ```
///
/// # See also
/// - [`influence_reaction_b`]: the other support.
/// - [`influence_shear`]: shear at a section.
pub fn influence_reaction_a<T: Float>(span: T, load_x: T) -> Result<T, Error> {
    check_positive("span", span)?;
    check_position("load_x", load_x, span)?;
    value((span - load_x) / span)
}

/// Influence value of the upward force of support B (`x = span`) for a unit force at `load_x`.
///
/// `load_x / span`. A support force is positive upward (sign rule S3).
///
/// # Usage
/// For the right support of a simple span; for the left one use [`influence_reaction_a`].
/// `span > 0` and `0 <= load_x <= span`, in one length unit, `load_x` from support A (not from
/// B). The result is per unit force: multiply it by the force.
///
/// # Errors
///
/// [`Error::InvalidInput`]: `"span"` is not finite or not greater than 0; `"load_x"` is not
/// finite or not in `0 <= load_x <= span`. [`Error::NoValue`]: the result is not finite (I7).
///
/// # Examples
/// ```
/// use ricemath_beams::influence_reaction_b;
/// // A unit force at midspan: support B carries one half.
/// assert_eq!(influence_reaction_b(4.0_f64, 2.0)?, 0.5);
/// # Ok::<(), ricemath_beams::Error>(())
/// ```
///
/// # See also
/// - [`influence_reaction_a`]: the other support.
/// - [`influence_moment`]: moment at a section.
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
/// # Usage
/// For the shear influence line; for the moment use [`influence_moment`]. `span > 0`;
/// `section` and `load_x` are in `0..=span`, in one length unit, from support A. The order is
/// `section`, then `load_x`: do not swap them. The result is per unit force.
///
/// # Errors
///
/// [`Error::InvalidInput`]: `"span"` is not finite or not greater than 0; `"section"` or
/// `"load_x"` is not finite or not in `0` to `span`. [`Error::NoValue`]: the result is not
/// finite (I7).
///
/// # Examples
/// ```
/// use ricemath_beams::influence_shear;
/// // The unit force is at the section, so the shear is the right-side value.
/// assert_eq!(influence_shear(4.0_f64, 2.0, 2.0)?, -0.5);
/// # Ok::<(), ricemath_beams::Error>(())
/// ```
///
/// # See also
/// - [`influence_moment`]: moment at the same section.
/// - [`influence_reaction_a`]: support force.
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
/// # Usage
/// For the moment influence line of one unit force; for a train of axles use
/// [`moving_max_moment_at`](crate::moving_max_moment_at). `span > 0`; `section` and `load_x`
/// are in `0..=span`, from support A. The result is a length (moment per unit force).
///
/// # Errors
///
/// [`Error::InvalidInput`]: `"span"` is not finite or not greater than 0; `"section"` or
/// `"load_x"` is not finite or not in `0` to `span`. [`Error::NoValue`]: the result is not
/// finite (I7).
///
/// # Examples
/// ```
/// use ricemath_beams::influence_moment;
/// // A unit force at midspan: the moment there is `span / 4`.
/// assert_eq!(influence_moment(4.0_f64, 2.0, 2.0)?, 1.0);
/// # Ok::<(), ricemath_beams::Error>(())
/// ```
///
/// # See also
/// - [`influence_shear`]: shear at the same section.
/// - [`moving_max_moment_at`](crate::moving_max_moment_at): axle train, largest at a section.
/// - [`SimplePoint`](crate::SimplePoint): the full response to a point force.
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

/// Influence value of upward deflection at `section` for a unit downward force at `load_x`.
///
/// Uses the product form of [`SimplePoint`](crate::SimplePoint), with unit force (S6).
///
/// # Usage
/// `span`, `e` and `i` are finite and positive; `section` and `load_x` are in `0..=span`,
/// measured from support A. Use consistent units. Multiply the result by the force.
///
/// # Errors
/// [`Error::InvalidInput`]: invalid `span`, `section`, `load_x`, `e` or `i`, checked in
/// argument order. [`Error::NoValue`]: the result is not finite (I7).
///
/// # Examples
/// ```
/// use ricemath_beams::influence::influence_deflection;
/// assert!(influence_deflection(4.0_f64, 2.0, 2.0, 1.0, 1.0)? < 0.0);
/// # Ok::<(), ricemath_beams::Error>(())
/// ```
///
/// # See also
/// [`influence_slope`] for the derivative with respect to the section position.
pub fn influence_deflection<T: Float>(
    span: T,
    section: T,
    load_x: T,
    e: T,
    i: T,
) -> Result<T, Error> {
    let (alpha, beta, xi, distance) = deformation_inputs(span, section, load_x, e, i)?;
    let shape =
        -alpha * xi * (distance * (beta + xi) + T::from_f64(2.0) * alpha * beta) / T::from_f64(6.0);
    value(((span / e) * (span / i) * span) * shape)
}

/// Influence value of slope at `section` for a unit downward force at `load_x`.
///
/// Slope is the derivative of upward deflection, positive counterclockwise (S7).
///
/// # Usage
/// `span`, `e` and `i` are finite and positive; `section` and `load_x` are in `0..=span`,
/// measured from support A. Use consistent units. Multiply the result by the force.
///
/// # Errors
/// [`Error::InvalidInput`]: invalid `span`, `section`, `load_x`, `e` or `i`, checked in
/// argument order. [`Error::NoValue`]: the result is not finite (I7).
///
/// # Examples
/// ```
/// use ricemath_beams::influence::influence_slope;
/// assert_eq!(influence_slope(4.0_f64, 2.0, 2.0, 1.0, 1.0)?, 0.0);
/// # Ok::<(), ricemath_beams::Error>(())
/// ```
///
/// # See also
/// [`influence_deflection`] for displacement; [`influence_moment`] for bending moment.
pub fn influence_slope<T: Float>(span: T, section: T, load_x: T, e: T, i: T) -> Result<T, Error> {
    let (alpha, beta, xi, _) = deformation_inputs(span, section, load_x, e, i)?;
    let shape = alpha * (beta * (T::ONE + alpha) - T::from_f64(3.0) * xi * xi) / T::from_f64(6.0);
    let sign = if section < load_x { -T::ONE } else { T::ONE };
    value(((span / e) * (span / i)) * (sign * shape))
}

fn deformation_inputs<T: Float>(
    span: T,
    section: T,
    load_x: T,
    e: T,
    i: T,
) -> Result<(T, T, T, T), Error> {
    check_positive("span", span)?;
    check_position("section", section, span)?;
    check_position("load_x", load_x, span)?;
    check_positive("e", e)?;
    check_positive("i", i)?;
    let (alpha, beta) = (load_x / span, (span - load_x) / span);
    if section < load_x {
        Ok((beta, alpha, section / span, (load_x - section) / span))
    } else {
        Ok((
            alpha,
            beta,
            (span - section) / span,
            (section - load_x) / span,
        ))
    }
}
