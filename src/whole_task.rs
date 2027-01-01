//! The whole check of one beam in one call: reactions, largest shear, extreme moment and
//! deflection, largest bending stress and the span ratio, in one record.
//!
//! The functions of the crate give each part. This module joins them for the eight standard
//! cases, so that nobody must select and join the parts.

use crate::float::Float;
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
