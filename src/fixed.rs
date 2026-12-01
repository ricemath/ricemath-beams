//! A span fixed at each end: a point force at any position, and a full uniform load.
//!
//! Ratios are `alpha = a / L`, `beta = (L - a) / L`, `xi = x / L` and `xr = (L - x) / L`.
//! The arithmetic mirrors `fixed_point_react`, `fixed_point_at`, `fixed_point_ext`,
//! `fixed_uniform_react`, `fixed_uniform_at` and `fixed_uniform_ext` (design point B5).
//! No textbook was read for this row (`read: none` in the specs).

use crate::float::Float;
use crate::input::{
    Error, check_at, check_finite, check_position, check_positive, check_stiffness,
};
use crate::types::{Beam, ClosedFormExtremes, Extreme, Extremes, Factors, Reactions, Response};

/// A span fixed at `x = 0` and at `x = span`, with a point force `p` (downward positive) at `a`.
///
/// A downward load gives a negative moment at each fixed end (sign rule S5).
///
/// ```
/// use ricemath_beams::fixed::FixedPoint;
/// use ricemath_beams::Beam;
/// // Force 8 at the middle of a span of 4: each support carries 4, end moment -P L / 8.
/// let beam = FixedPoint::new(4.0_f64, 2.0, 8.0).unwrap();
/// let r = beam.reactions().unwrap();
/// assert_eq!((r.force_a, r.force_b, r.moment_a), (4.0, 4.0, -4.0));
/// assert_eq!(beam.at(2.0, 1.0, 1.0).unwrap().moment, 4.0);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FixedPoint<T> {
    span: T,
    a: T,
    p: T,
}

impl<T: Float> FixedPoint<T> {
    /// A span of the length `span`, fixed at both ends, with the force `p` at `a`.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`]: `span` is not finite or not greater than 0 (name `"span"`);
    /// `a` is not finite or not in `0 <= a <= span` (`"a"`); `p` is not finite (`"p"`).
    pub fn new(span: T, a: T, p: T) -> Result<Self, Error> {
        check_positive("span", span)?;
        check_position("a", a, span)?;
        check_finite("p", p)?;
        Ok(Self { span, a, p })
    }

    fn ratios(&self) -> (T, T) {
        (self.a / self.span, (self.span - self.a) / self.span)
    }
}

impl<T: Float> Beam<T> for FixedPoint<T> {
    fn length(&self) -> T {
        self.span
    }

    /// `force_a = p beta^2 (1 + 2 alpha)`, `force_b = p alpha^2 (1 + 2 beta)`,
    /// `moment_a = -p L alpha beta^2`, `moment_b = -p L alpha^2 beta`.
    fn reactions(&self) -> Result<Reactions<T>, Error> {
        let (alpha, beta) = self.ratios();
        let m = self.p * self.span;
        let two = T::from_f64(2.0);
        Reactions {
            force_a: self.p * (beta * beta * (T::ONE + two * alpha)),
            force_b: self.p * (alpha * alpha * (T::ONE + two * beta)),
            moment_a: m * (-alpha * beta * beta),
            moment_b: m * (-alpha * alpha * beta),
        }
        .checked()
    }

    /// For `x < a` the shape uses `beta`; at the force and to the right it uses `alpha`.
    /// Shear at the force is the value on the right (sign rule S4).
    fn at(&self, x: T, e: T, i: T) -> Result<Response<T>, Error> {
        let l = self.span;
        check_at(x, l, e, i)?;
        let factors = Factors::from_force(self.p, l, e, i);
        let (alpha, beta) = self.ratios();
        let (xi, xr) = (x / l, (l - x) / l);
        let two = T::from_f64(2.0);
        let six = T::from_f64(6.0);
        let (v, m, t, d) = if x < self.a {
            let dl = (self.a - x) / l;
            let b2 = beta * beta;
            (
                b2 * (T::ONE + two * alpha),
                -b2 * (dl - two * alpha * xi),
                -b2 * xi * (two * alpha * xr - xi) / two,
                -b2 * xi * xi * (two * alpha * xr + dl) / six,
            )
        } else {
            let dr = (x - self.a) / l;
            let a2 = alpha * alpha;
            (
                -a2 * (T::ONE + two * beta),
                -a2 * (dr - two * beta * xr),
                a2 * xr * (two * beta * xi - xr) / two,
                -a2 * xr * xr * (two * beta * xi + dr) / six,
            )
        };
        factors.response(v, m, t, d)
    }
}

impl<T: Float> ClosedFormExtremes<T> for FixedPoint<T> {
    /// Largest moment at the nearer support (`alpha <= beta` at `x = 0`, else `x = span`).
    /// Largest deflection in the longer part: `alpha >= beta` uses `q = 2 alpha / (1 + 2 alpha)`
    /// at `x = L q`; otherwise `q = 2 beta / (1 + 2 beta)` at `x = L (1 - q)`.
    fn extremes(&self, e: T, i: T) -> Result<Extremes<T>, Error> {
        check_stiffness(e, i)?;
        let l = self.span;
        let factors = Factors::from_force(self.p, l, e, i);
        let (alpha, beta) = self.ratios();
        let two = T::from_f64(2.0);
        let six = T::from_f64(6.0);
        let (moment_value, moment_x) = if alpha <= beta {
            (factors.moment * (-alpha * beta * beta), T::ZERO)
        } else {
            (factors.moment * (-alpha * alpha * beta), l)
        };
        let (deflection_value, deflection_x) = if alpha >= beta {
            let q = two * alpha / (T::ONE + two * alpha);
            (
                factors.deflection * (-alpha * beta * beta * q * q / six),
                l * q,
            )
        } else {
            let q = two * beta / (T::ONE + two * beta);
            (
                factors.deflection * (-alpha * alpha * beta * q * q / six),
                l * (T::ONE - q),
            )
        };
        Extremes {
            moment: Extreme {
                value: moment_value,
                x: moment_x,
            },
            deflection: Extreme {
                value: deflection_value,
                x: deflection_x,
            },
        }
        .checked()
    }
}

/// A span fixed at `x = 0` and at `x = span`, with a uniform load `w` on the full span.
///
/// `w` is downward positive. A downward load gives a negative end moment and deflection.
///
/// ```
/// use ricemath_beams::fixed::FixedUniform;
/// use ricemath_beams::{Beam, ClosedFormExtremes};
/// // w = 2 on a span of 6: end moment -w L^2 / 12 = -6, deflection -w L^4 / (384 E I).
/// let beam = FixedUniform::new(6.0_f64, 2.0).unwrap();
/// assert_eq!(beam.reactions().unwrap().force_a, 6.0);
/// let ext = beam.extremes(1.0, 1.0).unwrap();
/// assert_eq!(ext.moment.value, -6.0);
/// assert_eq!((ext.deflection.value, ext.deflection.x), (-6.75, 3.0));
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FixedUniform<T> {
    span: T,
    w: T,
}

impl<T: Float> FixedUniform<T> {
    /// A span of the length `span`, fixed at both ends, with the load `w` on the full span.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`]: `span` is not finite or not greater than 0 (name `"span"`);
    /// `w` is not finite (`"w"`).
    pub fn new(span: T, w: T) -> Result<Self, Error> {
        check_positive("span", span)?;
        check_finite("w", w)?;
        Ok(Self { span, w })
    }
}

impl<T: Float> Beam<T> for FixedUniform<T> {
    fn length(&self) -> T {
        self.span
    }

    /// `force_a = force_b = w L / 2`, `moment_a = moment_b = -w L^2 / 12`.
    fn reactions(&self) -> Result<Reactions<T>, Error> {
        let f = self.w * self.span;
        let half = f / T::from_f64(2.0);
        let end = -(f * self.span) / T::from_f64(12.0);
        Reactions {
            force_a: half,
            force_b: half,
            moment_a: end,
            moment_b: end,
        }
        .checked()
    }

    /// With `q = xi xr`: `V = w L (xr - xi) / 2`, `M = -w L^2 (1 - 6 q) / 12`,
    /// `slope = -S q (xr - xi) / 12`, `deflection = -S L q^2 / 24`.
    fn at(&self, x: T, e: T, i: T) -> Result<Response<T>, Error> {
        let l = self.span;
        check_at(x, l, e, i)?;
        let factors = Factors::from_force(self.w * l, l, e, i);
        let (xi, xr) = (x / l, (l - x) / l);
        let q = xi * xr;
        let six = T::from_f64(6.0);
        let twelve = T::from_f64(12.0);
        factors.response(
            (xr - xi) / T::from_f64(2.0),
            -(T::ONE - six * q) / twelve,
            -q * (xr - xi) / twelve,
            -q * q / T::from_f64(24.0),
        )
    }
}

impl<T: Float> ClosedFormExtremes<T> for FixedUniform<T> {
    /// Largest moment `-w L^2 / 12` at `x = 0` (the end moments tie). Largest deflection
    /// `-w L^4 / (384 E I)` at `x = L / 2`.
    fn extremes(&self, e: T, i: T) -> Result<Extremes<T>, Error> {
        check_stiffness(e, i)?;
        let l = self.span;
        let factors = Factors::from_force(self.w * l, l, e, i);
        Extremes {
            moment: Extreme {
                value: -factors.moment / T::from_f64(12.0),
                x: T::ZERO,
            },
            deflection: Extreme {
                value: -factors.deflection / T::from_f64(384.0),
                x: l / T::from_f64(2.0),
            },
        }
        .checked()
    }
}
