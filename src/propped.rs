//! A propped cantilever: fixed at `x = 0`, simple support at `x = span`.
//!
//! `ProppedPoint` carries one point force. `ProppedUniform` carries a uniform load on the
//! full span and has a closed form for its extreme values. Each formula uses the ratios of
//! design point B5 and the checked form in `tools/oracle/formulas.py`. Sign rules S1 to S7.

use crate::float::Float;
use crate::input::{
    Error, check_at, check_finite, check_position, check_positive, check_stiffness,
};
use crate::types::{Beam, ClosedFormExtremes, Extreme, Extremes, Factors, Reactions, Response};

/// A propped cantilever with one point force at `x = a`.
///
/// Fixed at `x = 0`, simple support at `x = span`. A positive `p` acts downward.
///
/// ```
/// use ricemath_beams::propped::ProppedPoint;
/// use ricemath_beams::Beam;
/// // A force of 10 at the middle of a span of 4.
/// let beam = ProppedPoint::new(4.0_f64, 2.0, 10.0).unwrap();
/// let r = beam.reactions().unwrap();
/// assert_eq!(
///     (r.force_a, r.force_b, r.moment_a, r.moment_b),
///     (6.875, 3.125, -7.5, 0.0)
/// );
/// assert_eq!(beam.at(2.0, 1.0, 1.0).unwrap().moment, 6.25);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ProppedPoint<T> {
    span: T,
    a: T,
    p: T,
}

impl<T: Float> ProppedPoint<T> {
    /// A span `span` with the force `p` at the position `a`.
    ///
    /// Checks, in order: `span` finite and greater than 0 (rule I2), `a` finite and
    /// `0 <= a <= span` (rule I3), `p` finite (rule I1).
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`]: the name is `"span"`, `"a"` or `"p"`, for the first check
    /// that fails.
    pub fn new(span: T, a: T, p: T) -> Result<Self, Error> {
        check_positive("span", span)?;
        check_position("a", a, span)?;
        check_finite("p", p)?;
        Ok(Self { span, a, p })
    }
}

impl<T: Float> Beam<T> for ProppedPoint<T> {
    fn length(&self) -> T {
        self.span
    }

    /// `propped_point_react`: `force_a = p be (2 + al (1 + be)) / 2`,
    /// `force_b = p al^2 (2 + be) / 2`, `moment_a = p L (-al be (1 + be) / 2)`,
    /// `moment_b = 0`.
    ///
    /// # Errors
    ///
    /// [`Error::NoValue`]: a reaction is not finite (rule I7).
    fn reactions(&self) -> Result<Reactions<T>, Error> {
        let l = self.span;
        let (alpha, beta) = (self.a / l, (l - self.a) / l);
        let two = T::from_f64(2.0);
        Reactions {
            force_a: self.p * (beta * (two + alpha * (T::ONE + beta)) / two),
            force_b: self.p * (alpha * alpha * (two + beta) / two),
            moment_a: (self.p * l) * (-alpha * beta * (T::ONE + beta) / two),
            moment_b: self.p * T::ZERO,
        }
        .checked()
    }

    /// `propped_point_at`. Left of the force (`x < a`): shapes from `be`, `dl = (a - x) / L`
    /// and `c3 = 2 + al (1 + be)`. At the force and right of it, the shear is the right-side
    /// value (sign rule S4), from `al^2` and `dr = (x - a) / L`.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`]: rule I4, names `"x"`, `"e"`, `"i"`, in that order.
    /// [`Error::NoValue`]: a result is not finite (rule I7).
    fn at(&self, x: T, e: T, i: T) -> Result<Response<T>, Error> {
        let l = self.span;
        check_at(x, l, e, i)?;
        let (alpha, beta) = (self.a / l, (l - self.a) / l);
        let (xi, xr) = (x / l, (l - x) / l);
        let two = T::from_f64(2.0);
        let three = T::from_f64(3.0);
        let four = T::from_f64(4.0);
        let twelve = T::from_f64(12.0);
        let (v, m, t, d) = if x < self.a {
            let dl = (self.a - x) / l;
            let c3 = two + alpha * (T::ONE + beta);
            (
                beta * c3 / two,
                -beta * (alpha * (T::ONE + beta) - c3 * xi) / two,
                -beta * xi * (two * alpha * (T::ONE + beta) - c3 * xi) / four,
                -beta * xi * xi * (three * (T::ONE + beta) * dl + beta * (three + beta) * xi)
                    / twelve,
            )
        } else {
            let dr = (x - self.a) / l;
            let a2 = alpha * alpha;
            (
                -a2 * (two + beta) / two,
                a2 * (two + beta) * xr / two,
                a2 * (beta - (two + beta) * xr * xr) / four,
                -a2 * xr * ((two + beta) * dr * (beta + xr) + alpha * beta * (three + beta))
                    / twelve,
            )
        };
        Factors::from_force(self.p, l, e, i).response(v, m, t, d)
    }
}

/// A propped cantilever with a uniform load on the full span.
///
/// Fixed at `x = 0`, simple support at `x = span`. A positive `w` acts downward.
///
/// ```
/// use ricemath_beams::propped::ProppedUniform;
/// use ricemath_beams::{Beam, ClosedFormExtremes};
/// // w = 2 on a span of 4. The fixed end carries 5/8 of the load.
/// let beam = ProppedUniform::new(4.0_f64, 2.0).unwrap();
/// let r = beam.reactions().unwrap();
/// assert_eq!((r.force_a, r.force_b, r.moment_a, r.moment_b), (5.0, 3.0, -4.0, 0.0));
/// let mid = beam.at(2.0, 1.0, 1.0).unwrap();
/// assert_eq!((mid.shear, mid.moment), (1.0, 2.0));
/// let ext = beam.extremes(1.0, 1.0).unwrap();
/// assert_eq!((ext.moment.value, ext.moment.x), (-4.0, 0.0));
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ProppedUniform<T> {
    span: T,
    w: T,
}

impl<T: Float> ProppedUniform<T> {
    /// A span `span` with the load `w` (force for each unit of length) on the full span.
    ///
    /// Checks, in order: `span` finite and greater than 0 (rule I2), `w` finite (rule I1).
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`]: the name is `"span"` or `"w"`, for the first check that fails.
    pub fn new(span: T, w: T) -> Result<Self, Error> {
        check_positive("span", span)?;
        check_finite("w", w)?;
        Ok(Self { span, w })
    }
}

impl<T: Float> Beam<T> for ProppedUniform<T> {
    fn length(&self) -> T {
        self.span
    }

    /// `propped_uniform_react`: with `f = w L`, `force_a = 5 f / 8`, `force_b = 3 f / 8`,
    /// `moment_a = -(f L) / 8`, `moment_b = 0`.
    ///
    /// # Errors
    ///
    /// [`Error::NoValue`]: a reaction is not finite (rule I7).
    fn reactions(&self) -> Result<Reactions<T>, Error> {
        let f = self.w * self.span;
        let eight = T::from_f64(8.0);
        Reactions {
            force_a: T::from_f64(5.0) * f / eight,
            force_b: T::from_f64(3.0) * f / eight,
            moment_a: -(f * self.span) / eight,
            moment_b: f * T::ZERO,
        }
        .checked()
    }

    /// `propped_uniform_at`, with `xi = x / L` and `xr = (L - x) / L`.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`]: rule I4, names `"x"`, `"e"`, `"i"`, in that order.
    /// [`Error::NoValue`]: a result is not finite (rule I7).
    fn at(&self, x: T, e: T, i: T) -> Result<Response<T>, Error> {
        let l = self.span;
        check_at(x, l, e, i)?;
        let (xi, xr) = (x / l, (l - x) / l);
        let eight = T::from_f64(8.0);
        let c48 = T::from_f64(48.0);
        Factors::from_force(self.w * l, l, e, i).response(
            (T::from_f64(5.0) - eight * xi) / eight,
            xr * (T::from_f64(4.0) * xi - T::ONE) / eight,
            -xi * (T::from_f64(6.0) - T::from_f64(15.0) * xi + eight * xi * xi) / c48,
            -xi * xi * xr * (T::ONE + T::from_f64(2.0) * xr) / c48,
        )
    }
}

impl<T: Float> ClosedFormExtremes<T> for ProppedUniform<T> {
    /// `propped_uniform_ext`: the largest moment is `-w L^2 / 8` at `x = 0`. The largest
    /// deflection is at `x = L q` with `q = (15 - sqrt(33)) / 16`.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`]: rule I4, names `"e"` then `"i"`.
    /// [`Error::NoValue`]: a result is not finite (rule I7).
    fn extremes(&self, e: T, i: T) -> Result<Extremes<T>, Error> {
        check_stiffness(e, i)?;
        let l = self.span;
        let f = Factors::from_force(self.w * l, l, e, i);
        let q = (T::from_f64(15.0) - T::from_f64(33.0).sqrt()) / T::from_f64(16.0);
        let r = T::ONE - q;
        Extremes {
            moment: Extreme {
                value: -f.moment / T::from_f64(8.0),
                x: l * T::ZERO,
            },
            deflection: Extreme {
                value: f.deflection
                    * (-q * q * r * (T::ONE + T::from_f64(2.0) * r) / T::from_f64(48.0)),
                x: l * q,
            },
        }
        .checked()
    }
}
