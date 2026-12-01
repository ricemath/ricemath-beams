//! The bounded search for the largest moment and the largest deflection of any beam type.
//!
//! Design point B8 of `PLAN.md`. The checked form is `search_extremes` in
//! `tools/oracle/formulas.py` (`SEARCH_PANELS = 64`, `SEARCH_STEPS = 200`).

use crate::float::Float;
use crate::input::{Error, check_position, check_stiffness};
use crate::types::{Beam, Extreme, Extremes, Response};

const PANELS: u32 = 64;
const STEPS: u32 = 200;

/// The shear locates a moment extreme; the slope locates a deflection extreme.
#[derive(Clone, Copy)]
enum Quantity {
    Shear,
    Slope,
}

struct Side<T> {
    x: T,
    response: Response<T>,
}

struct Best<T> {
    moment: Extreme<T>,
    deflection: Extreme<T>,
}

impl<T: Float> Best<T> {
    fn from_response(response: Response<T>, x: T) -> Self {
        Self {
            moment: Extreme {
                value: response.moment,
                x,
            },
            deflection: Extreme {
                value: response.deflection,
                x,
            },
        }
    }

    fn consider(&mut self, response: Response<T>, x: T) {
        offer(&mut self.moment, response.moment, x);
        offer(&mut self.deflection, response.deflection, x);
    }
}

/// Bounded search for the bending moment and the deflection of largest absolute value.
///
/// The beam is split into 64 equal panels. Candidates are the 65 panel ends, both ends of a
/// bisection of at most 200 steps where the shear or the slope changes sign, and each couple
/// position `c` together with `c * (1 - EPSILON)` when `c > 0`. A candidate replaces the best
/// when its absolute value is larger, or when the absolute values are equal and its `x` is
/// smaller. The sign of the value is kept.
///
/// [`Beam::at`] is called at most `65 + 64 * 2 * 200 + 2` times for each couple. Two sign
/// changes in one panel are not found.
///
/// # Usage
/// Use when the beam has no [`crate::ClosedFormExtremes::extremes`] implementation;
/// prefer that closed form when available. `e` (force per area) and `i` (length to
/// the fourth power) must be finite and positive, in the beam's consistent unit system.
/// Supply every applied couple position in `couples`, finite and in `0..=beam.length()`;
/// use an empty slice if there are none. Omitting a couple can miss a moment extreme.
/// Two sign changes in one panel can be missed; this is a bounded search.
///
/// # Errors
///
/// - [`Error::InvalidInput`] name `"e"` or `"i"`: not finite or not greater than 0; name
///   `"couples"`: a position is not finite or not inside the beam.
/// - An error returned by [`Beam::at`].
/// - [`Error::NoValue`]: a chosen value or position is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_beams::{search_extremes, SimpleUniform};
/// // A 4 m span carrying 2 kN/m; E in kN/m² and I in m⁴.
/// let beam = SimpleUniform::new(4.0_f64, 2.0).unwrap();
/// let ext = search_extremes(&beam, 210.0e6, 8.0e-5, &[]).unwrap();
/// assert_eq!((ext.moment.value, ext.moment.x), (4.0, 2.0));
/// assert!(ext.deflection.value < 0.0);
/// ```
///
/// # See also
/// [`crate::ClosedFormExtremes::extremes`] for exact-form extreme values;
/// [`Beam::at`] for response at one position;
/// [`crate::LoadedBeam::new`] for combined loads and named supports.
pub fn search_extremes<T: Float, B: Beam<T>>(
    beam: &B,
    e: T,
    i: T,
    couples: &[T],
) -> Result<Extremes<T>, Error> {
    check_stiffness(e, i)?;
    let length = beam.length();
    for &c in couples {
        check_position("couples", c, length)?;
    }
    let mut left_x = panel_x(length, 0);
    let mut left = beam.at(left_x, e, i)?;
    let mut best = Best::from_response(left, left_x);
    for j in 1..=PANELS {
        let right_x = panel_x(length, j);
        let right = beam.at(right_x, e, i)?;
        best.consider(right, right_x);
        for quantity in [Quantity::Shear, Quantity::Slope] {
            bisect(
                beam,
                (e, i),
                &mut best,
                Side {
                    x: left_x,
                    response: left,
                },
                Side {
                    x: right_x,
                    response: right,
                },
                quantity,
            )?;
        }
        left_x = right_x;
        left = right;
    }
    for &c in couples {
        let at_c = beam.at(c, e, i)?;
        best.consider(at_c, c);
        if c > T::ZERO {
            let lo = c * (T::ONE - T::EPSILON);
            let at_lo = beam.at(lo, e, i)?;
            best.consider(at_lo, lo);
        }
    }
    Extremes {
        moment: best.moment,
        deflection: best.deflection,
    }
    .checked()
}

/// `x = length * (j / 64)` for `j < 64` (`j / 64` is exact), and `x = length` for `j = 64`.
fn panel_x<T: Float>(length: T, j: u32) -> T {
    if j == PANELS {
        length
    } else {
        length * (T::from_f64(f64::from(j)) / T::from_f64(f64::from(PANELS)))
    }
}

fn offer<T: Float>(best: &mut Extreme<T>, value: T, x: T) {
    let abs_value = value.abs();
    let abs_best = best.value.abs();
    if abs_value > abs_best || (abs_value == abs_best && x < best.x) {
        *best = Extreme { value, x };
    }
}

fn component<T: Float>(response: Response<T>, quantity: Quantity) -> T {
    match quantity {
        Quantity::Shear => response.shear,
        Quantity::Slope => response.slope,
    }
}

/// Strict sign of `reference`: positive means `value > 0`, otherwise `value < 0`.
fn strict_sign<T: Float>(value: T, reference: T) -> bool {
    if reference > T::ZERO {
        value > T::ZERO
    } else {
        value < T::ZERO
    }
}

fn bisect<T: Float, B: Beam<T>>(
    beam: &B,
    stiffness: (T, T),
    best: &mut Best<T>,
    mut left: Side<T>,
    mut right: Side<T>,
    quantity: Quantity,
) -> Result<(), Error> {
    let (e, i) = stiffness;
    let fa = component(left.response, quantity);
    let fb = component(right.response, quantity);
    let (keep_left, reference) = if fa != T::ZERO && !strict_sign(fb, fa) {
        (true, fa)
    } else if fa == T::ZERO && fb != T::ZERO {
        (false, fb)
    } else {
        return Ok(());
    };
    let two = T::from_f64(2.0);
    for _ in 0..STEPS {
        let mid = left.x + (right.x - left.x) / two;
        if !(mid > left.x && mid < right.x) {
            break;
        }
        let response = beam.at(mid, e, i)?;
        if strict_sign(component(response, quantity), reference) == keep_left {
            left = Side { x: mid, response };
        } else {
            right = Side { x: mid, response };
        }
    }
    best.consider(left.response, left.x);
    best.consider(right.response, right.x);
    Ok(())
}
