//! Cantilevers fixed at `x = 0` and free at `x = length`, with a point force or full uniform
//! load. The ratio forms follow the checked forms named in the specs; signs follow S1 to S7.

use crate::float::Float;
use crate::input::{
    Error, check_at, check_finite, check_position, check_positive, check_stiffness,
};
use crate::types::{Beam, ClosedFormExtremes, Extreme, Extremes, Factors, Reactions, Response};

/// A cantilever with a downward-positive point force at `a`.
/// Use it for a shelf bracket with one load.
///
/// ```
/// use ricemath_beams::{Beam, cantilever::CantileverPoint};
/// let beam = CantileverPoint::new(4.0_f64, 2.0, 3.0).unwrap();
/// assert_eq!(beam.reactions().unwrap().moment_a, -6.0);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CantileverPoint<T> {
    length: T,
    a: T,
    p: T,
}

impl<T: Float> CantileverPoint<T> {
    /// Construct a cantilever of positive finite `length`, with `0 <= a <= length` and finite `p`.
    ///
    /// # Usage
    /// For one point force on a cantilever fixed at `x = 0`; for a load on the full length use
    /// [`CantileverUniform::new`]. `length > 0` and `0 <= a <= length` (length units); `p` is a
    /// finite force, downward positive. Use one unit system, also for the later `e` and `i`.
    /// `a` is measured from the fixed end, not from the free end.
    ///
    /// # Errors
    /// [`Error::InvalidInput`], checked in this order: `length` not finite or not above 0; `a`
    /// not finite or outside `0..=length`; `p` not finite.
    ///
    /// # Examples
    /// ```
    /// use ricemath_beams::{Beam, CantileverPoint};
    /// let beam = CantileverPoint::new(4.0_f64, 2.0, 3.0)?;
    /// assert_eq!(beam.reactions()?.force_a, 3.0);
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
    /// - [`CantileverUniform::new`]: uniform load on the full length.
    /// - [`CantileverPartialUniform::new`](crate::CantileverPartialUniform::new): load on a part.
    /// - [`LoadedBeam::new`](crate::LoadedBeam::new): several loads by superposition.
    ///
    /// # References
    ///
    /// Method: `docs/methods/cantilever.md#cantileverpointnew`.
    /// Source: derived in this repository, see the method section.
    pub fn new(length: T, a: T, p: T) -> Result<Self, Error> {
        check_positive("length", length)?;
        check_position("a", a, length)?;
        check_finite("p", p)?;
        Ok(Self { length, a, p })
    }
}

impl<T: Float> Beam<T> for CantileverPoint<T> {
    fn length(&self) -> T {
        self.length
    }

    fn reactions(&self) -> Result<Reactions<T>, Error> {
        Reactions {
            force_a: self.p,
            force_b: T::ZERO,
            moment_a: -(self.p * self.a),
            moment_b: T::ZERO,
        }
        .checked()
    }

    fn at(&self, x: T, e: T, i: T) -> Result<Response<T>, Error> {
        check_at(x, self.length(), e, i)?;
        let l = self.length;
        let (al, xi) = (self.a / l, x / l);
        let two = T::from_f64(2.0);
        let six = T::from_f64(6.0);
        let (v, m, t, d) = if x < self.a {
            let dl = (self.a - x) / l;
            (
                T::ONE,
                -dl,
                -xi * (al + dl) / two,
                -xi * xi * (two * al + dl) / six,
            )
        } else {
            let dr = (x - self.a) / l;
            (
                T::ZERO,
                T::ZERO,
                -al * al / two,
                -al * al * (two * xi + dr) / six,
            )
        };
        Factors::from_force(self.p, l, e, i).response(v, m, t, d)
    }
}

impl<T: Float> ClosedFormExtremes<T> for CantileverPoint<T> {
    fn extremes(&self, e: T, i: T) -> Result<Extremes<T>, Error> {
        check_stiffness(e, i)?;
        let l = self.length;
        let f = Factors::from_force(self.p, l, e, i);
        let (al, be) = (self.a / l, (l - self.a) / l);
        Extremes {
            moment: Extreme {
                value: f.moment * -al,
                x: T::ZERO,
            },
            deflection: Extreme {
                value: f.deflection * (-al * al * (T::from_f64(2.0) + be) / T::from_f64(6.0)),
                x: l,
            },
        }
        .checked()
    }
}

/// A cantilever with a downward-positive uniform load on its full length.
/// Use it for a balcony slab that carries its own weight.
///
/// ```
/// use ricemath_beams::{ClosedFormExtremes, cantilever::CantileverUniform};
/// let beam = CantileverUniform::new(4.0_f64, 2.0).unwrap();
/// assert_eq!(beam.extremes(1.0, 1.0).unwrap().moment.value, -16.0);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CantileverUniform<T> {
    length: T,
    w: T,
}

impl<T: Float> CantileverUniform<T> {
    /// Construct a cantilever of positive finite `length` with finite load intensity `w`.
    ///
    /// # Usage
    /// For a uniform load on the whole cantilever; for a part of it use
    /// [`CantileverPartialUniform::new`](crate::CantileverPartialUniform::new). `length > 0`;
    /// `w` is a finite force per unit length, downward positive. Do not give the total load as
    /// `w`, and keep one unit system, also for the later `e` and `i`.
    ///
    /// # Errors
    /// [`Error::InvalidInput`], checked in this order: `length` not finite or not above 0; `w`
    /// not finite.
    ///
    /// # Examples
    /// ```
    /// use ricemath_beams::{Beam, CantileverUniform};
    /// let beam = CantileverUniform::new(4.0_f64, 2.0)?;
    /// assert_eq!(beam.reactions()?.moment_a, -16.0);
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
    /// - [`CantileverPoint::new`]: one point force.
    /// - [`CantileverTriangular::new`](crate::CantileverTriangular::new): load falling to zero.
    ///
    /// # References
    ///
    /// Method: `docs/methods/cantilever.md#cantileveruniformnew`.
    /// Source: derived in this repository, see the method section.
    pub fn new(length: T, w: T) -> Result<Self, Error> {
        check_positive("length", length)?;
        check_finite("w", w)?;
        Ok(Self { length, w })
    }
}

impl<T: Float> Beam<T> for CantileverUniform<T> {
    fn length(&self) -> T {
        self.length
    }

    fn reactions(&self) -> Result<Reactions<T>, Error> {
        let f = self.w * self.length;
        Reactions {
            force_a: f,
            force_b: T::ZERO,
            moment_a: -(f * self.length) / T::from_f64(2.0),
            moment_b: T::ZERO,
        }
        .checked()
    }

    fn at(&self, x: T, e: T, i: T) -> Result<Response<T>, Error> {
        check_at(x, self.length(), e, i)?;
        let l = self.length;
        let (xi, xr) = (x / l, (l - x) / l);
        Factors::from_force(self.w * l, l, e, i).response(
            xr,
            -xr * xr / T::from_f64(2.0),
            -xi * (T::ONE + xr + xr * xr) / T::from_f64(6.0),
            -xi * xi * (T::from_f64(3.0) + T::from_f64(2.0) * xr + xr * xr) / T::from_f64(24.0),
        )
    }
}

impl<T: Float> ClosedFormExtremes<T> for CantileverUniform<T> {
    fn extremes(&self, e: T, i: T) -> Result<Extremes<T>, Error> {
        check_stiffness(e, i)?;
        let l = self.length;
        let f = Factors::from_force(self.w * l, l, e, i);
        Extremes {
            moment: Extreme {
                value: -f.moment / T::from_f64(2.0),
                x: T::ZERO,
            },
            deflection: Extreme {
                value: -f.deflection / T::from_f64(8.0),
                x: l,
            },
        }
        .checked()
    }
}
