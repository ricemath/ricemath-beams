//! Continuous Euler-Bernoulli beams on simple supports, with constant stiffness.
//! Each span carries a uniform load and one point force. End supports carry no moment.

use crate::float::Float;
use crate::input::{Error, check_at, check_finite, check_position, check_positive};
use crate::simple::{SimplePoint, SimpleUniform};
use crate::simple_moments::SimpleEndMoments;
use crate::types::{Beam, Response, SpanEnds, SpanLoad};

const BAD_INDEX: Error = Error::NoValue {
    reason: "index out of range",
};

fn get<T: Copy>(a: &[T], i: usize) -> Result<T, Error> {
    a.get(i).copied().ok_or(BAD_INDEX)
}

fn put<T>(a: &mut [T], i: usize, v: T) -> Result<(), Error> {
    *a.get_mut(i).ok_or(BAD_INDEX)? = v;
    Ok(())
}

fn length_at<T: Float>(spans: &[SpanLoad<T>], i: usize) -> Result<T, Error> {
    spans.get(i).map(|s| s.length).ok_or(BAD_INDEX)
}

fn check_spans<T: Float, const N: usize>(spans: &[SpanLoad<T>; N]) -> Result<(), Error> {
    if N == 0 {
        return Err(Error::InvalidInput {
            name: "spans",
            reason: "must contain at least one span",
        });
    }
    for s in spans {
        check_positive("spans", s.length)?;
        check_finite("spans", s.w)?;
        check_finite("spans", s.p)?;
        check_position("spans", s.a, s.length)?;
    }
    Ok(())
}

/// Returns span end moments and shears for a continuous beam on simple supports.
///
/// Solves Clapeyron's three-moment equation
/// `M[q-1] L[q-1] + 2 M[q] (L[q-1] + L[q]) + M[q+1] L[q] = -(tr[q-1] + tl[q])`
/// by the Thomas algorithm, with zero moments at the two outer supports.
///
/// # Usage
/// For the end moments and shears of all spans; for values inside a span use
/// [`continuous_at`]. Each span has `length > 0`, a uniform load `w` (force per length) and one
/// force `p` (both downward positive, 0 for none) at `0 <= a <= length` from its left support.
/// The two outer supports are simple. `a` is local to the span, also when `p` is 0.
/// Prefer `f64`: this solver forms `length^3`, which can overflow `f32` for long spans.
///
/// # Errors
/// [`Error::InvalidInput`] named `spans`: no spans (`N = 0`), a length not finite or not above
/// 0, `w` or `p` not finite, or `a` outside its span. [`Error::NoValue`]: a result is not finite.
///
/// # Examples
/// ```
/// use ricemath_beams::{SpanLoad, continuous_span_ends};
/// let spans = [SpanLoad { length: 4.0_f64, w: 3.0, p: 0.0, a: 0.0 }; 2];
/// let ends = continuous_span_ends(&spans)?;
/// assert_eq!(ends[0].moment_right, -6.0);
/// # Ok::<(), ricemath_beams::Error>(())
/// ```
///
/// # See also
/// - [`continuous_at`]: shear, moment, slope and deflection at a position.
/// - [`SimpleEndMoments`]: one span with known end moments.
pub fn continuous_span_ends<T: Float, const N: usize>(
    spans: &[SpanLoad<T>; N],
) -> Result<[SpanEnds<T>; N], Error> {
    check_spans(spans)?;
    let (two, four) = (T::from_f64(2.0), T::from_f64(4.0));
    let mut tl = [T::ZERO; N];
    let mut tr = [T::ZERO; N];
    for ((s, tlq), trq) in spans.iter().zip(tl.iter_mut()).zip(tr.iter_mut()) {
        let (l, w, p, a) = (s.length, s.w, s.p, s.a);
        let b = l - a;
        let u = w * l * l * l / four;
        *tlq = u + p * a * b * (l + b) / l;
        *trq = u + p * a * b * (l + a) / l;
    }
    // ms[q] is the moment at support q; the final support is implicitly zero.
    let mut ms = [T::ZERO; N];
    if N > 1 {
        let mut diag = [T::ZERO; N];
        let mut rhs = [T::ZERO; N];
        for q in 1..N {
            let d = two * (length_at(spans, q - 1)? + length_at(spans, q)?);
            put(&mut diag, q - 1, d)?;
            put(&mut rhs, q - 1, -(get(&tr, q - 1)? + get(&tl, q)?))?;
        }
        for q in 1..N - 1 {
            let f = length_at(spans, q)? / get(&diag, q - 1)?;
            let d = get(&diag, q)? - f * length_at(spans, q)?;
            put(&mut diag, q, d)?;
            let r = get(&rhs, q)? - f * get(&rhs, q - 1)?;
            put(&mut rhs, q, r)?;
        }
        let last = get(&rhs, N - 2)? / get(&diag, N - 2)?;
        put(&mut ms, N - 1, last)?;
        for q in (0..N - 2).rev() {
            let m = (get(&rhs, q)? - length_at(spans, q + 1)? * get(&ms, q + 2)?) / get(&diag, q)?;
            put(&mut ms, q + 1, m)?;
        }
    }
    let zero = SpanEnds {
        moment_left: T::ZERO,
        moment_right: T::ZERO,
        shear_left: T::ZERO,
        shear_right: T::ZERO,
    };
    let mut ends = [zero; N];
    for (q, (s, slot)) in spans.iter().zip(ends.iter_mut()).enumerate() {
        let moment_left = get(&ms, q)?;
        let moment_right = ms.get(q + 1).copied().unwrap_or(T::ZERO);
        let g = (moment_right - moment_left) / s.length;
        let shear_left = s.w * s.length / two + s.p * ((s.length - s.a) / s.length) + g;
        let shear_right = -(s.w * s.length / two + s.p * (s.a / s.length)) + g;
        if ![moment_left, moment_right, shear_left, shear_right]
            .iter()
            .all(|v| v.is_finite())
        {
            return Err(Error::NoValue {
                reason: "nonfinite span end result",
            });
        }
        *slot = SpanEnds {
            moment_left,
            moment_right,
            shear_left,
            shear_right,
        };
    }
    Ok(ends)
}

/// Evaluates one span of a continuous beam with constant stiffness `e * i`.
///
/// Adds the simple-span uniform, point-force and end-moment responses, in that order,
/// using the three-moment solution for the end moments (`E I * deflection'' = moment`).
///
/// # Usage
/// For the state at one position; for the support values only use [`continuous_span_ends`].
/// `span` is a zero-based index below `N`; `x` is from the left support of that span
/// (`0 <= x <= length`), not from the end of the beam. `e > 0` and `i > 0`, in the units of the
/// loads and lengths. Spans are as in [`continuous_span_ends`]. Each call solves all spans.
///
/// # Errors
/// [`Error::InvalidInput`], checked in this order: `spans` (as [`continuous_span_ends`]);
/// `span >= N`; `x` outside the span; `e` or `i` not finite or not above 0.
/// [`Error::NoValue`]: a result is not finite.
///
/// # Examples
/// ```
/// use ricemath_beams::{SpanLoad, continuous_at};
/// let spans = [SpanLoad { length: 4.0_f64, w: 3.0, p: 0.0, a: 0.0 }; 2];
/// assert_eq!(continuous_at(&spans, 0, 4.0, 1.0, 1.0)?.moment, -6.0);
/// # Ok::<(), ricemath_beams::Error>(())
/// ```
///
/// # See also
/// - [`continuous_span_ends`]: end moments and shears of all spans.
/// - [`SimpleUniform`]: a single span without continuity.
pub fn continuous_at<T: Float, const N: usize>(
    spans: &[SpanLoad<T>; N],
    span: usize,
    x: T,
    e: T,
    i: T,
) -> Result<Response<T>, Error> {
    check_spans(spans)?;
    if span >= N {
        return Err(Error::InvalidInput {
            name: "span",
            reason: "must be less than the span count",
        });
    }
    let s = spans.get(span).copied().ok_or(BAD_INDEX)?;
    check_at(x, s.length, e, i)?;
    let ends = get(&continuous_span_ends(spans)?, span)?;
    let uniform = SimpleUniform::new(s.length, s.w)?.at(x, e, i)?;
    let point = SimplePoint::new(s.length, s.a, s.p)?.at(x, e, i)?;
    let moments =
        SimpleEndMoments::new(s.length, ends.moment_left, ends.moment_right)?.at(x, e, i)?;
    Response {
        shear: uniform.shear + point.shear + moments.shear,
        moment: uniform.moment + point.moment + moments.moment,
        slope: uniform.slope + point.slope + moments.slope,
        deflection: uniform.deflection + point.deflection + moments.deflection,
    }
    .checked()
}
