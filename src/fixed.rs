//! A span fixed at each end: a point force, or a full uniform load (design point B5).

use crate::float::Float;
use crate::input::{
    Error, check_at, check_finite, check_position, check_positive, check_stiffness,
};
use crate::types::{Beam, ClosedFormExtremes, Extreme, Extremes, Factors, Reactions, Response};

/// A span fixed at `x = 0` and at `x = span`, with a downward-positive point force `p` at `a`.
/// Use it for a beam that is cast into two walls.
///
/// ```
/// use ricemath_beams::{Beam, fixed::FixedPoint};
/// let beam = FixedPoint::new(4.0_f64, 2.0, 8.0).unwrap();
/// assert_eq!(beam.reactions().unwrap().force_a, 4.0);
/// assert_eq!(beam.at(2.0, 1.0, 1.0).unwrap().moment, 4.0);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FixedPoint<T> {
    span: T,
    a: T,
    p: T,
}

impl<T: Float> FixedPoint<T> {
    /// Positive finite `span`, position `a` in `0 <= a <= span`, and finite `p`.
    ///
    /// # Usage
    /// For one point force on a span fixed at both ends; if the right end is a simple support
    /// use [`ProppedPoint::new`](crate::ProppedPoint::new). `span > 0` and `0 <= a <= span`
    /// (length units, from the left end); `p` is a finite force, downward positive.
    /// Keep one unit system, also for the later `e` and `i`.
    ///
    /// # Errors
    /// [`Error::InvalidInput`], checked in this order: `span` not finite or not above 0; `a`
    /// not finite or outside `0..=span`; `p` not finite.
    ///
    /// # Examples
    /// ```
    /// use ricemath_beams::{Beam, FixedPoint};
    /// let beam = FixedPoint::new(4.0_f64, 2.0, 8.0)?;
    /// assert_eq!(beam.reactions()?.moment_a, -4.0);
    /// # Ok::<(), ricemath_beams::Error>(())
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
    /// - [`FixedUniform::new`]: uniform load on the full span.
    /// - [`SimplePoint::new`](crate::SimplePoint::new): simple supports at both ends.
    /// - [`ProppedPoint::new`](crate::ProppedPoint::new): one end fixed only.
    pub fn new(span: T, a: T, p: T) -> Result<Self, Error> {
        check_positive("span", span)?;
        check_position("a", a, span)?;
        check_finite("p", p)?;
        Ok(Self { span, a, p })
    }
}

impl<T: Float> Beam<T> for FixedPoint<T> {
    fn length(&self) -> T {
        self.span
    }

    fn reactions(&self) -> Result<Reactions<T>, Error> {
        let (al, be) = (self.a / self.span, (self.span - self.a) / self.span);
        let m = self.p * self.span;
        let two = T::from_f64(2.0);
        Reactions {
            force_a: self.p * (be * be * (T::ONE + two * al)),
            force_b: self.p * (al * al * (T::ONE + two * be)),
            moment_a: m * (-al * be * be),
            moment_b: m * (-al * al * be),
        }
        .checked()
    }

    fn at(&self, x: T, e: T, i: T) -> Result<Response<T>, Error> {
        let l = self.span;
        check_at(x, l, e, i)?;
        let (al, be) = (self.a / l, (l - self.a) / l);
        let (xi, xr) = (x / l, (l - x) / l);
        let two = T::from_f64(2.0);
        let six = T::from_f64(6.0);
        let (v, m, t, d) = if x < self.a {
            let (dl, b2) = ((self.a - x) / l, be * be);
            (
                b2 * (T::ONE + two * al),
                -b2 * (dl - two * al * xi),
                -b2 * xi * (two * al * xr - xi) / two,
                -b2 * xi * xi * (two * al * xr + dl) / six,
            )
        } else {
            let (dr, a2) = ((x - self.a) / l, al * al);
            (
                -a2 * (T::ONE + two * be),
                -a2 * (dr - two * be * xr),
                a2 * xr * (two * be * xi - xr) / two,
                -a2 * xr * xr * (two * be * xi + dr) / six,
            )
        };
        Factors::from_force(self.p, l, e, i).response(v, m, t, d)
    }
}

impl<T: Float> ClosedFormExtremes<T> for FixedPoint<T> {
    fn extremes(&self, e: T, i: T) -> Result<Extremes<T>, Error> {
        check_stiffness(e, i)?;
        let l = self.span;
        let factors = Factors::from_force(self.p, l, e, i);
        let (al, be) = (self.a / l, (l - self.a) / l);
        let two = T::from_f64(2.0);
        let six = T::from_f64(6.0);
        let (mv, mx) = if al <= be {
            (factors.moment * (-al * be * be), T::ZERO)
        } else {
            (factors.moment * (-al * al * be), l)
        };
        let (dv, dx) = if al >= be {
            let q = two * al / (T::ONE + two * al);
            (factors.deflection * (-al * be * be * q * q / six), l * q)
        } else {
            let q = two * be / (T::ONE + two * be);
            (
                factors.deflection * (-al * al * be * q * q / six),
                l * (T::ONE - q),
            )
        };
        Extremes {
            moment: Extreme { value: mv, x: mx },
            deflection: Extreme { value: dv, x: dx },
        }
        .checked()
    }
}

/// A span fixed at `x = 0` and at `x = span`, with a downward-positive uniform load `w`.
/// Use it for a slab that is cast into two walls.
///
/// ```
/// use ricemath_beams::{Beam, ClosedFormExtremes, fixed::FixedUniform};
/// let beam = FixedUniform::new(6.0_f64, 2.0).unwrap();
/// assert_eq!(beam.reactions().unwrap().force_a, 6.0);
/// assert_eq!(beam.extremes(1.0, 1.0).unwrap().moment.value, -6.0);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FixedUniform<T> {
    span: T,
    w: T,
}

impl<T: Float> FixedUniform<T> {
    /// Positive finite `span` and finite load `w`.
    ///
    /// # Usage
    /// For a uniform load on the full span with both ends fixed; for simple supports use
    /// [`SimpleUniform::new`](crate::SimpleUniform::new). `span > 0`; `w` is a finite force per
    /// unit length, downward positive. Do not give the total load as `w`.
    ///
    /// # Errors
    /// [`Error::InvalidInput`], checked in this order: `span` not finite or not above 0; `w`
    /// not finite.
    ///
    /// # Examples
    /// ```
    /// use ricemath_beams::{Beam, FixedUniform};
    /// let beam = FixedUniform::new(6.0_f64, 2.0)?;
    /// assert_eq!(beam.reactions()?.moment_a, -6.0);
    /// # Ok::<(), ricemath_beams::Error>(())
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
    /// - [`FixedPoint::new`]: one point force.
    /// - [`ProppedUniform::new`](crate::ProppedUniform::new): right end simply supported.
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

    fn at(&self, x: T, e: T, i: T) -> Result<Response<T>, Error> {
        let l = self.span;
        check_at(x, l, e, i)?;
        let (xi, xr) = (x / l, (l - x) / l);
        let q = xi * xr;
        let twelve = T::from_f64(12.0);
        Factors::from_force(self.w * l, l, e, i).response(
            (xr - xi) / T::from_f64(2.0),
            -(T::ONE - T::from_f64(6.0) * q) / twelve,
            -q * (xr - xi) / twelve,
            -q * q / T::from_f64(24.0),
        )
    }
}

impl<T: Float> ClosedFormExtremes<T> for FixedUniform<T> {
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

/// A span fixed at both ends, loaded uniformly downward on `[a1, a2]`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FixedPartialUniform<T> {
    span: T,
    a1: T,
    a2: T,
    w: T,
}
impl<T: Float> FixedPartialUniform<T> {
    /// # Usage
    /// Use consistent units, a positive finite `span`, positions
    /// `0 <= a1 < a2 <= span`, and finite downward-positive intensity `w`.
    /// # Errors
    /// [`Error::InvalidInput`] in argument order; `a2 <= a1` names `a2`.
    /// # Examples
    /// ```
    /// use ricemath_beams::{Beam, fixed::FixedPartialUniform};
    /// let beam = FixedPartialUniform::new(8.0_f64, 2.0, 5.0, 3.0).unwrap();
    /// assert_eq!(beam.at(0.0, 1.0, 1.0).unwrap().deflection, 0.0);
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
    /// [`FixedUniform`] for full-span loading; [`crate::search_extremes`] for extrema.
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
    // B = mean(b²), A = mean(a b²), D = mean((a-x/L)b²).
    fn right(&self, p: T, q: T, x: T, mirrored: bool) -> [T; 4] {
        let l = self.span;
        let ratio = |left, right| if mirrored { left / l } else { right / l };
        let (b0, b1) = (ratio(q, l - p), ratio(p, l - q));
        let (a0, delta) = (ratio(l - q, p), ratio(x - q, p - x));
        let (z, r) = (ratio(l - x, x), ratio(x, l - x));
        let g = (q - p) / l;
        let (two, three) = (T::from_f64(2.0), T::from_f64(3.0));
        let b = (b0 * b0 + b0 * b1 + b1 * b1) / three;
        let h = (b0 * b0 + two * b0 * b1 + three * b1 * b1) / T::from_f64(12.0);
        let (a, d) = (a0 * b + g * h, delta * b + g * h);
        [
            b + two * a,
            two * z * a - d,
            -z * (two * r * a - z * b) / two,
            -z * z * (two * r * a + d) / T::from_f64(6.0),
        ]
    }
}
impl<T: Float> Beam<T> for FixedPartialUniform<T> {
    fn length(&self) -> T {
        self.span
    }
    fn reactions(&self) -> Result<Reactions<T>, Error> {
        let l = self.span;
        let a = self.right(self.a1, self.a2, T::ZERO, false);
        let b = self.right(self.a1, self.a2, l, true);
        let f = self.w * (self.a2 - self.a1);
        Reactions {
            force_a: f * a[0],
            force_b: f * b[0],
            moment_a: (f * l) * a[1],
            moment_b: (f * l) * b[1],
        }
        .checked()
    }
    fn at(&self, x: T, e: T, i: T) -> Result<Response<T>, Error> {
        let l = self.span;
        check_at(x, l, e, i)?;
        let width = self.a2 - self.a1;
        let mut shape = [T::ZERO; 4];
        // Split at x, reflecting the left interval so both kernels use products.
        if x < self.a2 {
            let p = if x > self.a1 { x } else { self.a1 };
            let y = self.right(p, self.a2, x, false);
            let fraction = (self.a2 - p) / width;
            shape = y.map(|v| fraction * v);
        }
        if x > self.a1 {
            let q = if x < self.a2 { x } else { self.a2 };
            let y = self.right(self.a1, q, x, true);
            let fraction = (q - self.a1) / width;
            for (j, (value, term)) in shape.iter_mut().zip(y).enumerate() {
                let sign = if j == 0 || j == 2 { -T::ONE } else { T::ONE };
                *value = *value + sign * fraction * term;
            }
        }
        Factors::from_force(self.w * width, l, e, i)
            .response(shape[0], shape[1], shape[2], shape[3])
    }
}
