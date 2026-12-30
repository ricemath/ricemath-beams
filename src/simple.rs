//! A simply supported span with a point force at any position, and with a full uniform load.
//!
//! Written in the seed of the crate: the model for every beam type (design points B2 to B6,
//! sign rules S1 to S7 and input rules I1 to I7 of `PLAN.md`). The supports are at `x = 0`
//! (A) and `x = span` (B). Each formula uses the ratios `alpha = a / L`, `beta = (L - a) / L`,
//! `xi = x / L` and `xr = (L - x) / L` and the factors of design point B5. The forms have no
//! difference of large terms where a product form exists: the textbook form with
//! `L^2 - b^2 - x^2` loses all digits for a force near the left support, and `L^4` overflows
//! `f32` for a large span.
//!
//! Source: the Euler-Bernoulli beam theory of the standard mechanics textbooks (none was
//! read for the seed: `read: none` in the spec files). The formulas are checked against an
//! exact piecewise integration of the load (route S of `tools/oracle/`).

use crate::float::Float;
use crate::input::{
    Error, check_at, check_finite, check_position, check_positive, check_stiffness,
};
use crate::types::{Beam, ClosedFormExtremes, Extreme, Extremes, Factors, Reactions, Response};

/// A simply supported span with one point force.
/// It gives the support forces, and the shear, moment, slope and deflection at any place. Use it
/// for a plank on two blocks with one load.
///
/// ```
/// use ricemath_beams::{Beam, SimplePoint};
/// // A force of 10 at the middle of a span of 4: each support carries 5, M = P L / 4.
/// let beam = SimplePoint::new(4.0_f64, 2.0, 10.0).unwrap();
/// let r = beam.reactions().unwrap();
/// assert_eq!((r.force_a, r.force_b), (5.0, 5.0));
/// let mid = beam.at(2.0, 1.0, 1.0).unwrap();
/// assert_eq!(mid.moment, 10.0);
/// // Deflection -P L^3 / (48 E I), downward.
/// assert!((mid.deflection + 10.0 * 64.0 / 48.0).abs() < 1e-14);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SimplePoint<T> {
    span: T,
    a: T,
    p: T,
}

impl<T: Float> SimplePoint<T> {
    /// A span of the length `span` with the force `p` (downward positive) at the position `a`.
    ///
    /// # Usage
    /// Use for one concentrated force between two simple supports;
    /// use [`SimpleUniform::new`] for a full uniform load.
    /// `span` is finite and positive; `a` is finite in `0..=span`, measured from the left.
    /// Both use the same length unit; finite `p` is a force, positive downward.
    /// A force at a support is valid. Do not supply a load intensity as `p`.
    ///
    /// # Errors
    /// [`Error::InvalidInput`]: `span` is not finite or not greater than 0 (name `"span"`);
    /// `a` is not finite or not in `0 <= a <= span` (`"a"`); `p` is not finite (`"p"`).
    /// Checks follow argument order.
    ///
    /// # Examples
    /// ```
    /// use ricemath_beams::{Beam, SimplePoint};
    /// // Lengths in m, force in kN.
    /// let beam = SimplePoint::new(4.0_f64, 2.0, 10.0).unwrap();
    /// assert_eq!(beam.reactions().unwrap().force_a, 5.0);
    /// ```
    ///
    /// # How it fits
    /// The textbook closed forms follow [Euler-Bernoulli beam
    /// theory](https://en.wikipedia.org/wiki/Euler%E2%80%93Bernoulli_beam_theory) with a constant
    /// stiffness `e i`. Read the beam with [`crate::Beam::reactions`] and [`crate::Beam::at`], and
    /// get the peaks from [`crate::ClosedFormExtremes::extremes`].
    ///
    /// # See also
    /// [`SimpleUniform::new`] for a full uniform load;
    /// [`crate::LoadedBeam::simple`] for several loads;
    /// [`ClosedFormExtremes::extremes`] for exact-form extreme values.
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

impl<T: Float> Beam<T> for SimplePoint<T> {
    fn length(&self) -> T {
        self.span
    }

    /// `force_a = p * beta`, `force_b = p * alpha`.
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

    /// Left of the force (`x < a`), with `dl = (a - x) / L`:
    /// `V = p beta`, `M = p L beta xi`, `slope = -S beta (alpha (1 + beta) - 3 xi^2) / 6`,
    /// `deflection = -S L beta xi (dl (alpha + xi) + 2 alpha beta) / 6`. At the force and
    /// right of it the mirror form holds (`alpha` and `beta` change places, `xi` becomes
    /// `xr`, `dl` becomes `(x - a) / L`, and the shear and the slope change sign).
    fn at(&self, x: T, e: T, i: T) -> Result<Response<T>, Error> {
        let l = self.span;
        check_at(x, l, e, i)?;
        let (alpha, beta) = self.ratios();
        let (xi, xr) = (x / l, (l - x) / l);
        let two = T::from_f64(2.0);
        let three = T::from_f64(3.0);
        let six = T::from_f64(6.0);
        let ab2 = two * alpha * beta;
        let (v, m, t, d) = if x < self.a {
            let dl = (self.a - x) / l;
            (
                beta,
                beta * xi,
                -beta * (alpha * (T::ONE + beta) - three * xi * xi) / six,
                -beta * xi * (dl * (alpha + xi) + ab2) / six,
            )
        } else {
            let dr = (x - self.a) / l;
            (
                -alpha,
                alpha * xr,
                alpha * (beta * (T::ONE + alpha) - three * xr * xr) / six,
                -alpha * xr * (dr * (beta + xr) + ab2) / six,
            )
        };
        Factors::from_force(self.p, l, e, i).response(v, m, t, d)
    }
}

impl<T: Float> ClosedFormExtremes<T> for SimplePoint<T> {
    /// The largest moment is `p L alpha beta` at `x = a`. The largest deflection is in the
    /// longer part: for `alpha >= beta` at `x = L q` with `q = sqrt(alpha (1 + beta) / 3)`,
    /// value `-S L beta q^3 / 3`; else at `x = L (1 - q)` with
    /// `q = sqrt(beta (1 + alpha) / 3)`, value `-S L alpha q^3 / 3`.
    fn extremes(&self, e: T, i: T) -> Result<Extremes<T>, Error> {
        check_stiffness(e, i)?;
        let l = self.span;
        let (alpha, beta) = self.ratios();
        let f = Factors::from_force(self.p, l, e, i);
        let three = T::from_f64(3.0);
        let deflection = if alpha >= beta {
            let q = (alpha * (T::ONE + beta) / three).sqrt();
            Extreme {
                value: f.deflection * (-beta * q * q * q / three),
                x: l * q,
            }
        } else {
            let q = (beta * (T::ONE + alpha) / three).sqrt();
            Extreme {
                value: f.deflection * (-alpha * q * q * q / three),
                x: l * (T::ONE - q),
            }
        };
        Extremes {
            moment: Extreme {
                value: f.moment * (alpha * beta),
                x: self.a,
            },
            deflection,
        }
        .checked()
    }
}

/// A simply supported span with a uniform load on the full span.
/// Use it for a floor joist that carries a floor.
///
/// ```
/// use ricemath_beams::{Beam, ClosedFormExtremes, SimpleUniform};
/// // w = 2 on a span of 4: M = w L^2 / 8 = 4 at the middle.
/// let beam = SimpleUniform::new(4.0_f64, 2.0).unwrap();
/// let ext = beam.extremes(1.0, 1.0).unwrap();
/// assert_eq!((ext.moment.value, ext.moment.x), (4.0, 2.0));
/// // Deflection -5 w L^4 / (384 E I).
/// assert!((ext.deflection.value + 5.0 * 2.0 * 256.0 / 384.0).abs() < 1e-14);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SimpleUniform<T> {
    span: T,
    w: T,
}

impl<T: Float> SimpleUniform<T> {
    /// A span of the length `span` with the load `w` (downward positive, force for each unit
    /// of length) on the full span.
    ///
    /// # Usage
    /// Use for a full uniform load between two simple supports;
    /// use [`crate::SimplePartialUniform::new`] if only part of the span is loaded.
    /// `span` is a finite positive length; `w` is finite force per unit length,
    /// positive downward. Zero and negative loads are valid.
    /// Keep units consistent: `w` is an intensity, not the total force.
    ///
    /// # Errors
    /// [`Error::InvalidInput`]: `span` is not finite or not greater than 0 (name `"span"`);
    /// `w` is not finite (`"w"`), checked after `span`.
    ///
    /// # Examples
    /// ```
    /// use ricemath_beams::{Beam, SimpleUniform};
    /// // A 6 m span carrying 10 kN/m.
    /// let beam = SimpleUniform::new(6.0_f64, 10.0).unwrap();
    /// assert_eq!(beam.reactions().unwrap().force_a, 30.0);
    /// ```
    ///
    /// # How it fits
    /// The textbook closed forms follow [Euler-Bernoulli beam
    /// theory](https://en.wikipedia.org/wiki/Euler%E2%80%93Bernoulli_beam_theory) with a constant
    /// stiffness `e i`. Read the beam with [`crate::Beam::reactions`] and [`crate::Beam::at`], and
    /// get the peaks from [`crate::ClosedFormExtremes::extremes`].
    ///
    /// # See also
    /// [`SimplePoint::new`] for a concentrated force;
    /// [`crate::SimplePartialUniform::new`] for a partial load;
    /// [`ClosedFormExtremes::extremes`] for exact-form extreme values.
    pub fn new(span: T, w: T) -> Result<Self, Error> {
        check_positive("span", span)?;
        check_finite("w", w)?;
        Ok(Self { span, w })
    }
}

impl<T: Float> Beam<T> for SimpleUniform<T> {
    fn length(&self) -> T {
        self.span
    }

    /// `force_a = force_b = w L / 2`.
    fn reactions(&self) -> Result<Reactions<T>, Error> {
        let half = self.w * self.span / T::from_f64(2.0);
        Reactions {
            force_a: half,
            force_b: half,
            moment_a: T::ZERO,
            moment_b: T::ZERO,
        }
        .checked()
    }

    /// With `q = xi xr`: `V = w L (xr - xi) / 2`, `M = w L^2 q / 2`,
    /// `slope = -S (xr - xi) (1 + 2 q) / 24`, `deflection = -S L q (1 + q) / 24`.
    fn at(&self, x: T, e: T, i: T) -> Result<Response<T>, Error> {
        let l = self.span;
        check_at(x, l, e, i)?;
        let (xi, xr) = (x / l, (l - x) / l);
        let q = xi * xr;
        let two = T::from_f64(2.0);
        let c24 = T::from_f64(24.0);
        Factors::from_force(self.w * l, l, e, i).response(
            (xr - xi) / two,
            q / two,
            -(xr - xi) * (T::ONE + two * q) / c24,
            -q * (T::ONE + q) / c24,
        )
    }
}

impl<T: Float> ClosedFormExtremes<T> for SimpleUniform<T> {
    /// The largest moment is `w L^2 / 8` and the largest deflection is `-5 S L / 384`, both
    /// at `x = L / 2`.
    fn extremes(&self, e: T, i: T) -> Result<Extremes<T>, Error> {
        check_stiffness(e, i)?;
        let l = self.span;
        let f = Factors::from_force(self.w * l, l, e, i);
        let mid = l / T::from_f64(2.0);
        Extremes {
            moment: Extreme {
                value: f.moment / T::from_f64(8.0),
                x: mid,
            },
            deflection: Extreme {
                value: f.deflection * T::from_f64(-5.0) / T::from_f64(384.0),
                x: mid,
            },
        }
        .checked()
    }
}

#[cfg(test)]
mod tests {
    use super::{SimplePoint, SimpleUniform};
    use crate::input::Error;
    use crate::types::{Beam, ClosedFormExtremes};

    #[test]
    fn point_force_values_and_errors() {
        let b = SimplePoint::new(4.0_f64, 1.0, 8.0).unwrap();
        let r = b.reactions().unwrap();
        assert_eq!(
            (r.force_a, r.force_b, r.moment_a, r.moment_b),
            (6.0, 2.0, 0.0, 0.0)
        );
        // The shear at the force is the value on the right side.
        assert_eq!(b.at(1.0, 1.0, 1.0).unwrap().shear, -2.0);
        assert_eq!(b.at(0.5, 1.0, 1.0).unwrap().shear, 6.0);
        assert_eq!(b.at(1.0, 1.0, 1.0).unwrap().moment, 6.0);
        assert_eq!(b.at(0.0, 1.0, 1.0).unwrap().deflection, 0.0);
        assert_eq!(b.at(4.0, 1.0, 1.0).unwrap().deflection, 0.0);
        assert_eq!(b.length(), 4.0);
        assert!(matches!(
            SimplePoint::new(0.0_f64, 0.0, 1.0),
            Err(Error::InvalidInput { name: "span", .. })
        ));
        assert!(matches!(
            SimplePoint::new(4.0_f32, 4.5, 1.0),
            Err(Error::InvalidInput { name: "a", .. })
        ));
        assert!(matches!(
            SimplePoint::new(4.0_f64, 1.0, f64::NAN),
            Err(Error::InvalidInput { name: "p", .. })
        ));
        assert!(matches!(
            b.at(4.5, 1.0, 1.0),
            Err(Error::InvalidInput { name: "x", .. })
        ));
        assert!(matches!(
            b.extremes(1.0, 0.0),
            Err(Error::InvalidInput { name: "i", .. })
        ));
        let big = SimplePoint::new(1e20_f32, 5e19, 1e30).unwrap();
        assert!(matches!(
            big.at(5e19, 1e-30, 1e-30),
            Err(Error::NoValue { .. })
        ));
    }

    #[test]
    fn uniform_load_values_and_errors() {
        let b = SimpleUniform::new(4.0_f64, 2.0).unwrap();
        let r = b.reactions().unwrap();
        assert_eq!((r.force_a, r.force_b), (4.0, 4.0));
        let mid = b.at(2.0, 1.0, 1.0).unwrap();
        assert_eq!((mid.shear, mid.moment, mid.slope), (0.0, 4.0, 0.0));
        assert_eq!(b.at(4.0, 1.0, 1.0).unwrap().shear, -4.0);
        assert_eq!(b.length(), 4.0);
        assert!(matches!(
            SimpleUniform::new(-1.0_f64, 1.0),
            Err(Error::InvalidInput { name: "span", .. })
        ));
        assert!(matches!(
            SimpleUniform::new(1.0_f64, f64::INFINITY),
            Err(Error::InvalidInput { name: "w", .. })
        ));
        assert!(matches!(
            b.at(1.0, f64::NAN, 1.0),
            Err(Error::InvalidInput { name: "e", .. })
        ));
    }
}
