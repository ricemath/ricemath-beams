//! Simply supported spans with an applied couple or prescribed end moments.
//!
//! Checked forms: `simple_couple_react`, `simple_couple_at`,
//! `simple_end_moments_react`, and `simple_end_moments_at` in `tools/oracle/formulas.py`.
//! Extreme values use `search_extremes`; neither type has a closed form in release 0.1.

use crate::float::Float;
use crate::input::{Error, check_at, check_finite, check_position, check_positive};
use crate::types::{Beam, Factors, Reactions, Response};

/// A simply supported span with a clockwise-positive couple at `a`.
/// Use it for a bracket that twists the beam.
///
/// ```
/// use ricemath_beams::{Beam, simple_moments::SimpleCouple};
/// let beam = SimpleCouple::new(8.0_f64, 3.0, 16.0).unwrap();
/// assert_eq!(beam.reactions().unwrap().force_b, 2.0);
/// assert_eq!(beam.at(3.0, 1.0, 1.0).unwrap().moment, 10.0);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SimpleCouple<T> {
    span: T,
    a: T,
    m: T,
}

impl<T: Float> SimpleCouple<T> {
    /// Creates a span with a finite couple `m` at `0 <= a <= span`.
    ///
    /// # Usage
    /// Use for one applied couple on a simply supported span;
    /// use [`SimpleEndMoments::new`] for prescribed end bending moments.
    /// `span` is a finite positive length; `a` is finite in `0..=span`, measured from the left.
    /// Finite `m` has units of force times length and is positive clockwise.
    /// Use consistent length units. At `a`, the returned moment is the right-side value.
    ///
    /// # Errors
    /// [`Error::InvalidInput`] for a nonfinite or nonpositive `span`,
    /// a nonfinite or out-of-span `a`, or a nonfinite `m`, checked in that order.
    ///
    /// # Examples
    /// ```
    /// use ricemath_beams::{Beam, SimpleCouple};
    /// // Lengths in m, couple in kN m.
    /// let beam = SimpleCouple::new(8.0_f64, 3.0, 16.0).unwrap();
    /// assert_eq!(beam.reactions().unwrap().force_b, 2.0);
    /// ```
    ///
    /// # How it fits
    /// A [couple](https://en.wikipedia.org/wiki/Couple_(mechanics)) is a pure twist. The textbook
    /// closed forms follow [Euler-Bernoulli beam
    /// theory](https://en.wikipedia.org/wiki/Euler%E2%80%93Bernoulli_beam_theory) with a constant
    /// stiffness `e i`. Read the beam with [`crate::Beam::reactions`] and [`crate::Beam::at`], and
    /// get the peaks from [`crate::search_extremes`] (this type has no exact formula).
    ///
    /// # See also
    /// [`SimpleEndMoments::new`] for prescribed end moments;
    /// [`crate::LoadedBeam::simple`] for combined loads;
    /// [`crate::search_extremes`] with `a` in the couple-position slice.
    pub fn new(span: T, a: T, m: T) -> Result<Self, Error> {
        check_positive("span", span)?;
        check_position("a", a, span)?;
        check_finite("m", m)?;
        Ok(Self { span, a, m })
    }
}

impl<T: Float> Beam<T> for SimpleCouple<T> {
    fn length(&self) -> T {
        self.span
    }

    /// Opposite support forces balance the couple; overflow gives [`Error::NoValue`].
    fn reactions(&self) -> Result<Reactions<T>, Error> {
        let r = self.m / self.span;
        Reactions {
            force_a: -r,
            force_b: r,
            moment_a: r * T::ZERO,
            moment_b: r * T::ZERO,
        }
        .checked()
    }

    /// Returns the right-side moment at the couple. Invalid `x`, `e`, `i` give
    /// [`Error::InvalidInput`] in that order; nonfinite results give [`Error::NoValue`].
    fn at(&self, x: T, e: T, i: T) -> Result<Response<T>, Error> {
        let l = self.span;
        check_at(x, self.length(), e, i)?;
        let (al, be, xi, xr) = (self.a / l, (l - self.a) / l, x / l, (l - x) / l);
        let three = T::from_f64(3.0);
        let six = T::from_f64(6.0);
        let (m, t, d) = if x < self.a {
            (
                -xi,
                (T::ONE - three * be * be - three * xi * xi) / six,
                xi * (xr * (T::ONE + xi) - three * be * be) / six,
            )
        } else {
            (
                xr,
                (T::ONE - three * al * al - three * xr * xr) / six,
                -xr * (xi * (T::ONE + xr) - three * al * al) / six,
            )
        };
        Factors::from_moment(self.m, l, e, i).response(-T::ONE, m, t, d)
    }
}

/// A simply supported span with sagging-positive bending moments `ma` and `mb` at its ends.
/// Use it when a joint at each end holds a known bending moment.
///
/// ```
/// use ricemath_beams::{Beam, simple_moments::SimpleEndMoments};
/// let beam = SimpleEndMoments::new(8.0_f64, -2.0, 6.0).unwrap();
/// assert_eq!(beam.at(0.0, 1.0, 1.0).unwrap().moment, -2.0);
/// assert_eq!(beam.at(8.0, 1.0, 1.0).unwrap().moment, 6.0);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SimpleEndMoments<T> {
    span: T,
    ma: T,
    mb: T,
}

impl<T: Float> SimpleEndMoments<T> {
    /// Creates a span with finite end moments and no other load.
    ///
    /// # Usage
    /// Use for prescribed end bending moments on a simply supported span with no other load;
    /// use [`SimpleCouple::new`] for an applied clockwise-positive couple.
    /// `span` is a finite positive length; `ma` and `mb` are finite moments
    /// (force times length) at the left and right ends, both positive for sagging.
    /// Keep units consistent. Do not interpret these signs as applied clockwise couples.
    ///
    /// # Errors
    /// [`Error::InvalidInput`] for a nonfinite or nonpositive `span`,
    /// a nonfinite `ma`, or a nonfinite `mb`, checked in that order.
    ///
    /// # Examples
    /// ```
    /// use ricemath_beams::{Beam, SimpleEndMoments};
    /// // Span in m, end bending moments in kN m.
    /// let beam = SimpleEndMoments::new(8.0_f64, -2.0, 6.0).unwrap();
    /// assert_eq!(beam.reactions().unwrap().force_a, 1.0);
    /// ```
    ///
    /// # How it fits
    /// The textbook closed forms follow [Euler-Bernoulli beam
    /// theory](https://en.wikipedia.org/wiki/Euler%E2%80%93Bernoulli_beam_theory) with a constant
    /// stiffness `e i`. Read the beam with [`crate::Beam::reactions`] and [`crate::Beam::at`], and
    /// get the peaks from [`crate::search_extremes`] (this type has no exact formula).
    ///
    /// # See also
    /// [`SimpleCouple::new`] for one applied couple;
    /// [`crate::continuous_span_ends`] for moments from adjacent spans;
    /// [`crate::search_extremes`] for bounded extreme values.
    pub fn new(span: T, ma: T, mb: T) -> Result<Self, Error> {
        check_positive("span", span)?;
        check_finite("ma", ma)?;
        check_finite("mb", mb)?;
        Ok(Self { span, ma, mb })
    }
}

impl<T: Float> Beam<T> for SimpleEndMoments<T> {
    fn length(&self) -> T {
        self.span
    }

    /// Opposite forces balance the end moments; overflow gives [`Error::NoValue`].
    fn reactions(&self) -> Result<Reactions<T>, Error> {
        let r = (self.mb - self.ma) / self.span;
        Reactions {
            force_a: r,
            force_b: -r,
            moment_a: r * T::ZERO,
            moment_b: r * T::ZERO,
        }
        .checked()
    }

    /// Interpolates the end moments. Invalid `x`, `e`, `i` give
    /// [`Error::InvalidInput`] in that order; nonfinite results give [`Error::NoValue`].
    fn at(&self, x: T, e: T, i: T) -> Result<Response<T>, Error> {
        let l = self.span;
        check_at(x, self.length(), e, i)?;
        let (xi, xr) = (x / l, (l - x) / l);
        let (sa, sb) = ((self.ma / e) * (l / i), (self.mb / e) * (l / i));
        let two = T::from_f64(2.0);
        let three = T::from_f64(3.0);
        let six = T::from_f64(6.0);
        Response {
            shear: (self.mb - self.ma) / l,
            moment: self.ma * xr + self.mb * xi,
            slope: sa * (-(two - six * xi + three * xi * xi) / six)
                + sb * (-(T::ONE - three * xi * xi) / six),
            deflection: (sa * l) * (-xi * xr * (T::ONE + xr) / six)
                + (sb * l) * (-xi * xr * (T::ONE + xi) / six),
        }
        .checked()
    }
}
