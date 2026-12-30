//! A cantilever fixed at `x = 0`, with a clockwise-positive couple at its free end.
//! The moment is `-m` everywhere, including `x = length` (sign rule S5).
//! Formulas use the ratios and moment factors of design point B5.

use crate::float::Float;
use crate::input::{Error, check_at, check_finite, check_positive, check_stiffness};
use crate::types::{Beam, ClosedFormExtremes, Extreme, Extremes, Factors, Reactions, Response};

/// A cantilever with a couple `m` at the free end.
/// Use it for a lever that you turn at its tip.
///
/// The length must be finite and positive; the couple must be finite.
/// Evaluation rejects invalid positions or stiffness and nonfinite results.
///
/// ```
/// use ricemath_beams::cantilever_couple::CantileverEndCouple;
/// use ricemath_beams::{Beam, ClosedFormExtremes};
/// let beam = CantileverEndCouple::new(4.0_f64, 2.0).unwrap();
/// assert_eq!(beam.reactions().unwrap().moment_a, -2.0);
/// assert_eq!(beam.at(4.0, 1.0, 1.0).unwrap().moment, -2.0);
/// let ext = beam.extremes(1.0, 1.0).unwrap();
/// assert_eq!((ext.deflection.value, ext.deflection.x), (-16.0, 4.0));
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CantileverEndCouple<T> {
    length: T,
    m: T,
}

impl<T: Float> CantileverEndCouple<T> {
    /// A cantilever of `length` with a clockwise-positive end couple `m`.
    ///
    /// # Usage
    /// For a couple at the free end only; for a couple elsewhere use
    /// [`LoadedBeam::new`](crate::LoadedBeam::new). `length > 0`; `m` is a finite moment
    /// (force times length), clockwise positive. The moment of the beam is `-m`, so check the
    /// sign. Do not mix length units between `m`, `length` and the later `e` and `i`.
    ///
    /// # Errors
    /// [`Error::InvalidInput`], checked in this order: `length` not finite or not above 0; `m`
    /// not finite.
    ///
    /// # Examples
    /// ```
    /// use ricemath_beams::CantileverEndCouple;
    /// assert!(CantileverEndCouple::new(8.0_f32, -3.0).is_ok());
    /// assert!(CantileverEndCouple::new(0.0_f32, 3.0).is_err());
    /// ```
    ///
    /// # How it fits
    /// A [couple](https://en.wikipedia.org/wiki/Couple_(mechanics)) is a pure twist. The textbook
    /// closed forms follow [Euler-Bernoulli beam
    /// theory](https://en.wikipedia.org/wiki/Euler%E2%80%93Bernoulli_beam_theory) with a constant
    /// stiffness `e i`. Read the beam with [`crate::Beam::reactions`] and [`crate::Beam::at`], and
    /// get the peaks from [`crate::ClosedFormExtremes::extremes`].
    ///
    /// # See also
    /// - [`CantileverPoint::new`](crate::CantileverPoint::new): a force, not a couple.
    /// - [`SimpleCouple::new`](crate::SimpleCouple::new): a couple on a simple span.
    pub fn new(length: T, m: T) -> Result<Self, Error> {
        check_positive("length", length)?;
        check_finite("m", m)?;
        Ok(Self { length, m })
    }
}

impl<T: Float> Beam<T> for CantileverEndCouple<T> {
    fn length(&self) -> T {
        self.length
    }

    /// Only the fixed-end moment is nonzero: `moment_a = -m`.
    fn reactions(&self) -> Result<Reactions<T>, Error> {
        Reactions {
            force_a: T::ZERO,
            force_b: T::ZERO,
            moment_a: -self.m,
            moment_b: T::ZERO,
        }
        .checked()
    }

    /// Zero shear and constant moment, with slope and deflection fixed to zero at the root.
    fn at(&self, x: T, e: T, i: T) -> Result<Response<T>, Error> {
        check_at(x, self.length(), e, i)?;
        let xi = x / self.length;
        Factors::from_moment(self.m, self.length, e, i).response(
            T::ZERO,
            -T::ONE,
            -xi,
            -xi * xi / T::from_f64(2.0),
        )
    }
}

impl<T: Float> ClosedFormExtremes<T> for CantileverEndCouple<T> {
    /// The constant moment is reported at the root; the largest deflection is at the tip.
    fn extremes(&self, e: T, i: T) -> Result<Extremes<T>, Error> {
        check_stiffness(e, i)?;
        let f = Factors::from_moment(self.m, self.length, e, i);
        Extremes {
            moment: Extreme {
                value: -f.moment,
                x: T::ZERO,
            },
            deflection: Extreme {
                value: -f.deflection / T::from_f64(2.0),
                x: self.length,
            },
        }
        .checked()
    }
}
