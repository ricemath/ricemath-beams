//! A span that is fixed at each end, with a point force at any position, and with a full
//! uniform load.
//!
//! The supports at `x = 0` (A) and `x = span` (B) fix the slope and the deflection. Each
//! formula uses the ratios `alpha = a / L`, `beta = (L - a) / L`, `xi = x / L` and
//! `xr = (L - x) / L` and the factors of design point B5 (`PLAN.md`). The arithmetic mirrors
//! the checked forms `fixed_point_react`, `fixed_point_at`, `fixed_point_ext`,
//! `fixed_uniform_react`, `fixed_uniform_at` and `fixed_uniform_ext`.
//!
//! Source: the Euler-Bernoulli beam theory of the standard mechanics textbooks (none was
//! read for this row: `read: none` in the spec files).

use crate::float::Float;
use crate::input::{
    Error, check_at, check_finite, check_position, check_positive, check_stiffness,
};
use crate::types::{Beam, ClosedFormExtremes, Extreme, Extremes, Factors, Reactions, Response};

/// A span fixed at each end, with one point force.
///
/// The force `p` (downward positive) is at `x = a`. A downward load gives a negative moment
/// at each fixed end (sign rule S5).
///
/// ```
/// use ricemath_beams::fixed::FixedPoint;
/// use ricemath_beams::Beam;
/// // A force of 8 at the middle of a span of 4: each support carries 4, and each end
/// // moment is -P L / 8. The moment at the force is +P L / 8.
/// let beam = FixedPoint::new(4.0_f64, 2.0, 8.0).unwrap();
/// let r = beam.reactions().unwrap();
/// assert_eq!((r.force_a, r.force_b), (4.0, 4.0));
/// assert_eq!((r.moment_a, r.moment_b), (-4.0, -4.0));
/// let mid = beam.at(2.0, 1.0, 1.0).unwrap();
/// assert_eq!(mid.moment, 4.0);
/// // Deflection -P L^3 / (192 E I).
/// assert!((mid.deflection + 8.0 * 64.0 / 192.0).abs() < 1e-12);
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

    /// `(alpha, beta) = (a / L, (L - a) / L)`.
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

    /// Left of the force (`x < a`), with `dl = (a - x) / L` and `b2 = beta^2`:
    /// `V = p b2 (1 + 2 alpha)`, `M = -p L b2 (dl - 2 alpha xi)`,
    /// `slope = -S b2 xi (2 alpha xr - xi) / 2`,
    /// `deflection = -S L b2 xi^2 (2 alpha xr + dl) / 6`. At the force and right of it the
    /// mirror form holds (`alpha` and `beta` change places, `xi` becomes `xr`, and `dl`
    /// becomes `(x - a) / L`).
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
    /// The largest moment is at the support nearer the force: `alpha <= beta` gives
    /// `-p L alpha beta^2` at `x = 0`, otherwise `-p L alpha^2 beta` at `x = span`. The
    /// largest deflection is in the longer part. For `alpha >= beta`,
    /// `q = 2 alpha / (1 + 2 alpha)` and the value is `-S L alpha beta^2 q^2 / 6` at
    /// `x = L q`; otherwise `q = 2 beta / (1 + 2 beta)` and the value is
    /// `-S L alpha^2 beta q^2 / 6` at `x = L (1 - q)`.
    fn extremes(&self, e: T, i: T) -> Result<Extremes<T>, Error> {
        check_stiffness(e, i)?;
        let l = self.span;
        let factors = Factors::from_force(self.p, l, e, i);
        let (alpha, beta) = self.ratios();
        let two = T::from_f64(2.0);
        let six = T::from_f64(6.0);
        // The two comparisons are separate: a force at mid-span takes the moment at `x = 0`
        // (the smaller `x` of a tie) and the deflection at `x = L / 2`.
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

/// A span fixed at each end, with a uniform load on the full span.
///
/// The load `w` is downward positive, a force for each unit of length. A downward load gives
/// a negative moment at each fixed end and a negative deflection.
///
/// ```
/// use ricemath_beams::fixed::FixedUniform;
/// use ricemath_beams::{Beam, ClosedFormExtremes};
/// // w = 2 on a span of 6: each support carries w L / 2 = 6, and the end moment is
/// // -w L^2 / 12 = -6.
/// let beam = FixedUniform::new(6.0_f64, 2.0).unwrap();
/// let r = beam.reactions().unwrap();
/// assert_eq!((r.force_a, r.force_b, r.moment_a), (6.0, 6.0, -6.0));
/// let ext = beam.extremes(1.0, 1.0).unwrap();
/// assert_eq!((ext.moment.value, ext.moment.x), (-6.0, 0.0));
/// // Deflection -w L^4 / (384 E I) = -6.75 at the middle.
/// assert_eq!(ext.deflection.value, -6.75);
/// assert_eq!(ext.deflection.x, 3.0);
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
    /// The largest moment is `-w L^2 / 12` at `x = 0` (the two end moments are equal, so the
    /// tie keeps the smaller `x`). The largest deflection is `-w L^4 / (384 E I)` at
    /// `x = L / 2`.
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
