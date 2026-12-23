//! A propped cantilever: fixed at `x = 0`, simple support at `x = span`, with one point force
//! or a full or partial uniform load. Formulas follow design point B5 and `tools/oracle/formulas.py`.

use crate::float::Float;
use crate::input::{
    Error, check_at, check_finite, check_position, check_positive, check_stiffness,
};
use crate::types::{Beam, ClosedFormExtremes, Extreme, Extremes, Factors, Reactions, Response};

/// A propped cantilever (fixed at `x = 0`, simple support at `x = span`) with a point force.
/// Use it for a beam with a post under its far end.
///
/// A positive `p` acts downward.
///
/// ```
/// use ricemath_beams::propped::ProppedPoint;
/// use ricemath_beams::Beam;
/// let beam = ProppedPoint::new(4.0_f64, 2.0, 10.0).unwrap();
/// let r = beam.reactions().unwrap();
/// assert_eq!((r.force_a, r.force_b, r.moment_a), (6.875, 3.125, -7.5));
/// assert_eq!(beam.at(2.0, 1.0, 1.0).unwrap().moment, 6.25);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ProppedPoint<T> {
    span: T,
    a: T,
    p: T,
}

impl<T: Float> ProppedPoint<T> {
    /// A span `span` with the force `p` at `a`.
    ///
    /// # Usage
    /// Use for one point force on a span fixed at the left and propped at the right;
    /// use [`ProppedUniform::new`] for a full uniform load.
    /// `span` is finite and positive; `a` is finite in `0..=span`, measured from the left.
    /// Both use the same length unit; finite `p` is a force, positive downward.
    /// A force at either support is valid. Keep force and length units consistent.
    ///
    /// # Errors
    /// [`Error::InvalidInput`] for a nonfinite or nonpositive `span`, a nonfinite
    /// or out-of-span `a`, or nonfinite `p`, checked in that order.
    ///
    /// # Examples
    /// ```
    /// use ricemath_beams::{Beam, ProppedPoint};
    /// // Lengths in m, force in kN.
    /// let beam = ProppedPoint::new(4.0_f64, 2.0, 10.0).unwrap();
    /// assert_eq!(beam.reactions().unwrap().force_b, 3.125);
    /// ```
    ///
    /// # How it fits
    /// The beam is [statically
    /// indeterminate](https://en.wikipedia.org/wiki/Statically_indeterminate), and the textbook
    /// closed forms follow [Euler-Bernoulli beam
    /// theory](https://en.wikipedia.org/wiki/Euler%E2%80%93Bernoulli_beam_theory) with a constant
    /// stiffness `e i`. Read the beam with [`crate::Beam::reactions`] and [`crate::Beam::at`], and
    /// get the peaks from [`crate::search_extremes`] (this type has no exact formula).
    ///
    /// # See also
    /// [`ProppedUniform::new`] for a full uniform load;
    /// [`crate::SimplePoint::new`] for two simple supports;
    /// [`crate::search_extremes`] for bounded extreme values.
    pub fn new(span: T, a: T, p: T) -> Result<Self, Error> {
        check_positive("span", span)?;
        check_position("a", a, span)?;
        check_finite("p", p)?;
        Ok(Self { span, a, p })
    }

    fn shapes(&self, x: T, before: bool) -> [T; 4] {
        let l = self.span;
        let (alpha, beta) = (self.a / l, (l - self.a) / l);
        let (xi, xr) = (x / l, (l - x) / l);
        let two = T::from_f64(2.0);
        let three = T::from_f64(3.0);
        let four = T::from_f64(4.0);
        let twelve = T::from_f64(12.0);
        let y = if before {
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
        [y.0, y.1, y.2, y.3]
    }
}

impl<T: Float> Beam<T> for ProppedPoint<T> {
    fn length(&self) -> T {
        self.span
    }

    /// `propped_point_react`. `moment_b` is 0. A non-finite field is [`Error::NoValue`].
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

    /// `propped_point_at`. At the force, shear is the right-side value (sign rule S4).
    /// [`Error::InvalidInput`] names `"x"`, `"e"`, `"i"`; [`Error::NoValue`] if not finite.
    fn at(&self, x: T, e: T, i: T) -> Result<Response<T>, Error> {
        let l = self.span;
        check_at(x, l, e, i)?;
        let [v, m, t, d] = self.shapes(x, x < self.a);
        Factors::from_force(self.p, l, e, i).response(v, m, t, d)
    }
}

/// A propped cantilever (fixed at `x = 0`, simple support at `x = span`) with a uniform load.
/// Use it for a floor beam with a post at one end.
///
/// A positive `w` acts downward. Extreme values have a closed form.
///
/// ```
/// use ricemath_beams::propped::ProppedUniform;
/// use ricemath_beams::{Beam, ClosedFormExtremes};
/// let beam = ProppedUniform::new(4.0_f64, 2.0).unwrap();
/// assert_eq!(beam.reactions().unwrap().force_a, 5.0);
/// assert_eq!(beam.at(2.0, 1.0, 1.0).unwrap().moment, 2.0);
/// assert_eq!(beam.extremes(1.0, 1.0).unwrap().moment.value, -4.0);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ProppedUniform<T> {
    span: T,
    w: T,
}

impl<T: Float> ProppedUniform<T> {
    /// A span `span` with the load `w` (force for each unit of length) on the full span.
    ///
    /// # Usage
    /// Use for a full uniform load on a span fixed at the left and propped at the right;
    /// use [`ProppedPoint::new`] for a concentrated force.
    /// `span` is a finite positive length; `w` is finite force per unit length,
    /// positive downward. Zero and negative loads are valid.
    /// Keep units consistent: `w` is an intensity, not the total force.
    ///
    /// # Errors
    /// [`Error::InvalidInput`] for a nonfinite or nonpositive `span`, then nonfinite `w`.
    ///
    /// # Examples
    /// ```
    /// use ricemath_beams::{Beam, ProppedUniform};
    /// // A 4 m span carrying 2 kN/m.
    /// let beam = ProppedUniform::new(4.0_f64, 2.0).unwrap();
    /// assert_eq!(beam.reactions().unwrap().force_a, 5.0);
    /// ```
    ///
    /// # How it fits
    /// The beam is [statically
    /// indeterminate](https://en.wikipedia.org/wiki/Statically_indeterminate), and the textbook
    /// closed forms follow [Euler-Bernoulli beam
    /// theory](https://en.wikipedia.org/wiki/Euler%E2%80%93Bernoulli_beam_theory) with a constant
    /// stiffness `e i`. Read the beam with [`crate::Beam::reactions`] and [`crate::Beam::at`], and
    /// get the peaks from [`crate::ClosedFormExtremes::extremes`].
    ///
    /// # See also
    /// [`ProppedPoint::new`] for a concentrated force;
    /// [`crate::SimpleUniform::new`] for two simple supports;
    /// [`ClosedFormExtremes::extremes`] for exact-form extreme values.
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

    /// `propped_uniform_react`: `5/8` and `3/8` of `w L`, fixed-end moment `-w L^2 / 8`.
    /// [`Error::NoValue`] when a reaction is not finite.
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

    /// `propped_uniform_at` from the ratios `x / L` and `(L - x) / L`.
    /// [`Error::InvalidInput`] names `"x"`, `"e"`, `"i"`; [`Error::NoValue`] if not finite.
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
    /// Largest moment `-w L^2 / 8` at `x = 0`; largest deflection at `x = L (15 - sqrt(33)) / 16`.
    /// [`Error::InvalidInput`] for `"e"` then `"i"`. [`Error::NoValue`] when a result is not finite.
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

/// A propped cantilever with downward-positive uniform load on `[a1, a2]`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ProppedPartialUniform<T> {
    span: T,
    a1: T,
    a2: T,
    w: T,
}
impl<T: Float> ProppedPartialUniform<T> {
    /// Creates a uniform load over part of a propped cantilever.
    /// # Usage
    /// Finite lengths satisfy `span > 0`, `0 <= a1 < a2 <= span`; finite `w` is force
    /// per unit length, positive downward. Zero and negative loads use the same units.
    /// # Errors
    /// [`Error::InvalidInput`] names `span`, `a1`, `a2`, or `w`, checked in order.
    /// An empty or reversed interval names `a2`.
    /// # Examples
    /// ```
    /// use ricemath_beams::{Beam, propped::ProppedPartialUniform};
    /// let b = ProppedPartialUniform::new(8.0_f64, 2.0, 6.0, 3.0).unwrap();
    /// assert_eq!(b.at(8.0, 1.0, 1.0).unwrap().deflection, 0.0);
    /// ```
    /// # How it fits
    /// The beam is [statically
    /// indeterminate](https://en.wikipedia.org/wiki/Statically_indeterminate), and the textbook
    /// closed forms follow [Euler-Bernoulli beam
    /// theory](https://en.wikipedia.org/wiki/Euler%E2%80%93Bernoulli_beam_theory) with a constant
    /// stiffness `e i`. Read the beam with [`crate::Beam::reactions`] and [`crate::Beam::at`], and
    /// get the peaks from [`crate::search_extremes`] (this type has no exact formula).
    ///
    /// # See also
    /// [`ProppedUniform::new`] for a full load; [`crate::search_extremes`] for extremes.
    pub fn new(span: T, a1: T, a2: T, w: T) -> Result<Self, Error> {
        check_positive("span", span)?;
        check_position("a1", a1, span)?;
        check_position("a2", a2, span)?;
        if a2 <= a1 {
            return Err(Error::InvalidInput {
                name: "a2",
                reason: "must be greater than a1",
            });
        }
        check_finite("w", w)?;
        Ok(Self { span, a1, a2, w })
    }
    // Exact cubic Green integral, split at x; see gen_propped_partial_uniform.py: form.
    fn shapes(&self, x: T) -> [T; 4] {
        let mut y = [T::ZERO; 4];
        let cut = if x < self.a1 {
            self.a1
        } else if x > self.a2 {
            self.a2
        } else {
            x
        };
        for (lo, hi, before) in [(self.a1, cut, false), (cut, self.a2, true)] {
            if hi == lo {
                continue;
            }
            let weight = ((hi - lo) / (self.a2 - self.a1)) / T::from_f64(6.0);
            let mid = lo + (hi - lo) / T::from_f64(2.0);
            let [u, v, w] = [lo, mid, hi].map(|a| {
                ProppedPoint {
                    span: self.span,
                    a,
                    p: T::ONE,
                }
                .shapes(x, before)
            });
            for (out, ((a, b), c)) in y.iter_mut().zip(u.into_iter().zip(v).zip(w)) {
                *out = *out + weight * (a + T::from_f64(4.0) * b + c);
            }
        }
        y
    }
}
impl<T: Float> Beam<T> for ProppedPartialUniform<T> {
    fn length(&self) -> T {
        self.span
    }
    fn reactions(&self) -> Result<Reactions<T>, Error> {
        let f = self.w * (self.a2 - self.a1);
        let left = self.shapes(T::ZERO);
        Reactions {
            force_a: f * left[0],
            force_b: -f * self.shapes(self.span)[0],
            moment_a: (f * self.span) * left[1],
            moment_b: T::ZERO,
        }
        .checked()
    }
    fn at(&self, x: T, e: T, i: T) -> Result<Response<T>, Error> {
        check_at(x, self.span, e, i)?;
        let [v, m, t, d] = self.shapes(x);
        Factors::from_force(self.w * (self.a2 - self.a1), self.span, e, i).response(v, m, t, d)
    }
}
