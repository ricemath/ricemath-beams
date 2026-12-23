//! The shared types of the crate: the results, the loads, the support pairs and the two
//! beam traits.
//!
//! Design points B2, B4, B5 and B6 and the sign rules S1 to S7 (`PLAN.md`). In short: `x` is
//! measured from the left end; a positive force and a positive distributed load act downward;
//! a positive couple acts clockwise; a reaction force is positive upward; a positive moment
//! is a sagging moment; the shear is `dM/dx`; a positive deflection is upward and the slope
//! is its derivative.

use crate::float::Float;
use crate::input::Error;

fn no_value() -> Error {
    Error::NoValue {
        reason: "a result is not finite in the type",
    }
}

/// The state of a beam at one position `x`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Response<T> {
    /// The shear force `V = dM/dx`. At a point force it is the value on the right side.
    pub shear: T,
    /// The bending moment `M` (sagging positive). At a couple it is the value on the right side.
    pub moment: T,
    /// The slope `d deflection / dx` (radians, small angles; counterclockwise positive).
    pub slope: T,
    /// The deflection (upward positive: a downward load on a simple span gives a negative value).
    pub deflection: T,
}

/// The support reactions of a beam with a support A (the left one, at `x = 0`) and at most
/// one more support B.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reactions<T> {
    /// The force of support A (upward positive).
    pub force_a: T,
    /// The force of support B (upward positive); 0 when the beam has no support B.
    pub force_b: T,
    /// The bending moment of the beam at a fixed support A (sagging positive, so a downward
    /// load gives a negative value); 0 at a simple support.
    pub moment_a: T,
    /// The bending moment of the beam at a fixed support B; 0 at a simple support and at a
    /// free end.
    pub moment_b: T,
}

/// One extreme value and its position.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Extreme<T> {
    /// The value with the largest absolute value (it keeps its sign).
    pub value: T,
    /// The position of that value. When two positions have the same largest absolute value,
    /// it is the smaller one.
    pub x: T,
}

/// The largest bending moment and the largest deflection of a beam.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Extremes<T> {
    /// The bending moment with the largest absolute value. The value on each side of an
    /// applied couple counts.
    pub moment: Extreme<T>,
    /// The deflection with the largest absolute value.
    pub deflection: Extreme<T>,
}

/// The support pair of one span, for the superposition engine. The first word is the left
/// end (`x = 0`), the second word is the right end (`x = length`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Supports {
    /// A simple support at each end.
    SimpleSimple,
    /// Fixed at the left end, free at the right end (a cantilever).
    FixedFree,
    /// Fixed at each end.
    FixedFixed,
    /// Fixed at the left end, a simple support at the right end (a propped cantilever).
    FixedSimple,
}

/// One load on a span, for the superposition engine.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Load<T> {
    /// A point force `p` (downward positive) at the position `a`.
    Point {
        /// The position.
        a: T,
        /// The force.
        p: T,
    },
    /// A couple `m` (clockwise positive) at the position `a`.
    Couple {
        /// The position.
        a: T,
        /// The couple.
        m: T,
    },
    /// A distributed load (downward positive, force for each unit of length) from `a1` to
    /// `a2`, with the intensity `w1` at `a1` and `w2` at `a2` and a straight line between.
    Distributed {
        /// The start position.
        a1: T,
        /// The end position, greater than `a1`.
        a2: T,
        /// The intensity at `a1`.
        w1: T,
        /// The intensity at `a2`.
        w2: T,
    },
}

/// The largest bending moment that a train of axle loads gives.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MovingMoment<T> {
    /// The bending moment.
    pub value: T,
    /// The position of the section that has this moment.
    pub section: T,
    /// The position of the first axle of the train for this moment.
    pub front: T,
}

/// One span of a continuous beam with its loads: a uniform load on the full span and one
/// point force.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpanLoad<T> {
    /// The span length, greater than 0.
    pub length: T,
    /// The uniform load on the full span (downward positive).
    pub w: T,
    /// The point force (downward positive); 0 for no point force.
    pub p: T,
    /// The position of the point force from the left support of the span, `0 <= a <= length`.
    pub a: T,
}

/// The bending moments and the shear forces at the two ends of one span of a continuous beam.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpanEnds<T> {
    /// The bending moment at the left support of the span.
    pub moment_left: T,
    /// The bending moment at the right support of the span.
    pub moment_right: T,
    /// The shear force just right of the left support.
    pub shear_left: T,
    /// The shear force just left of the right support.
    pub shear_right: T,
}

/// A loaded beam: its length, its support reactions and its state at a position.
///
/// Every beam type of the crate implements this trait, so one test helper and the search for
/// extreme values work for all of them.
pub trait Beam<T: Float> {
    /// The total length of the beam. The positions of the beam are `0 <= x <= length`.
    ///
    /// # How it fits
    /// For a beam with an overhang the length includes the overhang. Check a position
    /// against it before you call [`Beam::at`]. The other readers are [`Beam::reactions`] and
    /// [`ClosedFormExtremes::extremes`].
    fn length(&self) -> T;

    /// The support reactions: the forces (and, at fixed ends, the moments) with which the
    /// supports push back on the beam. Use it to size a post or a bolt.
    ///
    /// # How it fits
    /// Make a beam first, for example with [`crate::SimplePoint`] or [`crate::LoadedBeam`]. The
    /// forces follow the statics of the beam type, with [Euler-Bernoulli beam theory](https://en.wikipedia.org/wiki/Euler%E2%80%93Bernoulli_beam_theory) for the bend. For the state
    /// inside the beam, use [`Beam::at`].
    ///
    /// # Errors
    ///
    /// [`Error::NoValue`]: a reaction is not finite in the type.
    fn reactions(&self) -> Result<Reactions<T>, Error>;

    /// Shear, moment, slope and deflection at the position `x`, for the modulus of
    /// elasticity `e` and the second moment of area `i` (constant along the beam).
    /// Use it to draw the diagrams of a beam.
    ///
    /// # How it fits
    /// The [shear force](https://en.wikipedia.org/wiki/Shear_force) is the rate at which the [bending moment](https://en.wikipedia.org/wiki/Bending_moment)
    /// changes (`V = dM/dx`), and the slope is the rate at which the
    /// [deflection](https://en.wikipedia.org/wiki/Deflection_(engineering)) changes. For the peaks use
    /// [`ClosedFormExtremes::extremes`] or [`crate::search_extremes`].
    ///
    /// # Errors
    ///
    /// - [`Error::InvalidInput`] with the name `"x"`: `x` is not finite or not in
    ///   `0 <= x <= length`; `"e"` or `"i"`: not finite or not greater than 0.
    /// - [`Error::NoValue`]: a result is not finite in the type.
    fn at(&self, x: T, e: T, i: T) -> Result<Response<T>, Error>;
}

/// A beam type whose largest moment and largest deflection have a closed form.
pub trait ClosedFormExtremes<T: Float>: Beam<T> {
    /// The largest bending moment and the largest deflection, each with its position.
    /// The result comes from a formula, not from a search.
    ///
    /// # How it fits
    /// Types without this method (for example [`crate::ProppedPoint`] and
    /// [`crate::LoadedBeam`]) use [`crate::search_extremes`] instead. To read one place, use
    /// [`Beam::at`].
    ///
    /// # Errors
    ///
    /// - [`Error::InvalidInput`] with the name `"e"` or `"i"`: not finite or not greater than 0.
    /// - [`Error::NoValue`]: a result is not finite in the type.
    fn extremes(&self, e: T, i: T) -> Result<Extremes<T>, Error>;
}

impl<T: Float> Response<T> {
    /// Rule I7: every field is finite, else [`Error::NoValue`].
    pub(crate) fn checked(self) -> Result<Self, Error> {
        if self.shear.is_finite()
            && self.moment.is_finite()
            && self.slope.is_finite()
            && self.deflection.is_finite()
        {
            Ok(self)
        } else {
            Err(no_value())
        }
    }
}

impl<T: Float> Reactions<T> {
    /// Rule I7: every field is finite, else [`Error::NoValue`].
    pub(crate) fn checked(self) -> Result<Self, Error> {
        if self.force_a.is_finite()
            && self.force_b.is_finite()
            && self.moment_a.is_finite()
            && self.moment_b.is_finite()
        {
            Ok(self)
        } else {
            Err(no_value())
        }
    }
}

impl<T: Float> Extremes<T> {
    /// Rule I7: every field is finite, else [`Error::NoValue`].
    pub(crate) fn checked(self) -> Result<Self, Error> {
        if self.moment.value.is_finite()
            && self.moment.x.is_finite()
            && self.deflection.value.is_finite()
            && self.deflection.x.is_finite()
        {
            Ok(self)
        } else {
            Err(no_value())
        }
    }
}

/// Design point B5: the factor of each quantity. A formula multiplies each factor by a
/// shape value that it computes from ratios (`x / L`, `a / L`), so no function forms `L^3`,
/// `L^4` or `E * I`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Factors<T> {
    /// The factor of the shear: a force.
    pub(crate) force: T,
    /// The factor of the moment: `force * length`.
    pub(crate) moment: T,
    /// The factor of the slope: `(moment / e) * (length / i)`.
    pub(crate) slope: T,
    /// The factor of the deflection: `slope * length`.
    pub(crate) deflection: T,
}

impl<T: Float> Factors<T> {
    /// The factors from a force `f` (a point force, or a distributed load times a length).
    pub(crate) fn from_force(f: T, length: T, e: T, i: T) -> Self {
        let moment = f * length;
        let slope = (moment / e) * (length / i);
        Self {
            force: f,
            moment,
            slope,
            deflection: slope * length,
        }
    }

    /// The factors from a moment `m` (a couple, an end moment).
    pub(crate) fn from_moment(m: T, length: T, e: T, i: T) -> Self {
        let slope = (m / e) * (length / i);
        Self {
            force: m / length,
            moment: m,
            slope,
            deflection: slope * length,
        }
    }

    /// The response from the four shape values (shear, moment, slope, deflection).
    pub(crate) fn response(&self, v: T, m: T, t: T, d: T) -> Result<Response<T>, Error> {
        Response {
            shear: self.force * v,
            moment: self.moment * m,
            slope: self.slope * t,
            deflection: self.deflection * d,
        }
        .checked()
    }
}

#[cfg(test)]
mod tests {
    use super::{Extreme, Extremes, Factors, Reactions, Response};
    use crate::input::Error;

    #[test]
    fn factors_and_checks() {
        let f = Factors::from_force(2.0_f64, 4.0, 8.0, 0.5);
        assert_eq!(
            (f.force, f.moment, f.slope, f.deflection),
            (2.0, 8.0, 8.0, 32.0)
        );
        let m = Factors::from_moment(8.0_f64, 4.0, 8.0, 0.5);
        assert_eq!(
            (m.force, m.moment, m.slope, m.deflection),
            (2.0, 8.0, 8.0, 32.0)
        );
        let r = f.response(1.0, 0.5, 0.25, -0.125).unwrap();
        assert_eq!(
            (r.shear, r.moment, r.slope, r.deflection),
            (2.0, 4.0, 2.0, -4.0)
        );
        // The factors do not form L^4: a span of 1e10 does not overflow f32.
        let big = Factors::from_force(1.0_f32, 1e10, 1e15, 1e15);
        assert!(big.deflection.is_finite() && big.deflection > 0.5);
        let over = Factors::from_force(1e30_f32, 1e20, 1.0, 1.0);
        assert!(matches!(
            over.response(1.0, 1.0, 1.0, 1.0),
            Err(Error::NoValue { .. })
        ));
    }

    #[test]
    fn non_finite_results_are_no_value() {
        let r = Reactions {
            force_a: 1.0_f64,
            force_b: f64::INFINITY,
            moment_a: 0.0,
            moment_b: 0.0,
        };
        assert!(matches!(r.checked(), Err(Error::NoValue { .. })));
        let e = Extremes {
            moment: Extreme {
                value: 1.0_f32,
                x: 0.0,
            },
            deflection: Extreme {
                value: f32::NAN,
                x: 0.0,
            },
        };
        assert!(e.checked().is_err());
        let ok = Response {
            shear: 0.0_f64,
            moment: 0.0,
            slope: 0.0,
            deflection: 0.0,
        };
        assert_eq!(ok.checked(), Ok(ok));
    }
}

#[cfg(test)]
mod mutant_tests {
    use super::*;

    #[test]
    fn checked_response_rejects_each_nonfinite_field() {
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            for field in 0..4 {
                let mut response = Response {
                    shear: 0.0,
                    moment: 0.0,
                    slope: 0.0,
                    deflection: 0.0,
                };
                match field {
                    0 => response.shear = bad,
                    1 => response.moment = bad,
                    2 => response.slope = bad,
                    _ => response.deflection = bad,
                }
                assert!(matches!(response.checked(), Err(Error::NoValue { .. })));
            }
        }
    }
}
