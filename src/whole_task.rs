//! The whole check of one beam in one call: reactions, largest shear, extreme moment and
//! deflection, largest bending stress and the span ratio, in one record.
//!
//! The functions of the crate give each part. This module joins them for the eight standard
//! cases, so that nobody must select and join the parts.

use crate::float::Float;
use crate::uncertain::{Measured, UncertainError, check_finite};
use num_core::measured::Uncertain;
use crate::input::{Error, check_positive, check_stiffness, value};
use crate::types::{Beam, ClosedFormExtremes, Extremes, Reactions};
use crate::{
    CantileverPoint, CantileverUniform, FixedPoint, FixedUniform, ProppedPoint, ProppedUniform,
    SimplePoint, SimpleUniform, search_extremes,
};

/// One of the eight standard cases of a beam with one load.
///
/// `a` is the position of a point force from the left end and `p` is the force (downward
/// positive); `w` is the uniform load for each unit of length (downward positive). Each case
/// is made with the existing type of the same name.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub enum BeamCase<T> {
    /// [`SimplePoint`]: two simple supports, a point force.
    SimplePoint {
        /// The position of the force.
        a: T,
        /// The force.
        p: T,
    },
    /// [`SimpleUniform`]: two simple supports, a uniform load.
    SimpleUniform {
        /// The uniform load.
        w: T,
    },
    /// [`CantileverPoint`]: fixed at `x = 0`, free end, a point force.
    CantileverPoint {
        /// The position of the force.
        a: T,
        /// The force.
        p: T,
    },
    /// [`CantileverUniform`]: fixed at `x = 0`, free end, a uniform load.
    CantileverUniform {
        /// The uniform load.
        w: T,
    },
    /// [`FixedPoint`]: fixed at both ends, a point force.
    FixedPoint {
        /// The position of the force.
        a: T,
        /// The force.
        p: T,
    },
    /// [`FixedUniform`]: fixed at both ends, a uniform load.
    FixedUniform {
        /// The uniform load.
        w: T,
    },
    /// [`ProppedPoint`]: fixed at `x = 0`, simple support at `x = length`, a point force.
    ProppedPoint {
        /// The position of the force.
        a: T,
        /// The force.
        p: T,
    },
    /// [`ProppedUniform`]: fixed at `x = 0`, simple support at `x = length`, a uniform load.
    ProppedUniform {
        /// The uniform load.
        w: T,
    },
}

/// The result of [`beam_check`]: a calculation, not a design check.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BeamCheck<T> {
    /// The support reactions.
    pub reactions: Reactions<T>,
    /// The largest absolute value of the shear force (at a support for these cases).
    pub largest_shear: T,
    /// The moment and the deflection with the largest absolute value, with their positions.
    pub extremes: Extremes<T>,
    /// The largest bending stress, as an absolute value: `|moment| * extreme_fibre / i`.
    pub stress: T,
    /// `length / |deflection|`; `None` when the deflection is 0.
    pub span_ratio: Option<T>,
}

fn rename(err: Error) -> Error {
    match err {
        Error::InvalidInput {
            name: "span",
            reason,
        } => Error::InvalidInput {
            name: "length",
            reason,
        },
        other => other,
    }
}

fn finish<T: Float>(
    length: T,
    reactions: Reactions<T>,
    load: T,
    extremes: Extremes<T>,
    i: T,
    fibre: T,
) -> Result<BeamCheck<T>, Error> {
    let v0 = reactions.force_a.abs();
    let v1 = (reactions.force_a - load).abs();
    let largest_shear = value(if v1 > v0 { v1 } else { v0 })?;
    let stress = value(extremes.moment.value.abs() * fibre / i)?;
    let defl = extremes.deflection.value.abs();
    let span_ratio = if defl > T::ZERO {
        Some(value(length / defl)?)
    } else {
        None
    };
    Ok(BeamCheck {
        reactions,
        largest_shear,
        extremes,
        stress,
        span_ratio,
    })
}

fn closed<T: Float, B: ClosedFormExtremes<T>>(
    beam: &B,
    load: T,
    (e, i, fibre): (T, T, T),
) -> Result<BeamCheck<T>, Error> {
    let reactions = beam.reactions()?;
    let extremes = beam.extremes(e, i)?;
    finish(beam.length(), reactions, load, extremes, i, fibre)
}

/// Reactions, largest shear, extreme moment and deflection, largest bending stress and span
/// ratio of one beam in one call.
///
/// # Usage
/// The crate has no units: use one set for all inputs, for example N, m and Pa. `length` in m,
/// `case` loads in N (a point force `p`, position `a` in m) or N/m (`w`), `e` in Pa, `i` in
/// m⁴ and `extreme_fibre` (the distance from the neutral axis to the outer edge) in m, above 0.
/// A downward load gives a negative deflection (sign rules S1 to S7 of `PLAN.md`). The largest
/// shear is the larger of `|V|` at `x = 0` and just before `x = length`, from the reactions and
/// the load. The result is a calculation, not a design check: it has no permitted stress and no
/// safety factor.
///
/// # Errors
///
/// - [`Error::InvalidInput`] with the name `"length"`, then the names of the case (`"a"`, `"p"`
///   or `"w"`), then `"e"`, `"i"`, `"extreme_fibre"`: not finite, or outside the range of the
///   input.
/// - [`Error::NoValue`]: a result is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_beams::whole_task::{beam_check, BeamCase};
/// // 6 m simple span, 10000 N/m, e = 210e9 Pa, i = 8.356e-5 m^4, edge 0.15 m.
/// let c = beam_check(6.0_f64, BeamCase::SimpleUniform { w: 10000.0 }, 210e9, 8.356e-5, 0.15)
///     .unwrap();
/// assert_eq!(c.reactions.force_a, 30000.0);
/// assert!((c.extremes.moment.value - 45000.0).abs() < 1e-6);
/// assert!(c.extremes.deflection.value < 0.0);
/// assert!((c.stress / 80780277.6448 - 1.0).abs() < 1e-9);
/// ```
///
/// A measured input: build the beam with `SimplePoint::new_u` and read `reactions_u` and
/// `extremes_u` of the measured beam types in [`crate::uncertain`].
///
/// # See also
/// [`crate::Beam::reactions`], [`crate::ClosedFormExtremes::extremes`], [`crate::search_extremes`].
///
/// # References
///
/// Method: `docs/methods/whole_task.md#beam_check`.
/// Source: not complete yet; the function is in docs/missing-citations.txt.
pub fn beam_check<T: Float>(
    length: T,
    case: BeamCase<T>,
    e: T,
    i: T,
    extreme_fibre: T,
) -> Result<BeamCheck<T>, Error> {
    let l = length;
    // The case is built first (length, then the load), then e, i and the fibre distance.
    let (beam_load, built) = match case {
        BeamCase::SimplePoint { a, p } => (p, Built::SimplePoint(SimplePoint::new(l, a, p))),
        BeamCase::SimpleUniform { w } => (w * l, Built::SimpleUniform(SimpleUniform::new(l, w))),
        BeamCase::CantileverPoint { a, p } => {
            (p, Built::CantileverPoint(CantileverPoint::new(l, a, p)))
        }
        BeamCase::CantileverUniform { w } => (
            w * l,
            Built::CantileverUniform(CantileverUniform::new(l, w)),
        ),
        BeamCase::FixedPoint { a, p } => (p, Built::FixedPoint(FixedPoint::new(l, a, p))),
        BeamCase::FixedUniform { w } => (w * l, Built::FixedUniform(FixedUniform::new(l, w))),
        BeamCase::ProppedPoint { a, p } => (p, Built::ProppedPoint(ProppedPoint::new(l, a, p))),
        BeamCase::ProppedUniform { w } => (w * l, Built::ProppedUniform(ProppedUniform::new(l, w))),
    };
    let built = built.ok().map_err(rename)?;
    check_stiffness(e, i)?;
    check_positive("extreme_fibre", extreme_fibre)?;
    let load = value(beam_load)?;
    let k = (e, i, extreme_fibre);
    match built {
        Ok3::SimplePoint(b) => closed(&b, load, k),
        Ok3::SimpleUniform(b) => closed(&b, load, k),
        Ok3::CantileverPoint(b) => closed(&b, load, k),
        Ok3::CantileverUniform(b) => closed(&b, load, k),
        Ok3::FixedPoint(b) => closed(&b, load, k),
        Ok3::FixedUniform(b) => closed(&b, load, k),
        Ok3::ProppedUniform(b) => closed(&b, load, k),
        Ok3::ProppedPoint(b) => {
            let reactions = b.reactions()?;
            let extremes = search_extremes(&b, e, i, &[])?;
            finish(l, reactions, load, extremes, i, extreme_fibre)
        }
    }
}

enum Built<T> {
    SimplePoint(Result<SimplePoint<T>, Error>),
    SimpleUniform(Result<SimpleUniform<T>, Error>),
    CantileverPoint(Result<CantileverPoint<T>, Error>),
    CantileverUniform(Result<CantileverUniform<T>, Error>),
    FixedPoint(Result<FixedPoint<T>, Error>),
    FixedUniform(Result<FixedUniform<T>, Error>),
    ProppedPoint(Result<ProppedPoint<T>, Error>),
    ProppedUniform(Result<ProppedUniform<T>, Error>),
}

enum Ok3<T> {
    SimplePoint(SimplePoint<T>),
    SimpleUniform(SimpleUniform<T>),
    CantileverPoint(CantileverPoint<T>),
    CantileverUniform(CantileverUniform<T>),
    FixedPoint(FixedPoint<T>),
    FixedUniform(FixedUniform<T>),
    ProppedPoint(ProppedPoint<T>),
    ProppedUniform(ProppedUniform<T>),
}

impl<T> Built<T> {
    fn ok(self) -> Result<Ok3<T>, Error> {
        Ok(match self {
            Self::SimplePoint(r) => Ok3::SimplePoint(r?),
            Self::SimpleUniform(r) => Ok3::SimpleUniform(r?),
            Self::CantileverPoint(r) => Ok3::CantileverPoint(r?),
            Self::CantileverUniform(r) => Ok3::CantileverUniform(r?),
            Self::FixedPoint(r) => Ok3::FixedPoint(r?),
            Self::FixedUniform(r) => Ok3::FixedUniform(r?),
            Self::ProppedPoint(r) => Ok3::ProppedPoint(r?),
            Self::ProppedUniform(r) => Ok3::ProppedUniform(r?),
        })
    }
}

#[rustfmt::skip]
#[path = "generated/whole_task.rs"]
mod forms;
pub use forms::*;

/// The result of [`beam_check_u`]: each number of [`BeamCheck`] with a standard deviation.
///
/// The values are the plain results of [`beam_check`], bit for bit.
#[must_use]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BeamCheckU<T> {
    /// Force of support A.
    pub force_a: Uncertain<T>,
    /// Force of support B.
    pub force_b: Uncertain<T>,
    /// Moment at support A.
    pub moment_a: Uncertain<T>,
    /// Moment at support B.
    pub moment_b: Uncertain<T>,
    /// The largest absolute shear force.
    pub largest_shear: Uncertain<T>,
    /// The moment with the largest absolute value.
    pub moment: Uncertain<T>,
    /// The position of that moment.
    pub moment_x: Uncertain<T>,
    /// The deflection with the largest absolute value.
    pub deflection: Uncertain<T>,
    /// The position of that deflection.
    pub deflection_x: Uncertain<T>,
    /// The largest bending stress.
    pub stress: Uncertain<T>,
    /// `length / |deflection|`; `None` when the deflection is 0.
    pub span_ratio: Option<Uncertain<T>>,
}

const CHECK_NAMES: [&str; 6] = ["length", "a", "p", "e", "i", "extreme_fibre"];

fn case_from_slots(kind: usize, a: f64, p: f64) -> BeamCase<f64> {
    match kind {
        0 => BeamCase::SimplePoint { a, p },
        1 => BeamCase::SimpleUniform { w: p },
        2 => BeamCase::CantileverPoint { a, p },
        3 => BeamCase::CantileverUniform { w: p },
        4 => BeamCase::FixedPoint { a, p },
        5 => BeamCase::FixedUniform { w: p },
        6 => BeamCase::ProppedPoint { a, p },
        _ => BeamCase::ProppedUniform { w: p },
    }
}

fn check_numbers(c: &BeamCheck<f64>) -> [f64; 11] {
    [
        c.reactions.force_a,
        c.reactions.force_b,
        c.reactions.moment_a,
        c.reactions.moment_b,
        c.largest_shear,
        c.extremes.moment.value,
        c.extremes.moment.x,
        c.extremes.deflection.value,
        c.extremes.deflection.x,
        c.stress,
        c.span_ratio.unwrap_or(0.0),
    ]
}

/// [`beam_check`] for measured inputs: each result has a standard deviation.
///
/// # Usage
/// First-order propagation for independent inputs, `s^2 = sum (df/dx_i s_i)^2`, with the slopes
/// by central differences. The value of each result is the plain result of [`beam_check`].
/// The unit of each standard deviation is the unit of its result.
///
/// # Errors
/// [`UncertainError::Nominal`] for a plain error, [`UncertainError::InvalidInput`] for a value
/// that is not finite, or when a result has no single finite slope (a corner, a step or an
/// edge of the range, for example the position of an extreme that moves by a jump).
///
/// # Examples
///
/// ```
/// use ricemath_beams::uncertain::Measured;
/// use ricemath_beams::whole_task::{beam_check_u, BeamCase};
/// let c = beam_check_u(
///     Measured::new(6.0_f64, 0.01)?,
///     BeamCase::SimpleUniform { w: Measured::new(10000.0, 100.0)? },
///     Measured::exact(210e9),
///     Measured::exact(8.356e-5),
///     Measured::exact(0.15),
/// )?;
/// assert_eq!(c.force_a.value, 30000.0);
/// assert!(c.force_a.std_dev > 0.0);
/// # Ok::<(), ricemath_beams::uncertain::UncertainError>(())
/// ```
///
/// # See also
/// [`beam_check`].
///
/// # References
///
/// Method: `docs/methods/whole_task.md#beam_check_u`.
/// Source: not complete yet; the function is in docs/missing-citations.txt.
pub fn beam_check_u<T: Float>(
    length: Measured<T>,
    case: BeamCase<Measured<T>>,
    e: Measured<T>,
    i: Measured<T>,
    extreme_fibre: Measured<T>,
) -> Result<BeamCheckU<T>, UncertainError> {
    let (kind, a, p) = match case {
        BeamCase::SimplePoint { a, p } => (0, Some(a), p),
        BeamCase::SimpleUniform { w } => (1, None, w),
        BeamCase::CantileverPoint { a, p } => (2, Some(a), p),
        BeamCase::CantileverUniform { w } => (3, None, w),
        BeamCase::FixedPoint { a, p } => (4, Some(a), p),
        BeamCase::FixedUniform { w } => (5, None, w),
        BeamCase::ProppedPoint { a, p } => (6, Some(a), p),
        BeamCase::ProppedUniform { w } => (7, None, w),
    };
    let inputs = [length, a.unwrap_or(length), p, e, i, extreme_fibre];
    check_finite(&inputs)?;
    let (a, a_std) = a.map_or((T::ZERO, 0.0), |m| (m.value(), m.std_dev().to_f64()));
    let plain_case = case_from_slots(kind, 0.0, 0.0);
    let plain_case = match plain_case {
        BeamCase::SimplePoint { .. } => BeamCase::SimplePoint {
            a,
            p: p.value(),
        },
        BeamCase::SimpleUniform { .. } => BeamCase::SimpleUniform { w: p.value() },
        BeamCase::CantileverPoint { .. } => BeamCase::CantileverPoint {
            a,
            p: p.value(),
        },
        BeamCase::CantileverUniform { .. } => BeamCase::CantileverUniform { w: p.value() },
        BeamCase::FixedPoint { .. } => BeamCase::FixedPoint {
            a,
            p: p.value(),
        },
        BeamCase::FixedUniform { .. } => BeamCase::FixedUniform { w: p.value() },
        BeamCase::ProppedPoint { .. } => BeamCase::ProppedPoint {
            a,
            p: p.value(),
        },
        _ => BeamCase::ProppedUniform { w: p.value() },
    };
    let plain = beam_check(
        length.value(),
        plain_case,
        e.value(),
        i.value(),
        extreme_fibre.value(),
    )?;
    let mut x = inputs.map(|m| m.value().to_f64());
    let mut u = inputs.map(|m| m.std_dev().to_f64());
    x[1] = a.to_f64();
    u[1] = a_std;
    let f = |v: &[f64; 6]| {
        let c = case_from_slots(kind, v[1], v[2]);
        beam_check(v[0], c, v[3], v[4], v[5])
            .ok()
            .map(|r| check_numbers(&r))
    };
    let (s, warning) = crate::numeric_slope::std_devs(f, &CHECK_NAMES, &x, &u)?;
    let make = |value: T, k: usize| Uncertain {
        value,
        std_dev: T::from_f64(s[k]),
        warning,
    };
    Ok(BeamCheckU {
        force_a: make(plain.reactions.force_a, 0),
        force_b: make(plain.reactions.force_b, 1),
        moment_a: make(plain.reactions.moment_a, 2),
        moment_b: make(plain.reactions.moment_b, 3),
        largest_shear: make(plain.largest_shear, 4),
        moment: make(plain.extremes.moment.value, 5),
        moment_x: make(plain.extremes.moment.x, 6),
        deflection: make(plain.extremes.deflection.value, 7),
        deflection_x: make(plain.extremes.deflection.x, 8),
        stress: make(plain.stress, 9),
        span_ratio: plain.span_ratio.map(|r| make(r, 10)),
    })
}

#[cfg(test)]
mod uncertain_tests {
    use super::*;

    #[test]
    fn simple_uniform_matches_the_analytic_derivative() {
        let c = beam_check_u(
            Measured::new(6.0_f64, 0.01).unwrap(),
            BeamCase::SimpleUniform {
                w: Measured::new(10000.0, 100.0).unwrap(),
            },
            Measured::exact(210e9),
            Measured::exact(8.356e-5),
            Measured::exact(0.15),
        )
        .unwrap();
        let plain = beam_check(
            6.0_f64,
            BeamCase::SimpleUniform { w: 10000.0 },
            210e9,
            8.356e-5,
            0.15,
        )
        .unwrap();
        assert_eq!(c.force_a.value.to_bits(), plain.reactions.force_a.to_bits());
        // force_a = w l / 2: d/dw = l / 2 = 3, d/dl = w / 2 = 5000.
        let expect = libm::hypot(3.0 * 100.0, 5000.0 * 0.01);
        assert!((c.force_a.std_dev / expect - 1.0).abs() < 1e-6);
        // moment = w l^2 / 8: d/dw = 4.5, d/dl = w l / 4 = 15000.
        let expect = libm::hypot(4.5 * 100.0, 15000.0 * 0.01);
        assert!((c.moment.std_dev / expect - 1.0).abs() < 1e-6);
    }
}
