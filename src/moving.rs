//! Moving loads on a simply supported span. Axle 0 is at `front`; each later axle
//! trails it by the sum of the preceding spacings. Axles outside the span carry no load.

use crate::input::{check_len, check_non_negative, check_position, check_positive, value};
use crate::{Error, Float, MovingMoment};

fn check_train<T: Float>(axles: &[T], spacings: &[T]) -> Result<(), Error> {
    if axles.is_empty() {
        return Err(Error::InvalidInput {
            name: "axles",
            reason: "must contain at least one axle",
        });
    }
    for &p in axles {
        check_non_negative("axles", p)?;
    }
    check_len("spacings", spacings, axles.len() - 1)?;
    for &s in spacings {
        check_positive("spacings", s)?;
    }
    Ok(())
}

fn unit_moment<T: Float>(span: T, section: T, load_x: T) -> T {
    if load_x <= section {
        load_x * ((span - section) / span)
    } else {
        section * ((span - load_x) / span)
    }
}

fn offset<T: Float>(spacings: &[T], k: usize) -> T {
    let mut sum = T::ZERO;
    for &s in spacings.iter().take(k) {
        sum = sum + s;
    }
    sum
}

fn keep_best<T: Float>(best: &mut Option<MovingMoment<T>>, candidate: MovingMoment<T>) {
    let replace = match best {
        None => true,
        Some(b) => {
            candidate.value > b.value || (candidate.value == b.value && candidate.front < b.front)
        }
    };
    if replace {
        *best = Some(candidate);
    }
}

fn checked<T: Float>(m: MovingMoment<T>) -> Result<MovingMoment<T>, Error> {
    Ok(MovingMoment {
        value: value(m.value)?,
        section: value(m.section)?,
        front: value(m.front)?,
    })
}

/// Largest bending moment at `section` as the train crosses the span.
/// Use it to check one place of a bridge under a truck.
///
/// The train needs at least one finite, nonnegative axle load and one finite,
/// positive spacing between each pair. Candidates put each axle at the section;
/// equal moments keep the smaller front position.
///
/// # Usage
/// For one chosen section; for the largest over the whole span use [`moving_max_moment`].
/// `span > 0`, `0 <= section <= span`; `axles[0]` is the front axle, loads are forces at least
/// 0; `spacings` are lengths above 0 between neighbours, one fewer than the axles. Do not give
/// spacings as positions from the front axle.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for an invalid span, section, axle (also an empty train) or
/// spacing, [`Error::LengthMismatch`] for the spacing count, or [`Error::NoValue`] for
/// a nonfinite result. Inputs are checked in argument order.
///
/// # Examples
/// ```
/// use ricemath_beams::moving_max_moment_at;
/// let m = moving_max_moment_at(30.0, 15.0, &[10.0], &[])?;
/// assert_eq!((m.value, m.section, m.front), (75.0, 15.0, 15.0));
/// # Ok::<(), ricemath_beams::Error>(())
/// ```
///
/// # How it fits
/// A train of [axle](https://en.wikipedia.org/wiki/Axle) forces is the load. Each axle uses the
/// idea of [`crate::influence_moment`].
///
/// # See also
/// - [`moving_max_moment`]: absolute largest moment of the span.
/// - [`influence_moment`](crate::influence_moment): one unit force at a given position.
///
/// # References
///
/// Method: `docs/methods/moving.md#moving_max_moment_at`.
/// Source: not complete yet; the function is in docs/missing-citations.txt.
pub fn moving_max_moment_at<T: Float>(
    span: T,
    section: T,
    axles: &[T],
    spacings: &[T],
) -> Result<MovingMoment<T>, Error> {
    check_positive("span", span)?;
    check_position("section", section, span)?;
    check_train(axles, spacings)?;
    let mut best = None;
    for k in 0..axles.len() {
        let front = section + offset(spacings, k);
        let mut moment = T::ZERO;
        for (q, &p) in axles.iter().enumerate() {
            let x = front - offset(spacings, q);
            if x >= T::ZERO && x <= span {
                moment = moment + p * unit_moment(span, section, x);
            }
        }
        keep_best(
            &mut best,
            MovingMoment {
                value: moment,
                section,
                front,
            },
        );
    }
    // The train check guarantees at least one candidate.
    checked(best.ok_or(Error::NoValue {
        reason: "no candidate front",
    })?)
}

/// Largest bending moment anywhere on the span as the train crosses it.
/// Use it to find the worst moment anywhere on the span, and where it is.
///
/// The train needs at least one finite, nonnegative axle load and finite,
/// positive spacings between axles. For each consecutive group on the span,
/// candidates center each axle and the group resultant about midspan, clamped
/// to the group's feasible fronts. Equal moments keep the smaller front;
/// an all-zero train returns zero in every field.
///
/// # Usage
/// For the largest moment anywhere; for a chosen section use [`moving_max_moment_at`].
/// `span > 0`; `axles` are forces at least 0, front first; `spacings` are lengths above 0, one
/// fewer than the axles. The answer is not always at midspan: read `section`.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for an invalid span, axle (also an empty train) or spacing,
/// [`Error::LengthMismatch`] for the spacing count, or [`Error::NoValue`] for
/// a nonfinite result. Inputs are checked in argument order.
///
/// # Examples
/// ```
/// use ricemath_beams::moving_max_moment;
/// let m = moving_max_moment(30.0, &[10.0], &[])?;
/// assert_eq!((m.value, m.section, m.front), (75.0, 15.0, 15.0));
/// # Ok::<(), ricemath_beams::Error>(())
/// ```
///
/// # How it fits
/// A train of [axle](https://en.wikipedia.org/wiki/Axle) forces is the load. Each axle uses the
/// idea of [`crate::influence_moment`].
///
/// # See also
/// - [`moving_max_moment_at`]: largest moment at one section.
/// - [`influence_moment`](crate::influence_moment): the influence ordinate used for each axle.
///
/// # References
///
/// Method: `docs/methods/moving.md#moving_max_moment`.
/// Source: not complete yet; the function is in docs/missing-citations.txt.
pub fn moving_max_moment<T: Float>(
    span: T,
    axles: &[T],
    spacings: &[T],
) -> Result<MovingMoment<T>, Error> {
    check_positive("span", span)?;
    check_train(axles, spacings)?;
    let mut best = None;
    for i in 0..axles.len() {
        for j in i..axles.len() {
            let mut lo = offset(spacings, j);
            if i > 0 {
                let bound = span + offset(spacings, i - 1);
                if bound > lo {
                    lo = bound;
                }
            }
            let mut hi = span + offset(spacings, i);
            if j < axles.len() - 1 {
                let bound = offset(spacings, j + 1);
                if bound < hi {
                    hi = bound;
                }
            }
            if lo > hi {
                continue;
            }
            let mut w = T::ZERO;
            let mut wo = T::ZERO;
            for (q, &p) in axles.iter().enumerate().take(j + 1).skip(i) {
                w = w + p;
                wo = wo + p * offset(spacings, q);
            }
            if w <= T::ZERO {
                continue;
            }
            let cg = wo / w;
            for k in i..=j {
                let axle_offset = offset(spacings, k);
                let sum = span + axle_offset + cg;
                let two = T::from_f64(2.0);
                // Scale before addition if the numerator overflows but its half is finite.
                let mut front = if sum.is_finite() {
                    sum / two
                } else {
                    span / two + axle_offset / two + cg / two
                };
                front = if front < lo {
                    lo
                } else if front > hi {
                    hi
                } else {
                    front
                };
                let section = front - offset(spacings, k);
                let mut moment = T::ZERO;
                for (q, &p) in axles.iter().enumerate().take(j + 1).skip(i) {
                    moment = moment + p * unit_moment(span, section, front - offset(spacings, q));
                }
                keep_best(
                    &mut best,
                    MovingMoment {
                        value: moment,
                        section,
                        front,
                    },
                );
            }
        }
    }
    checked(best.unwrap_or(MovingMoment {
        value: T::ZERO,
        section: T::ZERO,
        front: T::ZERO,
    }))
}

#[rustfmt::skip]
#[path = "generated/moving.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::keep_best;
    use crate::MovingMoment;

    #[test]
    fn ties_keep_the_earlier_front_and_identical_front_keeps_the_section() {
        // Given an incumbent, when a candidate arrives, then only a larger value
        // or an equal value at a strictly earlier front replaces it.
        for (value, front, replace) in [
            (4.0, 3.0, false),
            (4.0, 1.0, false),
            (5.0, 3.0, false),
            (5.0, 2.0, false),
            (5.0, 1.0, true),
            (6.0, 3.0, true),
        ] {
            let incumbent = MovingMoment {
                value: 5.0_f64,
                section: 7.0,
                front: 2.0,
            };
            let candidate = MovingMoment {
                value,
                section: 9.0,
                front,
            };
            let mut best = Some(incumbent);
            keep_best(&mut best, candidate);
            let expected = if replace { candidate } else { incumbent };
            let actual = best.unwrap();
            assert_eq!(actual.value.to_bits(), expected.value.to_bits());
            assert_eq!(actual.front.to_bits(), expected.front.to_bits());
            assert_eq!(actual.section.to_bits(), expected.section.to_bits());
        }
    }
}
