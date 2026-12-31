//! Continuous Euler-Bernoulli beams by the general (direct) stiffness method.
//!
//! `N` spans lie in a line. Each of the `N + 1` nodes is free, pinned or fixed, each span has
//! its own length, `e`, `i` and any list of [`Load`]s. Each node has two degrees of freedom: the
//! deflection `v` (upward) and the slope (counterclockwise). The element matrix is the cubic
//! (Hermite) matrix of a span with constant `e * i`; the fixed-end forces and the response
//! between the nodes come from [`LoadedBeam`] with [`Supports::FixedFixed`], so a result is the
//! exact Euler-Bernoulli solution, apart from rounding. The block tridiagonal system is solved
//! in arrays of the const generic length `N`, without allocation. The sign rules are S1 to S7
//! of `PLAN.md`; the crate has no units.
//!
//! Citation: the direct stiffness method of structural analysis, textbook theory
//! (`read: none`, locator missing). The reference values of `tests/stiffness.rs` come from
//! `tools/oracle/gen_stiffness.py`, which does not use this method.

use crate::float::Float;
use crate::input::{Error, check_position, check_positive};
use crate::superposition::LoadedBeam;
use crate::types::{Beam, Load, Reactions, Response, Supports};

/// The support at one node.
///
/// # Examples
/// ```
/// use ricemath_beams::stiffness::NodeSupport;
/// assert_ne!(NodeSupport::Pinned, NodeSupport::Fixed);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NodeSupport {
    /// No support: the node can deflect and turn (a free end, or a joint of two spans).
    Free,
    /// The deflection is 0; the node can turn (a simple support).
    Pinned,
    /// The deflection and the slope are 0.
    Fixed,
}

/// One span with its stiffness and loads.
///
/// `length`, `e` and `i` are finite and greater than 0, in consistent units. The positions of
/// `loads` are from the left node of the span, `0 <= a <= length`; the signs and the rules are
/// those of [`LoadedBeam::new`]. A load at a node belongs to one of the two spans, not to both.
///
/// # Examples
/// ```
/// use ricemath_beams::{Load, stiffness::StiffnessSpan};
/// let loads = [Load::Point { a: 2.0, p: 10.0 }];
/// let span = StiffnessSpan { length: 4.0_f64, e: 210.0e6, i: 8.0e-5, loads: &loads };
/// assert_eq!(span.loads.len(), 1);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StiffnessSpan<'a, T> {
    /// The span length.
    pub length: T,
    /// The modulus of elasticity of the span.
    pub e: T,
    /// The second moment of area of the span.
    pub i: T,
    /// The loads of the span (may be empty).
    pub loads: &'a [Load<T>],
}

/// The solution at the two ends of one span.
///
/// `ends.force_a` and `ends.force_b` are the forces (upward positive) that the left and right
/// node give to the span. `ends.moment_a` and `ends.moment_b` are the bending moments (sagging
/// positive) at the left and right end, outside any couple applied there through this span. The
/// support reaction of an inner node is `force_b` of the span on its left plus `force_a` of the
/// span on its right. At a free node that sum is 0.
///
/// # Examples
/// ```
/// use ricemath_beams::stiffness::{NodeSupport, StiffnessSpan, stiffness_solve};
/// let span = StiffnessSpan { length: 4.0_f64, e: 1.0, i: 1.0, loads: &[] };
/// let out = stiffness_solve(&[span], &[NodeSupport::Pinned; 2])?;
/// assert_eq!(out[0].slope_a, 0.0);
/// # Ok::<(), ricemath_beams::Error>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpanSolution<T> {
    /// Forces and bending moments at the ends.
    pub ends: Reactions<T>,
    /// Deflection of the left node (upward positive, length).
    pub deflection_a: T,
    /// Slope of the left node (radians, counterclockwise positive).
    pub slope_a: T,
    /// Deflection of the right node.
    pub deflection_b: T,
    /// Slope of the right node.
    pub slope_b: T,
}

type Vector<T> = [T; 2];
type Matrix<T> = [[T; 2]; 2];

const BAD_INDEX: Error = Error::NoValue {
    reason: "index out of range",
};

fn mul<T: Float>(m: Matrix<T>, v: Vector<T>) -> Vector<T> {
    let [[a, b], [c, d]] = m;
    let [x, y] = v;
    [a * x + b * y, c * x + d * y]
}

fn product<T: Float>(m: Matrix<T>, n: Matrix<T>) -> Matrix<T> {
    let [[a, b], [c, d]] = n;
    let [p, r] = mul(m, [a, c]);
    let [q, s] = mul(m, [b, d]);
    [[p, q], [r, s]]
}

fn transpose<T: Float>([[a, b], [c, d]]: Matrix<T>) -> Matrix<T> {
    [[a, c], [b, d]]
}

/// Inverse of a positive definite matrix by elimination (no determinant, which can overflow).
fn inverse<T: Float>([[a, b], [c, d]]: Matrix<T>) -> Matrix<T> {
    let p = T::ONE / a;
    let l = c * p;
    let q = T::ONE / (d - l * b);
    let u = p * b;
    [[p + u * q * l, -u * q], [-q * l, q]]
}

/// Which of the two degrees of freedom of a node are held.
fn held(s: NodeSupport) -> [bool; 2] {
    [s != NodeSupport::Free, s == NodeSupport::Fixed]
}

/// Removes held degrees of freedom: zero rows and columns.
fn mask<T: Float>(m: &mut Matrix<T>, rows: [bool; 2], cols: [bool; 2]) {
    for (row, held_row) in m.iter_mut().zip(rows) {
        for (value, held_col) in row.iter_mut().zip(cols) {
            if held_row || held_col {
                *value = T::ZERO;
            }
        }
    }
}

/// Solves one node block `d x = r`; a held degree of freedom gives `x = 0`.
fn pivot<T: Float>(mut d: Matrix<T>, r: &mut Vector<T>, support: NodeSupport) -> Matrix<T> {
    let h = held(support);
    mask(&mut d, h, h);
    let [h0, h1] = h;
    let [[a, _], [_, e]] = &mut d;
    if h0 {
        *a = T::ONE;
    }
    if h1 {
        *e = T::ONE;
    }
    for (value, fixed) in r.iter_mut().zip(h) {
        if fixed {
            *value = T::ZERO;
        }
    }
    inverse(d)
}

/// The element blocks (left-left, left-right, right-right) of one span.
fn element<T: Float>(s: &StiffnessSpan<'_, T>) -> [Matrix<T>; 3] {
    let l = s.length;
    let unit = s.e * (s.i / l);
    let c = T::from_f64(4.0) * unit;
    let d = T::from_f64(2.0) * unit;
    let b = T::from_f64(6.0) * unit / l;
    let a = T::from_f64(12.0) * unit / l / l;
    [[[a, b], [b, c]], [[-a, b], [-b, d]], [[a, -b], [-b, c]]]
}

fn fixed_end<T: Float>(s: &StiffnessSpan<'_, T>) -> Result<Reactions<T>, Error> {
    LoadedBeam::new(s.length, Supports::FixedFixed, s.loads)?.reactions()
}

fn check<T: Float>(spans: &[StiffnessSpan<'_, T>], supports: &[NodeSupport]) -> Result<(), Error> {
    let bad_spans = |reason| Error::InvalidInput {
        name: "spans",
        reason,
    };
    if spans.is_empty() {
        return Err(bad_spans("must contain at least one span"));
    }
    for s in spans {
        check_positive("spans", s.length)?;
        check_positive("spans", s.e)?;
        check_positive("spans", s.i)?;
        LoadedBeam::new(s.length, Supports::FixedFixed, s.loads)
            .map_err(|_| bad_spans("a load is not valid"))?;
    }
    if supports.len() != spans.len() + 1 {
        return Err(Error::LengthMismatch {
            name: "supports",
            expected: spans.len() + 1,
            found: supports.len(),
        });
    }
    let fixed = supports.contains(&NodeSupport::Fixed);
    let held_nodes = supports.iter().filter(|&&s| s != NodeSupport::Free).count();
    if fixed || held_nodes >= 2 {
        Ok(())
    } else {
        Err(Error::InvalidInput {
            name: "supports",
            reason: "the beam is a mechanism: fix one node or support two nodes",
        })
    }
}

/// Node displacements `[v, slope]` of the left and right end of each span.
fn displacements<T: Float, const N: usize>(
    spans: &[StiffnessSpan<'_, T>; N],
    supports: &[NodeSupport],
) -> Result<[[Vector<T>; 2]; N], Error> {
    let zero = [T::ZERO; 2];
    let zeros = [zero; 2];
    // Per node k < N: the inverse pivot, the reduced right side and the block to node k + 1.
    let mut rows = [(zeros, zero, zeros); N];
    // What the spans on the left give to the current node.
    let mut carry = zeros;
    let mut rhs = zero;
    for ((s, row), pair) in spans.iter().zip(rows.iter_mut()).zip(supports.windows(2)) {
        let &[left, right] = pair else {
            return Err(BAD_INDEX);
        };
        let [k11, mut k12, k22] = element(s);
        let f = fixed_end(s)?;
        let mut d = carry;
        for (sum, add) in d.iter_mut().flatten().zip(k11.iter().flatten()) {
            *sum = *sum + *add;
        }
        let [r0, r1] = rhs;
        let mut r = [r0 - f.force_a, r1 + f.moment_a];
        let inv = pivot(d, &mut r, left);
        mask(&mut k12, held(left), held(right));
        let g = product(transpose(k12), inv);
        let [[c00, c01], [c10, c11]] = k22;
        let [[u00, u01], [u10, u11]] = product(g, k12);
        carry = [[c00 - u00, c01 - u01], [c10 - u10, c11 - u11]];
        let [y0, y1] = mul(g, r);
        rhs = [-f.force_b - y0, -f.moment_b - y1];
        *row = (inv, r, k12);
    }
    let last = *supports.get(N).ok_or(BAD_INDEX)?;
    let inv = pivot(carry, &mut rhs, last);
    let mut next = mul(inv, rhs);
    let mut out = [zeros; N];
    for ((inv, r, k12), slot) in rows.iter().zip(out.iter_mut()).rev() {
        let [u0, u1] = mul(*k12, next);
        let [r0, r1] = *r;
        let here = mul(*inv, [r0 - u0, r1 - u1]);
        *slot = [here, next];
        next = here;
    }
    Ok(out)
}

/// The span ends from the node displacements: fixed-end values plus the displacement part.
fn solution<T: Float>(
    s: &StiffnessSpan<'_, T>,
    [left, right]: [Vector<T>; 2],
) -> Result<SpanSolution<T>, Error> {
    let [k11, k12, k22] = element(s);
    let [v1, m1] = mul(k11, left);
    let [v2, m2] = mul(k12, right);
    let [_, m3] = mul(transpose(k12), left);
    let [_, m4] = mul(k22, right);
    let shear = v1 + v2;
    let f = fixed_end(s)?;
    let ends = Reactions {
        force_a: f.force_a + shear,
        force_b: f.force_b - shear,
        moment_a: f.moment_a - (m1 + m2),
        moment_b: f.moment_b + (m3 + m4),
    }
    .checked()?;
    let [deflection_a, slope_a] = left;
    let [deflection_b, slope_b] = right;
    if ![deflection_a, slope_a, deflection_b, slope_b]
        .iter()
        .all(|v| v.is_finite())
    {
        return Err(Error::NoValue {
            reason: "a result is not finite in the type",
        });
    }
    Ok(SpanSolution {
        ends,
        deflection_a,
        slope_a,
        deflection_b,
        slope_b,
    })
}

/// Solves a continuous beam: end forces, end moments and node displacements of every span.
///
/// # Usage
/// For any mix of free, pinned and fixed nodes, a different `e * i` in each span and any loads.
/// `supports` has `N + 1` entries, from left to right. For values inside a span use
/// [`stiffness_at`]. Units: any consistent set. Valid range: finite inputs, `length`, `e` and `i`
/// above 0; very unequal span stiffness loses digits, and `f32` has about 7 digits.
///
/// # Errors
/// Checked in this order. [`Error::InvalidInput`] named `spans`: `N = 0`, a length, `e` or `i`
/// not finite or not above 0, or a load that [`LoadedBeam::new`] refuses.
/// [`Error::LengthMismatch`] named `supports`: not `N + 1` entries. [`Error::InvalidInput`] named
/// `supports`: a mechanism (no fixed node and fewer than two supported nodes).
/// [`Error::NoValue`]: a result is not finite.
///
/// # Examples
/// ```
/// use ricemath_beams::Load;
/// use ricemath_beams::stiffness::{NodeSupport, StiffnessSpan, stiffness_solve};
/// // A cantilever of length 2 with a force of 3 at its free end.
/// let loads = [Load::Point { a: 2.0_f64, p: 3.0 }];
/// let span = StiffnessSpan { length: 2.0, e: 1.0, i: 1.0, loads: &loads };
/// let out = stiffness_solve(&[span], &[NodeSupport::Fixed, NodeSupport::Free])?;
/// assert!((out[0].ends.moment_a + 6.0).abs() < 1e-12);
/// assert!((out[0].deflection_b + 8.0).abs() < 1e-12); // -P L^3 / (3 E I)
/// # Ok::<(), ricemath_beams::Error>(())
/// ```
///
/// # See also
/// - [`stiffness_at`]: shear, moment, slope and deflection at a position.
/// - [`crate::continuous_span_ends`]: the three-moment equation for simple supports.
///
/// # References
///
/// Method: `docs/methods/stiffness.md#stiffness_solve`.
/// Source: not complete yet; the function is in docs/missing-citations.txt.
pub fn stiffness_solve<T: Float, const N: usize>(
    spans: &[StiffnessSpan<'_, T>; N],
    supports: &[NodeSupport],
) -> Result<[SpanSolution<T>; N], Error> {
    check(spans, supports)?;
    let nodes = displacements(spans, supports)?;
    let z = T::ZERO;
    let mut out = [SpanSolution {
        ends: Reactions {
            force_a: z,
            force_b: z,
            moment_a: z,
            moment_b: z,
        },
        deflection_a: z,
        slope_a: z,
        deflection_b: z,
        slope_b: z,
    }; N];
    for ((s, pair), slot) in spans.iter().zip(nodes).zip(out.iter_mut()) {
        *slot = solution(s, pair)?;
    }
    Ok(out)
}

/// Evaluates one span of a continuous beam that the stiffness method solves.
///
/// # Usage
/// `span` is a zero-based index below `N`; `x` is from the left node of that span
/// (`0 <= x <= length`). The other inputs are as in [`stiffness_solve`], and the sign rules are
/// S1 to S7: at a point force the shear, and at a couple the moment, is the value on the right
/// side. Each call solves the whole beam.
///
/// # Errors
/// As [`stiffness_solve`], then [`Error::InvalidInput`] named `span` (`span >= N`) or `x`
/// (outside the span). [`Error::NoValue`]: a result is not finite.
///
/// # Examples
/// ```
/// use ricemath_beams::Load;
/// use ricemath_beams::stiffness::{NodeSupport, StiffnessSpan, stiffness_at};
/// let loads = [Load::Distributed { a1: 0.0_f64, a2: 4.0, w1: 3.0, w2: 3.0 }];
/// let span = StiffnessSpan { length: 4.0, e: 1.0, i: 1.0, loads: &loads };
/// let r = stiffness_at(&[span, span], &[NodeSupport::Pinned; 3], 0, 4.0)?;
/// assert!((r.moment + 6.0).abs() < 1e-12); // -w L^2 / 8
/// # Ok::<(), ricemath_beams::Error>(())
/// ```
///
/// # See also
/// - [`stiffness_solve`]: the end values of all spans.
/// - [`crate::continuous_at`]: the three-moment equation for simple supports.
///
/// # References
///
/// Method: `docs/methods/stiffness.md#stiffness_at`.
/// Source: not complete yet; the function is in docs/missing-citations.txt.
pub fn stiffness_at<T: Float, const N: usize>(
    spans: &[StiffnessSpan<'_, T>; N],
    supports: &[NodeSupport],
    span: usize,
    x: T,
) -> Result<Response<T>, Error> {
    check(spans, supports)?;
    let s = spans.get(span).ok_or(Error::InvalidInput {
        name: "span",
        reason: "must be less than the span count",
    })?;
    check_position("x", x, s.length)?;
    let nodes = displacements(spans, supports)?;
    let [left, right] = *nodes.get(span).ok_or(BAD_INDEX)?;
    let end = solution(s, [left, right])?;
    let fixed = LoadedBeam::new(s.length, Supports::FixedFixed, s.loads)?;
    let base = fixed.at(x, s.e, s.i)?;
    let load_ends = fixed.reactions()?;
    // The part from the node displacements is the cubic with these end values.
    let shear = end.ends.force_a - load_ends.force_a;
    let moment = end.ends.moment_a - load_ends.moment_a;
    let [v1, t1] = left;
    let [v2, t2] = right;
    let (two, three) = (T::from_f64(2.0), T::from_f64(3.0));
    let l = s.length;
    let r = x / l;
    let q = T::ONE - r;
    let deflection =
        v1 * q * q * (T::ONE + two * r) + t1 * l * r * q * q + v2 * r * r * (three - two * r)
            - t2 * l * r * r * q;
    let six = T::from_f64(6.0);
    let slope =
        six * r * q * ((v2 - v1) / l) + t1 * q * (T::ONE - three * r) - t2 * r * (two - three * r);
    Response {
        shear: base.shear + shear,
        moment: base.moment + moment + shear * x,
        slope: base.slope + slope,
        deflection: base.deflection + deflection,
    }
    .checked()
}

#[rustfmt::skip]
#[path = "generated/stiffness.rs"]
mod forms;
pub use forms::*;
