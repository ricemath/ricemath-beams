//! Simply supported spans with partial uniform or triangular distributed loads.

use crate::float::Float;
use crate::input::{
    Error, check_at, check_finite, check_position, check_positive, check_stiffness,
};
use crate::types::{Beam, ClosedFormExtremes, Extreme, Extremes, Factors, Reactions, Response};

/// Supports at 0 and `span`, with downward-positive uniform load `w` on `[a1, a2]`.
/// Use it for a pile of bricks that lies on a part of a plank.
///
/// ```
/// use ricemath_beams::{Beam, simple_distributed::SimplePartialUniform};
/// let b = SimplePartialUniform::new(8.0_f64, 2.0, 6.0, 3.0).unwrap();
/// assert_eq!(b.reactions().unwrap().force_a, 6.0);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SimplePartialUniform<T> {
    span: T,
    a1: T,
    a2: T,
    w: T,
}

impl<T: Float> SimplePartialUniform<T> {
    /// Creates a partial uniform load on a positive finite span.
    ///
    /// # Usage
    /// Use for a uniform load over part of a simply supported span;
    /// use [`crate::SimpleUniform::new`] for a full uniform load.
    /// `span` is a finite positive length; finite positions satisfy `0 <= a1 < a2 <= span`.
    /// Finite `w` is force per unit length, positive downward; all lengths use the same unit.
    /// `a1` and `a2` are measured from the left, not widths. A zero-width interval is invalid.
    ///
    /// # Errors
    /// [`Error::InvalidInput`] for nonfinite inputs, a nonpositive `span`,
    /// positions outside the span, or `a2 <= a1` (name `"a2"`), checked in argument order.
    ///
    /// # Examples
    /// ```
    /// use ricemath_beams::{Beam, SimplePartialUniform};
    /// // A load of 3 kN/m from 2 m to 6 m on an 8 m span.
    /// let beam = SimplePartialUniform::new(8.0_f64, 2.0, 6.0, 3.0).unwrap();
    /// assert_eq!(beam.reactions().unwrap().force_a, 6.0);
    /// ```
    ///
    /// # How it fits
    /// The textbook closed forms follow [Euler-Bernoulli beam
    /// theory](https://en.wikipedia.org/wiki/Euler%E2%80%93Bernoulli_beam_theory) with a constant
    /// stiffness `e i`. Read the beam with [`crate::Beam::reactions`] and [`crate::Beam::at`], and
    /// get the peaks from [`crate::search_extremes`] (this type has no exact formula).
    ///
    /// # See also
    /// [`crate::SimpleUniform::new`] for a full uniform load;
    /// [`SimpleTriangular::new`] for a full triangular load;
    /// [`crate::search_extremes`] for bounded extreme values.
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
}

impl<T: Float> Beam<T> for SimplePartialUniform<T> {
    fn length(&self) -> T {
        self.span
    }

    fn reactions(&self) -> Result<Reactions<T>, Error> {
        let f = self.w * (self.a2 - self.a1);
        let two = T::from_f64(2.0);
        Reactions {
            force_a: f * (((self.span - self.a1) + (self.span - self.a2)) / (two * self.span)),
            force_b: f * ((self.a1 + self.a2) / (two * self.span)),
            moment_a: T::ZERO,
            moment_b: T::ZERO,
        }
        .checked()
    }

    /// Evaluates the three load regions; invalid inputs or nonfinite results give an error.
    fn at(&self, x: T, e: T, i: T) -> Result<Response<T>, Error> {
        check_at(x, self.length(), e, i)?;
        let l = self.span;
        let (a1, a2) = (self.a1, self.a2);
        let c = a2 - a1;
        let (al1, al2, be1, be2) = (a1 / l, a2 / l, (l - a1) / l, (l - a2) / l);
        let two = T::from_f64(2.0);
        let six = T::from_f64(6.0);
        let twelve = T::from_f64(12.0);
        let (kap, kapr, xi, xr, g) = (
            (al1 + al2) / two,
            (be1 + be2) / two,
            x / l,
            (l - x) / l,
            c / l,
        );
        let (v, m, t, d) = if x < a1 {
            let aa = al1 * (T::ONE + be1) + al2 * (T::ONE + be2);
            let br = ((a1 - x) / l) * (al1 + xi)
                + two * al1 * be1
                + ((a2 - x) / l) * (al2 + xi)
                + two * al2 * be2;
            (
                kapr,
                kapr * xi,
                -kapr * (aa - six * xi * xi) / twelve,
                -kapr * xi * br / twelve,
            )
        } else if x < a2 {
            let aa = al1 * (T::ONE + be1) + al2 * (T::ONE + be2);
            let u = (x - a1) / l;
            (
                kapr - u / g,
                kapr * xi - u * u / (two * g),
                -kapr * (aa - six * xi * xi) / twelve - u * u * u / (six * g),
                -kapr * xi * (aa - two * xi * xi) / twelve
                    - u * u * u * u / (T::from_f64(24.0) * g),
            )
        } else {
            let bb = be1 * (T::ONE + al1) + be2 * (T::ONE + al2);
            let br = ((x - a1) / l) * (be1 + xr)
                + two * al1 * be1
                + ((x - a2) / l) * (be2 + xr)
                + two * al2 * be2;
            (
                -kap,
                kap * xr,
                kap * (bb - six * xr * xr) / twelve,
                -kap * xr * br / twelve,
            )
        };
        Factors::from_force(self.w * c, l, e, i).response(v, m, t, d)
    }
}

/// Supports at 0 and `span`, with load increasing linearly from 0 to `w`.
/// Positive `w` acts downward.
/// Use it for water that pushes on a sloping beam.
///
/// ```
/// use ricemath_beams::{Beam, simple_distributed::SimpleTriangular};
/// let b = SimpleTriangular::new(6.0_f64, 3.0).unwrap();
/// assert_eq!(b.reactions().unwrap().force_b, 6.0);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SimpleTriangular<T> {
    span: T,
    w: T,
}

impl<T: Float> SimpleTriangular<T> {
    /// Creates a triangular load on a positive finite span, with finite `w`.
    ///
    /// # Usage
    /// Use for a load rising linearly from zero at the left support to `w` at the right;
    /// use [`crate::LoadedBeam::simple`] for other linear load profiles.
    /// `span` is a finite positive length; `w` is finite force per unit length,
    /// positive downward. Keep force and length units consistent.
    /// `w` is the right-end intensity, not the average intensity or total force.
    ///
    /// # Errors
    /// [`Error::InvalidInput`] for a nonfinite or nonpositive `span`, then nonfinite `w`.
    ///
    /// # Examples
    /// ```
    /// use ricemath_beams::{Beam, SimpleTriangular};
    /// // A 6 m span with intensity rising from zero to 3 kN/m.
    /// let beam = SimpleTriangular::new(6.0_f64, 3.0).unwrap();
    /// assert_eq!(beam.reactions().unwrap().force_b, 6.0);
    /// ```
    ///
    /// # How it fits
    /// The textbook closed forms follow [Euler-Bernoulli beam
    /// theory](https://en.wikipedia.org/wiki/Euler%E2%80%93Bernoulli_beam_theory) with a constant
    /// stiffness `e i`. Read the beam with [`crate::Beam::reactions`] and [`crate::Beam::at`], and
    /// get the peaks from [`crate::ClosedFormExtremes::extremes`].
    ///
    /// # See also
    /// [`SimplePartialUniform::new`] for a uniform load on part of the span;
    /// [`crate::LoadedBeam::simple`] for general linear loads;
    /// [`ClosedFormExtremes::extremes`] for exact-form extreme values.
    pub fn new(span: T, w: T) -> Result<Self, Error> {
        check_positive("span", span)?;
        check_finite("w", w)?;
        Ok(Self { span, w })
    }
}

impl<T: Float> Beam<T> for SimpleTriangular<T> {
    fn length(&self) -> T {
        self.span
    }

    fn reactions(&self) -> Result<Reactions<T>, Error> {
        let f = self.w * self.span;
        Reactions {
            force_a: f / T::from_f64(6.0),
            force_b: f / T::from_f64(3.0),
            moment_a: T::ZERO,
            moment_b: T::ZERO,
        }
        .checked()
    }

    /// Evaluates the span; invalid inputs or nonfinite results give an error.
    fn at(&self, x: T, e: T, i: T) -> Result<Response<T>, Error> {
        check_at(x, self.length(), e, i)?;
        let l = self.span;
        let (xi, xr) = (x / l, (l - x) / l);
        let x2 = xi * xi;
        let three = T::from_f64(3.0);
        let seven = T::from_f64(7.0);
        let c360 = T::from_f64(360.0);
        Factors::from_force(self.w * l, l, e, i).response(
            (T::ONE - three * x2) / T::from_f64(6.0),
            xi * xr * (T::ONE + xi) / T::from_f64(6.0),
            -(seven - T::from_f64(30.0) * x2 + T::from_f64(15.0) * x2 * x2) / c360,
            -xi * xr * (T::ONE + xi) * (seven - three * x2) / c360,
        )
    }
}

impl<T: Float> ClosedFormExtremes<T> for SimpleTriangular<T> {
    /// Gives signed extrema; invalid stiffness or nonfinite results give an error.
    fn extremes(&self, e: T, i: T) -> Result<Extremes<T>, Error> {
        check_stiffness(e, i)?;
        let l = self.span;
        let f = Factors::from_force(self.w * l, l, e, i);
        let three = T::from_f64(3.0);
        let r3 = three.sqrt();
        let q = (T::ONE - (T::from_f64(8.0) / T::from_f64(15.0)).sqrt()).sqrt();
        Extremes {
            moment: Extreme {
                value: f.moment / (T::from_f64(9.0) * r3),
                x: l / r3,
            },
            deflection: Extreme {
                value: f.deflection
                    * (-q * (T::ONE - q) * (T::ONE + q) * (T::from_f64(7.0) - three * q * q)
                        / T::from_f64(360.0)),
                x: l * q,
            },
        }
        .checked()
    }
}
