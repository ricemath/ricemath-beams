//! Superposition of caller-owned point forces, couples and linear distributed loads.
//! The simple-span engine follows design point B7 and the checked `load_terms`, `_start`,
//! `engine_react` and `engine_at` forms in `tools/oracle/formulas.py`.

use crate::float::Float;
use crate::input::{Error, check_at, check_finite, check_position, check_positive};
use crate::singularity::bracket;
use crate::types::{Beam, Load, Reactions, Response};

/// A simply supported span borrowing a slice of loads; an empty slice is valid.
///
/// ```
/// use ricemath_beams::{Beam, Load, superposition::LoadedBeam};
/// let loads = [Load::Point { a: 2.0, p: 10.0 }];
/// let beam = LoadedBeam::simple(4.0_f64, &loads).unwrap();
/// assert_eq!(beam.reactions().unwrap().force_a, 5.0);
/// assert_eq!(beam.at(2.0, 1.0, 1.0).unwrap().moment, 10.0);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LoadedBeam<'a, T> {
    length: T,
    loads: &'a [Load<T>],
}

impl<'a, T: Float> LoadedBeam<'a, T> {
    /// Checks the length first, then each point force, clockwise couple or distributed load.
    ///
    /// # Errors
    /// [`Error::InvalidInput`]: `length` must be finite and positive; `loads` must have
    /// finite values, positions in the span, and `a2 > a1` for each distributed load.
    pub fn simple(length: T, loads: &'a [Load<T>]) -> Result<Self, Error> {
        check_positive("length", length)?;
        for load in loads {
            match *load {
                Load::Point { a, p } => {
                    check_position("loads", a, length)?;
                    check_finite("loads", p)?;
                }
                Load::Couple { a, m } => {
                    check_position("loads", a, length)?;
                    check_finite("loads", m)?;
                }
                Load::Distributed { a1, a2, w1, w2 } => {
                    check_position("loads", a1, length)?;
                    check_position("loads", a2, length)?;
                    check_finite("loads", w1)?;
                    check_finite("loads", w2)?;
                    if a2 <= a1 {
                        return Err(Error::InvalidInput {
                            name: "loads",
                            reason: "a2 must be greater than a1",
                        });
                    }
                }
            }
        }
        Ok(Self { length, loads })
    }

    fn terms(load: Load<T>, x: T) -> [T; 4] {
        let z = T::ZERO;
        let two = T::from_f64(2.0);
        let six = T::from_f64(6.0);
        let twenty_four = T::from_f64(24.0);
        let one_twenty = T::from_f64(120.0);
        match load {
            Load::Point { a, p } => {
                if x < a {
                    return [z; 4];
                }
                let u = x - a;
                [
                    p * bracket(x, a, 0),
                    p * u,
                    p * u * u / two,
                    p * u * u * u / six,
                ]
            }
            Load::Couple { a, m } => {
                if x < a {
                    return [z; 4];
                }
                let u = x - a;
                [z, -m * bracket(x, a, 0), -m * u, -m * u * u / two]
            }
            Load::Distributed { a1, a2, w1, w2 } => {
                if x < a1 {
                    return [z; 4];
                }
                let c = a2 - a1;
                let k = (w2 - w1) / c;
                let u = if x <= a2 { x - a1 } else { c };
                let v = w1 * u + k * u * u / two;
                let m = w1 * u * u / two + k * u * u * u / six;
                let t = w1 * u * u * u / six + k * u * u * u * u / twenty_four;
                let d = w1 * u * u * u * u / twenty_four + k * u * u * u * u * u / one_twenty;
                if x <= a2 {
                    return [v, m, t, d];
                }
                let s = x - a2;
                [
                    v,
                    m + v * s,
                    t + m * s + v * s * s / two,
                    d + t * s + m * s * s / two + v * s * s * s / six,
                ]
            }
        }
    }

    fn sums(&self, x: T) -> [T; 4] {
        let mut out = [T::ZERO; 4];
        for &load in self.loads {
            for (sum, term) in out.iter_mut().zip(Self::terms(load, x)) {
                *sum = *sum + term;
            }
        }
        out
    }

    fn start(&self) -> (T, T, T) {
        let [_, lm, _, ld] = self.sums(self.length);
        let l = self.length;
        let ra = lm / l;
        (
            ra,
            T::ZERO,
            (ld + -T::ONE * ra * l * l * l / T::from_f64(6.0)) / l,
        )
    }
}

impl<T: Float> Beam<T> for LoadedBeam<'_, T> {
    /// The span length.
    fn length(&self) -> T {
        self.length
    }

    /// Upward support forces, with zero end moments; nonfinite results give `NoValue`.
    fn reactions(&self) -> Result<Reactions<T>, Error> {
        let (ra, _, _) = self.start();
        Reactions {
            force_a: ra,
            force_b: self.sums(self.length)[0] - ra,
            moment_a: T::ZERO,
            moment_b: T::ZERO,
        }
        .checked()
    }

    /// Checks `x`, `e`, `i` in order; includes loads at `x` and checks finite results.
    fn at(&self, x: T, e: T, i: T) -> Result<Response<T>, Error> {
        check_at(x, self.length, e, i)?;
        let (ra, ma, t0) = self.start();
        let [lv, lm, lt, ld] = self.sums(x);
        let two = T::from_f64(2.0);
        let six = T::from_f64(6.0);
        Response {
            shear: ra - lv,
            moment: ma + ra * x - lm,
            slope: (t0 + ma * x + ra * x * x / two - lt) / e / i,
            deflection: (t0 * x + ma * x * x / two + ra * x * x * x / six - ld) / e / i,
        }
        .checked()
    }
}
