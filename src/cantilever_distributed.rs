//! Cantilevers fixed at zero with partial uniform or full triangular downward loads.
//! Ratios and factors follow the checked forms named in the item specs.

use crate::float::Float;
use crate::input::{
    Error, check_at, check_finite, check_position, check_positive, check_stiffness,
};
use crate::types::{Beam, ClosedFormExtremes, Extreme, Extremes, Factors, Reactions, Response};

/// A cantilever with uniform load `w` between `a1` and `a2`.
/// Use it for a shelf with books on the middle part.
///
/// ```
/// use ricemath_beams::{Beam, cantilever_distributed::CantileverPartialUniform};
/// let b = CantileverPartialUniform::new(8.0_f64, 2.0, 6.0, 3.0).unwrap();
/// assert_eq!(b.reactions().unwrap().force_a, 12.0);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CantileverPartialUniform<T> {
    length: T,
    a1: T,
    a2: T,
    w: T,
}
impl<T: Float> CantileverPartialUniform<T> {
    /// Requires positive finite length, `0 <= a1 < a2 <= length`, and finite `w`.
    ///
    /// # Usage
    /// For a uniform load on a part of the cantilever; for the full length use
    /// [`CantileverUniform::new`](crate::CantileverUniform::new). `w` is a force per unit
    /// length, downward positive. `a1` and `a2` are positions from the fixed end: `a2` is the
    /// end of the load, not its length. An empty load (`a1 == a2`) is rejected.
    ///
    /// # Errors
    /// [`Error::InvalidInput`], checked in this order: `length` not finite or not above 0; `a1`
    /// or `a2` not finite or outside `0..=length`; `a2 <= a1` (names `a2`); `w` not finite.
    ///
    /// # Examples
    /// ```
    /// use ricemath_beams::{Beam, CantileverPartialUniform};
    /// let beam = CantileverPartialUniform::new(8.0_f64, 2.0, 6.0, 3.0)?;
    /// assert_eq!(beam.reactions()?.moment_a, -48.0);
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
    /// - [`CantileverUniform::new`](crate::CantileverUniform::new): load on the full length.
    /// - [`SimplePartialUniform::new`](crate::SimplePartialUniform::new): on a simple span.
    pub fn new(length: T, a1: T, a2: T, w: T) -> Result<Self, Error> {
        check_positive("length", length)?;
        check_position("a1", a1, length)?;
        check_position("a2", a2, length)?;
        if a2 <= a1 {
            return Err(Error::InvalidInput {
                name: "a2",
                reason: "must be greater than a1",
            });
        }
        check_finite("w", w)?;
        Ok(Self { length, a1, a2, w })
    }
}

// Shape values at the load boundaries, from the checked form `_cpu_parts`.
fn cpu_parts<T: Float>(l: T, a1: T, a2: T) -> (T, T, T, T, T, T) {
    let (al1, al2, g) = (a1 / l, a2 / l, (a2 - a1) / l);
    let (two, six) = (T::from_f64(2.0), T::from_f64(6.0));
    let kap = (al1 + al2) / two;
    let t1 = -al1 * al2 / two;
    let d1 = -al1 * al1 * (two * kap + g / two) / six;
    let t2 = t1 - g * g / six;
    let d2 = d1 + t1 * g - g * g * g / T::from_f64(8.0);
    (g, kap, t1, d1, t2, d2)
}
impl<T: Float> Beam<T> for CantileverPartialUniform<T> {
    fn length(&self) -> T {
        self.length
    }
    fn reactions(&self) -> Result<Reactions<T>, Error> {
        let f = self.w * (self.a2 - self.a1);
        Reactions {
            force_a: f,
            force_b: T::ZERO,
            moment_a: -(f * ((self.a1 + self.a2) / T::from_f64(2.0))),
            moment_b: T::ZERO,
        }
        .checked()
    }
    fn at(&self, x: T, e: T, i: T) -> Result<Response<T>, Error> {
        let l = self.length;
        check_at(x, self.length(), e, i)?;
        let (g, kap, t1, d1, t2, d2) = cpu_parts(l, self.a1, self.a2);
        let xi = x / l;
        let (two, three, six, c24) = (
            T::from_f64(2.0),
            T::from_f64(3.0),
            T::from_f64(6.0),
            T::from_f64(24.0),
        );
        let (v, m, t, d) = if x < self.a1 {
            let dk = ((self.a1 - x) + (self.a2 - x)) / (two * l);
            (
                T::ONE,
                -dk,
                -xi * (kap + dk) / two,
                -xi * xi * (two * kap + dk) / six,
            )
        } else if x <= self.a2 {
            let (u, r) = ((x - self.a1) / l, (self.a2 - x) / l);
            (
                r / g,
                -r * r / (two * g),
                t1 - u * (g * g + g * r + r * r) / (six * g),
                d1 + t1 * u - u * u * (three * g * g + two * g * r + r * r) / (c24 * g),
            )
        } else {
            (T::ZERO, T::ZERO, t2, d2 + t2 * ((x - self.a2) / l))
        };
        Factors::from_force(self.w * (self.a2 - self.a1), l, e, i).response(v, m, t, d)
    }
}
impl<T: Float> ClosedFormExtremes<T> for CantileverPartialUniform<T> {
    fn extremes(&self, e: T, i: T) -> Result<Extremes<T>, Error> {
        check_stiffness(e, i)?;
        let l = self.length;
        let f = Factors::from_force(self.w * (self.a2 - self.a1), l, e, i);
        let (_, kap, _, _, t2, d2) = cpu_parts(l, self.a1, self.a2);
        Extremes {
            moment: Extreme {
                value: f.moment * -kap,
                x: T::ZERO,
            },
            deflection: Extreme {
                value: f.deflection * (d2 + t2 * ((l - self.a2) / l)),
                x: l,
            },
        }
        .checked()
    }
}

/// A cantilever with a load decreasing linearly from `w` at zero to zero at `length`.
/// Use it for loose soil that leans on a short wall.
///
/// ```
/// use ricemath_beams::{Beam, cantilever_distributed::CantileverTriangular};
/// let b = CantileverTriangular::new(8.0_f64, 3.0).unwrap();
/// assert_eq!(b.reactions().unwrap().force_a, 12.0);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CantileverTriangular<T> {
    length: T,
    w: T,
}
impl<T: Float> CantileverTriangular<T> {
    /// Requires positive finite length and finite `w` (downward positive).
    ///
    /// # Usage
    /// For a load that falls in a straight line from `w` at the fixed end to 0 at the free end;
    /// for a constant load use [`CantileverUniform::new`](crate::CantileverUniform::new).
    /// `length > 0`; `w` is the peak force per unit length, not the total load (`w * length / 2`).
    /// A load that rises towards the free end is not this case.
    ///
    /// # Errors
    /// [`Error::InvalidInput`], checked in this order: `length` not finite or not above 0; `w`
    /// not finite.
    ///
    /// # Examples
    /// ```
    /// use ricemath_beams::{Beam, CantileverTriangular};
    /// let beam = CantileverTriangular::new(8.0_f64, 3.0)?;
    /// assert_eq!(beam.reactions()?.force_a, 12.0);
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
    /// - [`CantileverUniform::new`](crate::CantileverUniform::new): constant intensity.
    /// - [`LoadedBeam::new`](crate::LoadedBeam::new): any straight-line distributed load.
    pub fn new(length: T, w: T) -> Result<Self, Error> {
        check_positive("length", length)?;
        check_finite("w", w)?;
        Ok(Self { length, w })
    }
}
impl<T: Float> Beam<T> for CantileverTriangular<T> {
    fn length(&self) -> T {
        self.length
    }
    fn reactions(&self) -> Result<Reactions<T>, Error> {
        let f = self.w * self.length;
        Reactions {
            force_a: f / T::from_f64(2.0),
            force_b: T::ZERO,
            moment_a: -(f * self.length) / T::from_f64(6.0),
            moment_b: T::ZERO,
        }
        .checked()
    }
    fn at(&self, x: T, e: T, i: T) -> Result<Response<T>, Error> {
        let l = self.length;
        check_at(x, self.length(), e, i)?;
        let (xi, xr) = (x / l, (l - x) / l);
        let r2 = xr * xr;
        let (two, three, four) = (T::from_f64(2.0), T::from_f64(3.0), T::from_f64(4.0));
        Factors::from_force(self.w * l, l, e, i).response(
            r2 / two,
            -r2 * xr / T::from_f64(6.0),
            -xi * (T::ONE + xr) * (T::ONE + r2) / T::from_f64(24.0),
            -xi * xi * (four + three * xr + two * r2 + r2 * xr) / T::from_f64(120.0),
        )
    }
}
impl<T: Float> ClosedFormExtremes<T> for CantileverTriangular<T> {
    fn extremes(&self, e: T, i: T) -> Result<Extremes<T>, Error> {
        check_stiffness(e, i)?;
        let l = self.length;
        let f = Factors::from_force(self.w * l, l, e, i);
        Extremes {
            moment: Extreme {
                value: -f.moment / T::from_f64(6.0),
                x: T::ZERO,
            },
            deflection: Extreme {
                value: -f.deflection / T::from_f64(30.0),
                x: l,
            },
        }
        .checked()
    }
}
