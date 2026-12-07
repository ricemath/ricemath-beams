//! Fixture replays and route P properties for a span fixed at each end.

mod common;

use ricemath_beams::fixed::{FixedPoint, FixedUniform};
use ricemath_beams::{Beam, ClosedFormExtremes, Error, Float, Response};

/// Route X (central finite difference of the moment against the shear): the bound is
/// `|fd - shear| <= k_x * scale` with `k_x = K_X_FD`. It is coarse, not a `k * eps * scale` bound.
const K_X_FD: f64 = 1e-5;

fn fixed_point<T: Float>(c: &[T]) -> Result<FixedPoint<T>, Error> {
    FixedPoint::new(c[0], c[1], c[2])
}

fn fixed_uniform<T: Float>(c: &[T]) -> Result<FixedUniform<T>, Error> {
    FixedUniform::new(c[0], c[1])
}

fn replay<T, B, F>(name: &str, make: F, counts: [(usize, usize); 4])
where
    T: Float,
    B: Beam<T> + ClosedFormExtremes<T>,
    F: Fn(&[T]) -> Result<B, Error> + Copy,
{
    let r = common::replay_beam(name, make);
    assert!(r.max_o_err().is_finite());
    assert_eq!(r.counts(), [counts[0], counts[1], counts[2]]);
    let x = common::replay_extremes(name, make, ClosedFormExtremes::extremes);
    assert_eq!((x.rows, x.errors), counts[3]);
}

#[test]
fn fixed_point_f64() {
    let c = [(9, 9), (23, 0), (318, 9), (21, 2)];
    replay("fixed_point", fixed_point::<f64>, c);
}

#[test]
fn fixed_point_f32() {
    let c = [(9, 9), (23, 0), (304, 9), (20, 2)];
    replay("fixed_point", fixed_point::<f32>, c);
}

#[test]
fn fixed_uniform_f64() {
    let c = [(6, 6), (12, 0), (141, 9), (14, 2)];
    replay("fixed_uniform", fixed_uniform::<f64>, c);
}

#[test]
fn fixed_uniform_f32() {
    let c = [(6, 6), (12, 0), (139, 9), (14, 2)];
    replay("fixed_uniform", fixed_uniform::<f32>, c);
}

fn zero(value: f64, scale: f64) {
    assert!(value.abs() <= 64.0 * f64::EPSILON * scale);
}

fn peak(beam: &dyn Beam<f64>, e: f64, i: f64, field: fn(&Response<f64>) -> f64) -> f64 {
    let mut max = 0.0_f64;
    for j in 0..=256 {
        let x = beam.length() * f64::from(j) / 256.0;
        max = max.max(field(&beam.at(x, e, i).unwrap()).abs());
    }
    max
}

fn doubled(got: [f64; 4], base: [f64; 4]) {
    assert_eq!(
        got,
        [2.0 * base[0], 2.0 * base[1], 2.0 * base[2], 2.0 * base[3]]
    );
}

fn mirror(a: &Response<f64>, b: &Response<f64>, scale: [f64; 4]) {
    zero(a.shear + b.shear, scale[0]);
    zero(a.moment - b.moment, scale[1]);
    zero(a.slope + b.slope, scale[2]);
    zero(a.deflection - b.deflection, scale[3]);
}

#[test]
fn p_equilibrium() {
    let tol = |s: f64| 16.0 * f64::EPSILON * s;
    let point = common::replay_beam::<f64, _, _>("fixed_point", fixed_point);
    for (row, y) in &point.reactions.values {
        let (span, a, p) = (row.ctor[0], row.ctor[1], row.ctor[2]);
        let (fa, fb, ma, mb) = (y[0], y[1], y[2], y[3]);
        let (arm, load) = (fa * span, p * (span - a));
        assert!((fa + fb - p).abs() <= tol(fa.abs() + fb.abs() + p.abs()));
        assert!((ma + arm - load - mb).abs() <= tol(ma.abs() + arm.abs() + load.abs() + mb.abs()));
    }
    let uniform = common::replay_beam::<f64, _, _>("fixed_uniform", fixed_uniform);
    for (row, y) in &uniform.reactions.values {
        let total = row.ctor[1] * row.ctor[0];
        let (fa, fb, ma, mb) = (y[0], y[1], y[2], y[3]);
        assert!((fa + fb - total).abs() <= tol(fa.abs() + fb.abs() + total.abs()));
        assert!((fa - fb).abs() <= tol(fa.abs() + fb.abs()));
        assert!((ma - mb).abs() <= tol(ma.abs() + mb.abs()));
    }
}

#[test]
fn p_dm_dx_is_shear() {
    let h = 8.0 / 1024.0;
    let (e, i) = (3.0, 0.5);
    let point = FixedPoint::new(8.0, 3.0, 7.0).unwrap();
    let uniform = FixedUniform::new(8.0, 2.5).unwrap();
    let beams: [&dyn Beam<f64>; 2] = [&point, &uniform];
    for beam in beams {
        let scale = peak(beam, e, i, |r| r.shear);
        for x in [1.0, 2.0, 4.5, 6.0, 7.0] {
            let lo = beam.at(x - h, e, i).unwrap();
            let mid = beam.at(x, e, i).unwrap();
            let hi = beam.at(x + h, e, i).unwrap();
            assert!(((hi.moment - lo.moment) / (2.0 * h) - mid.shear).abs() <= K_X_FD * scale); // route X, k_x = K_X_FD
        }
    }
}

#[test]
fn p_load_times_two() {
    let (e, i) = (5.0, 2.0);
    let p1 = FixedPoint::new(8.0, 3.0, 4.0).unwrap();
    let p2 = FixedPoint::new(8.0, 3.0, 8.0).unwrap();
    let u1 = FixedUniform::new(8.0, 1.25).unwrap();
    let u2 = FixedUniform::new(8.0, 2.5).unwrap();
    let beams: [(&dyn Beam<f64>, &dyn Beam<f64>); 2] = [(&p1, &p2), (&u1, &u2)];
    for (one, two) in beams {
        let (r, s) = (one.reactions().unwrap(), two.reactions().unwrap());
        doubled(
            [s.force_a, s.force_b, s.moment_a, s.moment_b],
            [r.force_a, r.force_b, r.moment_a, r.moment_b],
        );
        for x in [0.0, 1.5, 3.0, 5.0, 8.0] {
            let (a, b) = (one.at(x, e, i).unwrap(), two.at(x, e, i).unwrap());
            doubled(
                [b.shear, b.moment, b.slope, b.deflection],
                [a.shear, a.moment, a.slope, a.deflection],
            );
        }
    }
}

fn field_scale(beams: &[&dyn Beam<f64>], e: f64, i: f64) -> [f64; 4] {
    let mut scale = [0.0_f64; 4];
    let fields: [fn(&Response<f64>) -> f64; 4] =
        [|r| r.shear, |r| r.moment, |r| r.slope, |r| r.deflection];
    for beam in beams {
        for (slot, field) in scale.iter_mut().zip(fields) {
            *slot = (*slot).max(peak(*beam, e, i, field));
        }
    }
    scale
}

#[test]
fn p_point_ends_mirror_betti() {
    let (span, e, i) = (8.0, 4.0, 2.0);
    let left = FixedPoint::new(span, 2.5, 5.0).unwrap();
    let right = FixedPoint::new(span, span - 2.5, 5.0).unwrap();
    let scale = field_scale(&[&left, &right], e, i);
    for beam in [&left, &right] {
        for x in [0.0, span] {
            let r = beam.at(x, e, i).unwrap();
            zero(r.slope, scale[2]);
            zero(r.deflection, scale[3]);
        }
    }
    for x in [0.0, 0.5, 1.25, 3.0, 4.0, 6.0, 7.5, span] {
        let (a, b) = (left.at(x, e, i).unwrap(), right.at(span - x, e, i).unwrap());
        mirror(&a, &b, scale);
    }
    let (at_force, at_mirror) = (left.at(2.5, e, i).unwrap(), right.at(5.5, e, i).unwrap());
    zero(at_force.moment - at_mirror.moment, scale[1]);
    zero(at_force.slope + at_mirror.slope, scale[2]);
    zero(at_force.deflection - at_mirror.deflection, scale[3]);
    let (ra, rb) = (left.reactions().unwrap(), right.reactions().unwrap());
    for (u, v) in [
        (ra.force_a, rb.force_b),
        (ra.force_b, rb.force_a),
        (ra.moment_a, rb.moment_b),
        (ra.moment_b, rb.moment_a),
    ] {
        zero(u - v, u.abs().max(v.abs()));
    }
    for (a, b) in [(1.0, 6.5), (2.0, 3.5), (0.25, 7.75), (4.0, 4.0)] {
        let ab = FixedPoint::new(span, a, 1.0).unwrap().at(b, e, i).unwrap();
        let ba = FixedPoint::new(span, b, 1.0).unwrap().at(a, e, i).unwrap();
        let (ad, bd) = (ab.deflection, ba.deflection);
        zero(ad - bd, ad.abs().max(bd.abs()));
    }
}

#[test]
fn p_uniform_ends_and_symmetry() {
    let (span, e, i) = (8.0, 4.0, 2.0);
    let beam = FixedUniform::new(span, 3.0).unwrap();
    let scale = field_scale(&[&beam], e, i);
    for x in [0.0, span] {
        let r = beam.at(x, e, i).unwrap();
        zero(r.slope, scale[2]);
        zero(r.deflection, scale[3]);
    }
    for x in [0.5, 1.5, 2.5, 3.25, 4.0] {
        let (a, b) = (beam.at(x, e, i).unwrap(), beam.at(span - x, e, i).unwrap());
        mirror(&a, &b, scale);
    }
}

// Given a malformed record, when decoded, then the shared reader rejects it.
#[test]
fn fixture_loads_rejects_malformed_record() {
    assert!(std::panic::catch_unwind(|| common::loads(&[1.0_f64])).is_err());
}

// Given a malformed record, when decoded, then the shared reader rejects it.
#[test]
fn fixture_supports_rejects_malformed_record() {
    assert!(std::panic::catch_unwind(|| common::supports(4.0)).is_err());
}

// Given a malformed record, when decoded, then the shared reader rejects it.
#[test]
fn fixture_train_rejects_malformed_record() {
    assert!(std::panic::catch_unwind(|| common::train(&[1.0_f64, 0.0])).is_err());
}

// Given a malformed record, when decoded, then the shared reader rejects it.
#[test]
fn fixture_spans_rejects_malformed_record() {
    assert!(std::panic::catch_unwind(|| common::spans(&[1.0_f64])).is_err());
}
