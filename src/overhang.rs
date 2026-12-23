//! Simply supported spans with a free overhang at one or both ends.

use crate::float::Float;
use crate::input::{Error, check_at, check_finite, check_positive, check_stiffness};
use crate::types::{Beam, ClosedFormExtremes, Extreme, Extremes, Factors, Reactions, Response};

/// A beam with a point force at the free end of its right overhang.
/// Use it for a diving board with a person at the end.
///
/// ```
/// use ricemath_beams::{Beam, overhang::OverhangPoint};
/// let b = OverhangPoint::new(6.0_f64, 2.0, 3.0).unwrap();
/// assert_eq!(b.length(), 8.0);
/// assert_eq!(b.reactions().unwrap().force_a, -1.0);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OverhangPoint<T> {
    span: T,
    overhang: T,
    p: T,
}

impl<T: Float> OverhangPoint<T> {
    /// Positive finite `span` and `overhang`, finite downward force `p`.
    /// Returns [`Error::InvalidInput`] for the first invalid argument, in that order.
    ///
    /// # Usage
    /// For a force at the tip of a right overhang; for a uniform load use
    /// [`OverhangUniform::new`]. Supports are at 0 and `span`; `overhang` is the length beyond
    /// the second support, not the total length. `p` is a force, downward positive; a downward
    /// `p` gives a negative `force_a` (uplift).
    ///
    /// # Errors
    /// [`Error::InvalidInput`], checked in this order: `span` or `overhang` not finite or not
    /// above 0; `p` not finite.
    ///
    /// # Examples
    /// ```
    /// use ricemath_beams::{Beam, OverhangPoint};
    /// let beam = OverhangPoint::new(6.0_f64, 2.0, 3.0)?;
    /// assert_eq!(beam.reactions()?.force_a, -1.0);
    /// # Ok::<(), ricemath_beams::Error>(())
    /// ```
    ///
    /// # How it fits
    /// The textbook closed forms follow [Euler-Bernoulli beam
    /// theory](https://en.wikipedia.org/wiki/Euler%E2%80%93Bernoulli_beam_theory) with a constant
    /// stiffness `e i`. Read the beam with [`crate::Beam::reactions`] and [`crate::Beam::at`], and
    /// get the peaks from [`crate::ClosedFormExtremes::extremes`].
    ///
    /// # See also
    /// - [`OverhangUniform::new`]: uniform load on the full length.
    /// - [`CantileverPoint::new`](crate::CantileverPoint::new): fixed support, no back span.
    pub fn new(span: T, overhang: T, p: T) -> Result<Self, Error> {
        check_positive("span", span)?;
        check_positive("overhang", overhang)?;
        check_finite("p", p)?;
        Ok(Self { span, overhang, p })
    }
}

impl<T: Float> Beam<T> for OverhangPoint<T> {
    fn length(&self) -> T {
        self.span + self.overhang
    }

    fn reactions(&self) -> Result<Reactions<T>, Error> {
        Reactions {
            force_a: -(self.p * (self.overhang / self.span)),
            force_b: self.p * ((self.span + self.overhang) / self.span),
            moment_a: T::ZERO,
            moment_b: T::ZERO,
        }
        .checked()
    }

    fn at(&self, x: T, e: T, i: T) -> Result<Response<T>, Error> {
        check_at(x, self.length(), e, i)?;
        let l = self.span;
        let g = self.overhang / l;
        let (two, three, six) = (T::from_f64(2.0), T::from_f64(3.0), T::from_f64(6.0));
        let (v, m, t, d) = if x < l {
            let (xi, xr) = (x / l, (l - x) / l);
            (
                -g,
                -g * xi,
                g * (T::ONE - three * xi * xi) / six,
                g * xi * xr * (T::ONE + xi) / six,
            )
        } else {
            let sg = (x - l) / l;
            let rho = (self.overhang - (x - l)) / l;
            (
                if x >= l + self.overhang {
                    T::ZERO
                } else {
                    T::ONE
                },
                -rho,
                -g / three - sg * (g + rho) / two,
                -sg * (two * g + sg * (two * g + rho)) / six,
            )
        };
        Factors::from_force(self.p, l, e, i).response(v, m, t, d)
    }
}

impl<T: Float> ClosedFormExtremes<T> for OverhangPoint<T> {
    fn extremes(&self, e: T, i: T) -> Result<Extremes<T>, Error> {
        check_stiffness(e, i)?;
        let l = self.span;
        let g = self.overhang / l;
        let f = Factors::from_force(self.p, l, e, i);
        let three = T::from_f64(3.0);
        let r3 = three.sqrt();
        let tip = g * g * (T::ONE + g) / three;
        let mid = g / (T::from_f64(9.0) * r3);
        let deflection = if tip > mid {
            Extreme {
                value: f.deflection * -tip,
                x: l + self.overhang,
            }
        } else {
            Extreme {
                value: f.deflection * mid,
                x: l / r3,
            }
        };
        Extremes {
            moment: Extreme {
                value: f.moment * -g,
                x: l,
            },
            deflection,
        }
        .checked()
    }
}

/// A beam with a uniform load on the full span and right overhang.
/// Use it for a roof beam that sticks out over a porch.
///
/// ```
/// use ricemath_beams::{Beam, overhang::OverhangUniform};
/// let b = OverhangUniform::new(6.0_f64, 2.0, 3.0).unwrap();
/// assert_eq!(b.length(), 8.0);
/// assert_eq!(b.at(8.0, 1.0, 1.0).unwrap().shear, 0.0);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OverhangUniform<T> {
    span: T,
    overhang: T,
    w: T,
}

impl<T: Float> OverhangUniform<T> {
    /// Positive finite `span` and `overhang`, finite downward load per length `w`.
    /// Returns [`Error::InvalidInput`] for the first invalid argument, in that order.
    ///
    /// # Usage
    /// For a uniform load on span plus overhang; for a tip force use [`OverhangPoint::new`].
    /// `overhang` is the length beyond the second support. `w` is a force per unit length, not
    /// the total load. There is no closed-form extreme: use
    /// [`search_extremes`](crate::search_extremes).
    ///
    /// # Errors
    /// [`Error::InvalidInput`], checked in this order: `span` or `overhang` not finite or not
    /// above 0; `w` not finite.
    ///
    /// # Examples
    /// ```
    /// use ricemath_beams::{Beam, OverhangUniform};
    /// let beam = OverhangUniform::new(6.0_f64, 2.0, 3.0)?;
    /// assert!((beam.reactions()?.force_b - 16.0).abs() < 1e-12);
    /// # Ok::<(), ricemath_beams::Error>(())
    /// ```
    ///
    /// # How it fits
    /// The textbook closed forms follow [Euler-Bernoulli beam
    /// theory](https://en.wikipedia.org/wiki/Euler%E2%80%93Bernoulli_beam_theory) with a constant
    /// stiffness `e i`. Read the beam with [`crate::Beam::reactions`] and [`crate::Beam::at`], and
    /// get the peaks from [`crate::search_extremes`] (this type has no exact formula).
    ///
    /// # See also
    /// - [`OverhangPoint::new`]: point force at the free end.
    /// - [`search_extremes`](crate::search_extremes): largest moment and deflection.
    /// - [`SimpleUniform::new`](crate::SimpleUniform::new): no overhang.
    pub fn new(span: T, overhang: T, w: T) -> Result<Self, Error> {
        check_positive("span", span)?;
        check_positive("overhang", overhang)?;
        check_finite("w", w)?;
        Ok(Self { span, overhang, w })
    }
}

impl<T: Float> Beam<T> for OverhangUniform<T> {
    fn length(&self) -> T {
        self.span + self.overhang
    }

    fn reactions(&self) -> Result<Reactions<T>, Error> {
        let f = self.w * self.span;
        let g = self.overhang / self.span;
        let two = T::from_f64(2.0);
        Reactions {
            force_a: f * ((T::ONE - g) * (T::ONE + g) / two),
            force_b: f * ((T::ONE + g) * (T::ONE + g) / two),
            moment_a: T::ZERO,
            moment_b: T::ZERO,
        }
        .checked()
    }

    fn at(&self, x: T, e: T, i: T) -> Result<Response<T>, Error> {
        check_at(x, self.length(), e, i)?;
        let l = self.span;
        let g = self.overhang / l;
        let g2 = g * g;
        let (two, three, four) = (T::from_f64(2.0), T::from_f64(3.0), T::from_f64(4.0));
        let (six, c24) = (T::from_f64(6.0), T::from_f64(24.0));
        let (v, m, t, d) = if x < l {
            let (xi, xr) = (x / l, (l - x) / l);
            (
                (T::ONE - g) * (T::ONE + g) / two - xi,
                xi * (xr - g2) / two,
                -((T::ONE - two * g2) - six * (T::ONE - g2) * xi * xi + four * xi * xi * xi) / c24,
                -xi * xr * ((T::ONE + xi * xr) - two * g2 * (T::ONE + xi)) / c24,
            )
        } else {
            let sg = (x - l) / l;
            let rho = (self.overhang - (x - l)) / l;
            (
                rho,
                -rho * rho / two,
                (T::ONE - four * g2) / c24 - sg * (g2 + g * rho + rho * rho) / six,
                sg * ((T::ONE - four * g2) - sg * (three * g2 + two * g * rho + rho * rho)) / c24,
            )
        };
        Factors::from_force(self.w * l, l, e, i).response(v, m, t, d)
    }
}

/// A uniformly loaded beam with a free overhang beyond each simple support.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OverhangBothUniform<T> {
    left: T,
    span: T,
    right: T,
    w: T,
}

impl<T: Float> OverhangBothUniform<T> {
    /// Construct a beam with supports at `left` and `left + span`.
    ///
    /// # Usage
    /// `left` and `right` are overhang lengths, including zero; `w` is downward positive.
    /// # Errors
    /// Returns [`Error::InvalidInput`] for the first invalid argument: nonfinite or
    /// negative `left`, nonpositive or nonfinite `span`, nonfinite or negative `right`,
    /// then nonfinite `w`.
    /// # Examples
    /// ```
    /// use ricemath_beams::{Beam, overhang::OverhangBothUniform};
    /// let b = OverhangBothUniform::new(2.0_f64, 6.0, 1.0, 3.0)?;
    /// assert_eq!(b.length(), 9.0);
    /// # Ok::<(), ricemath_beams::Error>(())
    /// ```
    /// # How it fits
    /// The textbook closed forms follow [Euler-Bernoulli beam
    /// theory](https://en.wikipedia.org/wiki/Euler%E2%80%93Bernoulli_beam_theory) with a constant
    /// stiffness `e i`. Read the beam with [`crate::Beam::reactions`] and [`crate::Beam::at`], and
    /// get the peaks from [`crate::search_extremes`] (this type has no exact formula).
    ///
    /// # See also
    /// [`OverhangUniform`] for a right overhang; [`crate::search_extremes`] for extrema.
    pub fn new(left: T, span: T, right: T, w: T) -> Result<Self, Error> {
        crate::input::check_non_negative("left", left)?;
        check_positive("span", span)?;
        crate::input::check_non_negative("right", right)?;
        check_finite("w", w)?;
        Ok(Self {
            left,
            span,
            right,
            w,
        })
    }
}

impl<T: Float> Beam<T> for OverhangBothUniform<T> {
    fn length(&self) -> T {
        self.left + self.span + self.right
    }

    fn reactions(&self) -> Result<Reactions<T>, Error> {
        let total = self.w * self.length();
        let a = total * ((self.span + (self.left - self.right)) / self.span / T::from_f64(2.0));
        Reactions {
            force_a: a,
            force_b: total - a,
            moment_a: T::ZERO,
            moment_b: T::ZERO,
        }
        .checked()
    }

    fn at(&self, x: T, e: T, i: T) -> Result<Response<T>, Error> {
        check_at(x, self.length(), e, i)?;
        let (a, b) = (self.left / self.span, self.right / self.span);
        let (a2, b2) = (a * a, b * b);
        let (two, three, four) = (T::from_f64(2.0), T::from_f64(3.0), T::from_f64(4.0));
        let (six, c24) = (T::from_f64(6.0), T::from_f64(24.0));
        let end = self.left + self.span;
        let (v, m, t, d) = if x < self.left {
            let (z, q) = ((self.left - x) / self.span, x / self.span);
            let ta = (-T::ONE + four * a2 + two * b2) / c24;
            (
                -q,
                -q * q / two,
                ta + z * (a2 + a * q + q * q) / six,
                -z * ta - z * z * (three * a2 + two * a * q + q * q) / c24,
            )
        } else if x < end || (self.right == T::ZERO && x == self.length()) {
            let (u, r) = ((x - self.left) / self.span, (end - x) / self.span);
            let q = u * r;
            (
                (r - u + (a - b) * (a + b)) / two,
                (q - a2 * r - b2 * u) / two,
                (-(r - u) * (T::ONE + two * q)
                    + two * a2 * (three * r * r - T::ONE)
                    + two * b2 * (T::ONE - three * u * u))
                    / c24,
                -q * (T::ONE + q - two * a2 * (T::ONE + r) - two * b2 * (T::ONE + u)) / c24,
            )
        } else {
            let (z, q) = ((x - end) / self.span, (self.right - (x - end)) / self.span);
            let tb = (T::ONE - two * a2 - four * b2) / c24;
            (
                q,
                -q * q / two,
                tb - z * (b2 + b * q + q * q) / six,
                z * tb - z * z * (three * b2 + two * b * q + q * q) / c24,
            )
        };
        Factors::from_force(self.w * self.span, self.span, e, i).response(v, m, t, d)
    }
}

/// A point force anywhere on a beam with two simple supports and two free overhangs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OverhangBothPoint<T> {
    left: T,
    span: T,
    right: T,
    a: T,
    p: T,
}
impl<T: Float> OverhangBothPoint<T> {
    /// Construct a beam with supports at `left` and `left + span`.
    /// # Usage
    /// Overhang lengths may be zero; `a` is measured from the beam left end; `p` is downward positive.
    /// # Errors
    /// Returns [`Error::InvalidInput`] for nonfinite inputs, negative overhangs, nonpositive span,
    /// or out-of-beam `a`, checking arguments in order.
    /// # Examples
    /// ```
    /// ricemath_beams::overhang::OverhangBothPoint::new(2.0_f64, 6.0, 1.0, 4.0, 3.0)?;
    /// # Ok::<(), ricemath_beams::Error>(())
    /// ```
    /// # How it fits
    /// The textbook closed forms follow [Euler-Bernoulli beam
    /// theory](https://en.wikipedia.org/wiki/Euler%E2%80%93Bernoulli_beam_theory) with a constant
    /// stiffness `e i`. Read the beam with [`crate::Beam::reactions`] and [`crate::Beam::at`], and
    /// get the peaks from [`crate::search_extremes`] (this type has no exact formula).
    ///
    /// # See also
    /// [`OverhangBothUniform`] for uniform load; [`crate::search_extremes`] for extrema.
    pub fn new(left: T, span: T, right: T, a: T, p: T) -> Result<Self, Error> {
        crate::input::check_non_negative("left", left)?;
        check_positive("span", span)?;
        crate::input::check_non_negative("right", right)?;
        crate::input::check_position("a", a, left + span + right)?;
        check_finite("p", p)?;
        Ok(Self {
            left,
            span,
            right,
            a,
            p,
        })
    }
    fn ratios(&self) -> (T, T) {
        let end = self.left + self.span;
        if self.a > end {
            let distance = if self.a == self.length() {
                self.right
            } else {
                self.a - end
            };
            let g = distance / self.span;
            (T::ONE + g, -g)
        } else if self.a < self.left {
            let g = (self.left - self.a) / self.span;
            (-g, T::ONE + g)
        } else {
            ((self.a - self.left) / self.span, (end - self.a) / self.span)
        }
    }
}
impl<T: Float> Beam<T> for OverhangBothPoint<T> {
    fn length(&self) -> T {
        self.left + self.span + self.right
    }
    fn reactions(&self) -> Result<Reactions<T>, Error> {
        let (alpha, beta) = self.ratios();
        Reactions {
            force_a: self.p * beta,
            force_b: self.p * alpha,
            moment_a: T::ZERO,
            moment_b: T::ZERO,
        }
        .checked()
    }
    fn at(&self, x: T, e: T, i: T) -> Result<Response<T>, Error> {
        check_at(x, self.length(), e, i)?;
        let end = self.left + self.span;
        let flip = self.a < self.left;
        let z = match (flip, x == self.left, x == end) {
            (false, true, _) | (true, _, true) => T::ZERO,
            (false, _, true) | (true, true, _) => self.span,
            (true, _, _) => end - x,
            _ => x - self.left,
        };
        let outside = self.a < self.left || self.a > end;
        let c = if flip {
            self.left - self.a
        } else if self.a == self.length() {
            self.right
        } else {
            self.a - end
        };
        let limit = if outside { self.span + c } else { self.span };
        let u = match z {
            _ if z < T::ZERO => T::ZERO,
            _ if z > limit => limit,
            _ => z,
        };
        let mut y = if outside {
            OverhangPoint::new(self.span, c, self.p)?.at(u, e, i)?
        } else {
            let a = if self.a == end {
                self.span
            } else {
                self.a - self.left
            };
            crate::simple::SimplePoint::new(self.span, a, self.p)?.at(u, e, i)?
        };
        if (flip && x <= self.a) || (self.a > end && x >= self.a) {
            y.moment = T::ZERO;
        }
        if z != u {
            y.deflection = y.deflection + (z - u) * y.slope;
        }
        if flip {
            y.slope = -y.slope;
        }
        let (alpha, beta) = self.ratios();
        let v = if x == self.length() && end == self.length() {
            -alpha
        } else if x < self.left {
            if x >= self.a { -T::ONE } else { T::ZERO }
        } else if x < end {
            if x < self.a { beta } else { -alpha }
        } else if x < self.a {
            T::ONE
        } else {
            T::ZERO
        };
        y.shear = self.p * v;
        y.checked()
    }
}
