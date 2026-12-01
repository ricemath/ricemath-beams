//! A span supported at zero and `span`, with a free end at `span + overhang`.

use crate::float::Float;
use crate::input::{Error, check_at, check_finite, check_positive, check_stiffness};
use crate::types::{Beam, ClosedFormExtremes, Extreme, Extremes, Factors, Reactions, Response};

/// A beam with a point force at the free end of its right overhang.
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
    /// # Errors
    /// Returns [`Error::InvalidInput`] for the first invalid argument.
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
    /// # Errors
    /// Returns [`Error::InvalidInput`] for the first invalid argument.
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
