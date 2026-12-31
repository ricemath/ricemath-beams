//! Continuous Euler-Bernoulli beams on simple supports, with constant stiffness.
//! Each span carries a uniform load and one point force. End supports carry no moment.

use crate::float::Float;
use crate::input::{
    Error, check_at, check_finite, check_position, check_positive, check_stiffness,
};
use crate::search::search_extremes;
use crate::simple::{SimplePoint, SimpleUniform};
use crate::simple_moments::SimpleEndMoments;
use crate::types::{Beam, Extreme, Extremes, Reactions, Response, SpanEnds, SpanLoad};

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
/// Use it for a floor beam that rests on several walls.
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
/// # How it fits
/// The beam is [statically indeterminate](https://en.wikipedia.org/wiki/Statically_indeterminate).
/// The method is the [three-moment
/// equation](https://en.wikipedia.org/wiki/Theorem_of_three_moments). After this call,
/// [`continuous_at`] reads one place inside a span, and [`continuous_extremes`] gives the largest
/// values of each span.
///
/// # See also
/// - [`continuous_at`]: shear, moment, slope and deflection at a position.
/// - [`SimpleEndMoments`]: one span with known end moments.
///
/// # References
///
/// Method: `docs/methods/continuous.md#continuous_span_ends`.
/// Source `clapeyron1857` (Clapeyron, Benoit Paul Emile, 1857), locator missing: not read; the name is given for the reader.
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
/// Use it to read shear, moment, slope and deflection at one place of such a beam.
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
/// # How it fits
/// The end moments come from the [three-moment
/// equation](https://en.wikipedia.org/wiki/Theorem_of_three_moments), as in
/// [`continuous_span_ends`]. [`continuous_extremes`] gives the largest values of each span.
///
/// # See also
/// - [`continuous_span_ends`]: end moments and shears of all spans.
/// - [`SimpleUniform`]: a single span without continuity.
///
/// # References
///
/// Method: `docs/methods/continuous.md#continuous_at`.
/// Source `clapeyron1857` (Clapeyron, Benoit Paul Emile, 1857), locator missing: not read; the name is given for the reader.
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

/// One span as a [`Beam`]: the simple-span uniform, point-force and end-moment parts, added.
struct SpanBeam<T: Float> {
    length: T,
    uniform: SimpleUniform<T>,
    point: SimplePoint<T>,
    moments: SimpleEndMoments<T>,
}

impl<T: Float> Beam<T> for SpanBeam<T> {
    fn length(&self) -> T {
        self.length
    }

    fn reactions(&self) -> Result<Reactions<T>, Error> {
        let (u, p, m) = (
            self.uniform.reactions()?,
            self.point.reactions()?,
            self.moments.reactions()?,
        );
        Ok(Reactions {
            force_a: u.force_a + p.force_a + m.force_a,
            force_b: u.force_b + p.force_b + m.force_b,
            moment_a: u.moment_a + p.moment_a + m.moment_a,
            moment_b: u.moment_b + p.moment_b + m.moment_b,
        })
    }

    fn at(&self, x: T, e: T, i: T) -> Result<Response<T>, Error> {
        let (u, p, m) = (
            self.uniform.at(x, e, i)?,
            self.point.at(x, e, i)?,
            self.moments.at(x, e, i)?,
        );
        Response {
            shear: u.shear + p.shear + m.shear,
            moment: u.moment + p.moment + m.moment,
            slope: u.slope + p.slope + m.slope,
            deflection: u.deflection + p.deflection + m.deflection,
        }
        .checked()
    }
}

/// Finds the largest moment and the largest deflection of each span of a continuous beam.
/// Use it to find the peaks of every span of a continuous beam.
///
/// Solves the end moments once ([`continuous_span_ends`]), then searches each span with
/// [`search_extremes`] (design point B8) on the sum of the simple-span responses, as
/// [`continuous_at`] does.
///
/// # Usage
/// For the extreme values of every span. Spans, `e` and `i` are as in [`continuous_at`]. Each
/// `x` in the result is from the left support of its span. The result holds one [`Extremes`] for
/// each span, in span order. Moment and deflection carry the sign of S1 to S7.
///
/// # Errors
/// [`Error::InvalidInput`], checked in this order: `spans` (as [`continuous_span_ends`]);
/// `e` or `i` not finite or not above 0. [`Error::NoValue`]: a result is not finite.
///
/// # Examples
/// ```
/// use ricemath_beams::SpanLoad;
/// use ricemath_beams::continuous::continuous_extremes;
/// let spans = [SpanLoad { length: 4.0_f64, w: 3.0, p: 0.0, a: 0.0 }; 2];
/// let ext = continuous_extremes(&spans, 1.0, 1.0)?;
/// assert_eq!(ext[0].moment.value, -6.0);
/// # Ok::<(), ricemath_beams::Error>(())
/// ```
///
/// # See also
/// - [`continuous_at`]: the state at one position.
/// - [`continuous_span_ends`]: end moments and shears of all spans.
///
/// # References
///
/// Method: `docs/methods/continuous.md#continuous_extremes`.
/// Source: not complete yet; the function is in docs/missing-citations.txt.
pub fn continuous_extremes<T: Float, const N: usize>(
    spans: &[SpanLoad<T>; N],
    e: T,
    i: T,
) -> Result<[Extremes<T>; N], Error> {
    check_spans(spans)?;
    check_stiffness(e, i)?;
    let ends = continuous_span_ends(spans)?;
    let none = Extreme {
        value: T::ZERO,
        x: T::ZERO,
    };
    let mut out = [Extremes {
        moment: none,
        deflection: none,
    }; N];
    for ((s, end), slot) in spans.iter().zip(ends.iter()).zip(out.iter_mut()) {
        let beam = SpanBeam {
            length: s.length,
            uniform: SimpleUniform::new(s.length, s.w)?,
            point: SimplePoint::new(s.length, s.a, s.p)?,
            moments: SimpleEndMoments::new(s.length, end.moment_left, end.moment_right)?,
        };
        *slot = search_extremes(&beam, e, i, &[])?;
    }
    Ok(out)
}

#[rustfmt::skip]
#[path = "generated/continuous.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::SpanBeam;
    use crate::{Beam, SimpleEndMoments, SimplePoint, SimpleUniform};

    #[test]
    fn span_reactions_add_all_three_load_parts() {
        // Given a span with all three load parts, when reactions are requested,
        // then force and moment equilibrium give these exact dyadic values.
        let beam = SpanBeam {
            length: 8.0_f64,
            uniform: SimpleUniform::new(8.0, 2.0).unwrap(),
            point: SimplePoint::new(8.0, 2.0, 8.0).unwrap(),
            moments: SimpleEndMoments::new(8.0, -4.0, 12.0).unwrap(),
        };
        let r = beam.reactions().unwrap();
        assert_eq!(r.force_a.to_bits(), 16.0_f64.to_bits());
        assert_eq!(r.force_b.to_bits(), 8.0_f64.to_bits());
        assert_eq!(r.moment_a.to_bits(), 0.0_f64.to_bits());
        assert_eq!(r.moment_b.to_bits(), 0.0_f64.to_bits());
    }

    #[test]
    fn support_moment_zero_bits_survive_a_negative_end_moment_gradient() {
        // Given a negative end-moment gradient, when zero support moments are
        // summed, then addition produces positive zero even though the part has -0.
        let beam = SpanBeam {
            length: 8.0_f64,
            uniform: SimpleUniform::new(8.0, 2.0).unwrap(),
            point: SimplePoint::new(8.0, 2.0, 8.0).unwrap(),
            moments: SimpleEndMoments::new(8.0, 12.0, -4.0).unwrap(),
        };
        let r = beam.reactions().unwrap();
        assert_eq!(r.moment_a.to_bits(), 0.0_f64.to_bits());
        assert_eq!(r.moment_b.to_bits(), 0.0_f64.to_bits());
    }
}
