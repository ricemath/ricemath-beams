//! Fixture replays and route P properties for a span fixed at each end.

mod common;

use ricemath_beams::fixed::{FixedPoint, FixedUniform};
use ricemath_beams::{Beam, ClosedFormExtremes, Error, Float, Response};

fn fixed_point<T: Float>(c: &[T]) -> Result<FixedPoint<T>, Error> {
    FixedPoint::new(c[0], c[1], c[2])
}

fn fixed_uniform<T: Float>(c: &[T]) -> Result<FixedUniform<T>, Error> {
    FixedUniform::new(c[0], c[1])
}

/// `counts`: (rows, error rows) of new, reactions, at and extremes.
fn replay_point<T: Float>(counts: [(usize, usize); 4]) {
    let r = common::replay_beam::<T, _, _>("fixed_point", fixed_point);
    assert_eq!(r.counts(), [counts[0], counts[1], counts[2]]);
    let x = common::replay_extremes::<T, _, _, _>("fixed_point", fixed_point, |b, e, i| {
        b.extremes(e, i)
    });
    assert_eq!((x.rows, x.errors), counts[3]);
}

fn replay_uniform<T: Float>(counts: [(usize, usize); 4]) {
    let r = common::replay_beam::<T, _, _>("fixed_uniform", fixed_uniform);
    assert_eq!(r.counts(), [counts[0], counts[1], counts[2]]);
    let x = common::replay_extremes::<T, _, _, _>("fixed_uniform", fixed_uniform, |b, e, i| {
        b.extremes(e, i)
    });
    assert_eq!((x.rows, x.errors), counts[3]);
}

#[test]
fn fixed_point_f64() {
    replay_point::<f64>([(9, 9), (23, 0), (318, 9), (21, 2)]);
}

#[test]
fn fixed_point_f32() {
    replay_point::<f32>([(9, 9), (23, 0), (304, 9), (20, 2)]);
}

#[test]
fn fixed_uniform_f64() {
    replay_uniform::<f64>([(6, 6), (12, 0), (141, 9), (14, 2)]);
}

#[test]
fn fixed_uniform_f32() {
    replay_uniform::<f32>([(6, 6), (12, 0), (139, 9), (14, 2)]);
}

fn zero(value: f64, scale: f64) {
    assert!(
        value.abs() <= 64.0 * f64::EPSILON * scale,
        "{value} {scale}"
    );
}

fn peak(beam: &dyn Beam<f64>, e: f64, i: f64, field: fn(&Response<f64>) -> f64) -> f64 {
    let mut max = 0.0;
    for j in 0..=256 {
        let x = beam.length() * f64::from(j) / 256.0;
        max = max.max(field(&beam.at(x, e, i).unwrap()).abs());
    }
    max
}

fn mirror(a: &Response<f64>, b: &Response<f64>, scale: [f64; 4]) {
    zero(a.shear + b.shear, scale[0]);
    zero(a.moment - b.moment, scale[1]);
    zero(a.slope + b.slope, scale[2]);
    zero(a.deflection - b.deflection, scale[3]);
}

// Route P: forces and moments balance the load, within `16 * EPSILON` times the term sum.
#[test]
fn p_equilibrium() {
    let point = common::replay_beam::<f64, _, _>("fixed_point", fixed_point);
    for (row, y) in &point.reactions.values {
        let (span, a, p) = (row.ctor[0], row.ctor[1], row.ctor[2]);
        let (fa, fb, ma, mb) = (y[0], y[1], y[2], y[3]);
        let (arm, load) = (fa * span, p * (span - a));
        let tol = |s: f64| 16.0 * f64::EPSILON * s;
        assert!((fa + fb - p).abs() <= tol(fa.abs() + fb.abs() + p.abs()));
        assert!((ma + arm - load - mb).abs() <= tol(ma.abs() + arm.abs() + load.abs() + mb.abs()));
    }
    let uniform = common::replay_beam::<f64, _, _>("fixed_uniform", fixed_uniform);
    for (row, y) in &uniform.reactions.values {
        let total = row.ctor[1] * row.ctor[0];
        let (fa, fb, ma, mb) = (y[0], y[1], y[2], y[3]);
        let tol = |s: f64| 16.0 * f64::EPSILON * s;
        assert!((fa + fb - total).abs() <= tol(fa.abs() + fb.abs() + total.abs()));
        assert!((fa - fb).abs() <= tol(fa.abs() + fb.abs()));
        assert!((ma - mb).abs() <= tol(ma.abs() + mb.abs()));
    }
}

// Route P: `(M(x + h) - M(x - h)) / (2 h) = V(x)` away from a load point and the supports.
#[test]
fn p_dm_dx_is_shear() {
    let h = 8.0 / 1024.0;
    let (e, i) = (3.0, 0.5);
    let point = FixedPoint::new(8.0, 3.0, 7.0).unwrap();
    let uniform = FixedUniform::new(8.0, 2.5).unwrap();
    // Each station is more than `h` from `x = 0`, the point force at `x = 3`, and `x = 8`.
    for beam in [&point as &dyn Beam<f64>, &uniform] {
        let scale = peak(beam, e, i, |r| r.shear);
        for x in [1.0, 2.0, 4.5, 6.0, 7.0] {
            let lo = beam.at(x - h, e, i).unwrap();
            let mid = beam.at(x, e, i).unwrap();
            let hi = beam.at(x + h, e, i).unwrap();
            assert!(((hi.moment - lo.moment) / (2.0 * h) - mid.shear).abs() <= 1e-5 * scale);
        }
    }
}

// Route P: a load times 2 gives each reaction and each `at` field times 2 exactly.
#[test]
fn p_load_times_two() {
    let (e, i) = (5.0, 2.0);
    let p1 = FixedPoint::new(8.0, 3.0, 4.0).unwrap();
    let p2 = FixedPoint::new(8.0, 3.0, 8.0).unwrap();
    let u1 = FixedUniform::new(8.0, 1.25).unwrap();
    let u2 = FixedUniform::new(8.0, 2.5).unwrap();
    for (one, two) in [(&p1 as &dyn Beam<f64>, &p2 as &dyn Beam<f64>), (&u1, &u2)] {
        let (r, s) = (one.reactions().unwrap(), two.reactions().unwrap());
        assert_eq!(
            (s.force_a, s.force_b, s.moment_a, s.moment_b),
            (
                2.0 * r.force_a,
                2.0 * r.force_b,
                2.0 * r.moment_a,
                2.0 * r.moment_b
            )
        );
        for x in [0.0, 1.5, 3.0, 5.0, 8.0] {
            let (a, b) = (one.at(x, e, i).unwrap(), two.at(x, e, i).unwrap());
            assert_eq!(
                (b.shear, b.moment, b.slope, b.deflection),
                (
                    2.0 * a.shear,
                    2.0 * a.moment,
                    2.0 * a.slope,
                    2.0 * a.deflection
                )
            );
        }
    }
}

fn field_scale(beams: &[&dyn Beam<f64>], e: f64, i: f64) -> [f64; 4] {
    let mut scale = [0.0; 4];
    let fields: [fn(&Response<f64>) -> f64; 4] =
        [|r| r.shear, |r| r.moment, |r| r.slope, |r| r.deflection];
    for beam in beams {
        for (slot, field) in scale.iter_mut().zip(fields) {
            *slot = (*slot).max(peak(*beam, e, i, field));
        }
    }
    scale
}

// Route P: zero end displacement, the mirror force, and Maxwell-Betti for two unit forces.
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
    // Off the force, shear changes sign. At the force, shear is the right-hand value (S4).
    for x in [0.0, 0.5, 1.25, 3.0, 4.0, 6.0, 7.5, span] {
        mirror(
            &left.at(x, e, i).unwrap(),
            &right.at(span - x, e, i).unwrap(),
            scale,
        );
    }
    let (at_force, at_mirror) = (
        left.at(2.5, e, i).unwrap(),
        right.at(span - 2.5, e, i).unwrap(),
    );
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
        let ab = FixedPoint::new(span, a, 1.0)
            .unwrap()
            .at(b, e, i)
            .unwrap()
            .deflection;
        let ba = FixedPoint::new(span, b, 1.0)
            .unwrap()
            .at(a, e, i)
            .unwrap()
            .deflection;
        zero(ab - ba, ab.abs().max(ba.abs()));
    }
}

// Route P: zero end displacement, and symmetry about the middle.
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
        mirror(
            &beam.at(x, e, i).unwrap(),
            &beam.at(span - x, e, i).unwrap(),
            scale,
        );
    }
}
