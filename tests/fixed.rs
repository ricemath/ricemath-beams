//! `FixedPoint` and `FixedUniform` against every fixture row (routes O and P; see
//! `tests/common/mod.rs`), for f64 and f32. Routes S and X are generator checks.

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
    eprintln!(
        "fixed_point: max O error {:.2} (new, reactions, at), {:.2} (extremes) eps*scale",
        r.max_o_err(),
        x.max_o_err
    );
    assert!(
        r.max_o_err() < 4.0 && x.max_o_err < 4.0,
        "max O error {} {}",
        r.max_o_err(),
        x.max_o_err
    );
}

fn replay_uniform<T: Float>(counts: [(usize, usize); 4]) {
    let r = common::replay_beam::<T, _, _>("fixed_uniform", fixed_uniform);
    assert_eq!(r.counts(), [counts[0], counts[1], counts[2]]);
    let x = common::replay_extremes::<T, _, _, _>("fixed_uniform", fixed_uniform, |b, e, i| {
        b.extremes(e, i)
    });
    assert_eq!((x.rows, x.errors), counts[3]);
    eprintln!(
        "fixed_uniform: max O error {:.2} (new, reactions, at), {:.2} (extremes) eps*scale",
        r.max_o_err(),
        x.max_o_err
    );
    assert!(
        r.max_o_err() < 4.0 && x.max_o_err < 4.0,
        "max O error {} {}",
        r.max_o_err(),
        x.max_o_err
    );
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

/// A zero residual is at most `64 * EPSILON` times the largest absolute value of that field.
fn assert_zero(value: f64, scale: f64) {
    assert!(
        value.abs() <= 64.0 * f64::EPSILON * scale,
        "{value} against scale {scale}"
    );
}

fn max_abs(beam: &dyn Beam<f64>, e: f64, i: f64, field: fn(&Response<f64>) -> f64) -> f64 {
    let mut max = 0.0_f64;
    for j in 0..=256 {
        let x = beam.length() * f64::from(j) / 256.0;
        max = max.max(field(&beam.at(x, e, i).unwrap()).abs());
    }
    max
}

/// Route P: the reactions are in equilibrium with the load, within `16 * EPSILON` times the
/// sum of the absolute values of the terms.
#[test]
fn p_equilibrium() {
    let point = common::replay_beam::<f64, _, _>("fixed_point", fixed_point);
    for (row, y) in &point.reactions.values {
        let (span, a, p) = (row.ctor[0], row.ctor[1], row.ctor[2]);
        let (fa, fb, ma, mb) = (y[0], y[1], y[2], y[3]);
        let tol = |sum: f64| 16.0 * f64::EPSILON * sum;
        assert!(
            (fa + fb - p).abs() <= tol(fa.abs() + fb.abs() + p.abs()),
            "forces: {row:?}"
        );
        let (arm, load) = (fa * span, p * (span - a));
        assert!(
            (ma + arm - load - mb).abs() <= tol(ma.abs() + arm.abs() + load.abs() + mb.abs()),
            "moments: {row:?}"
        );
    }
    let uniform = common::replay_beam::<f64, _, _>("fixed_uniform", fixed_uniform);
    for (row, y) in &uniform.reactions.values {
        let total = row.ctor[1] * row.ctor[0];
        let (fa, fb, ma, mb) = (y[0], y[1], y[2], y[3]);
        let tol = |sum: f64| 16.0 * f64::EPSILON * sum;
        assert!(
            (fa + fb - total).abs() <= tol(fa.abs() + fb.abs() + total.abs()),
            "forces: {row:?}"
        );
        assert!(
            (fa - fb).abs() <= tol(fa.abs() + fb.abs()),
            "equal forces: {row:?}"
        );
        assert!(
            (ma - mb).abs() <= tol(ma.abs() + mb.abs()),
            "equal moments: {row:?}"
        );
    }
}

/// Route P: `(M(x + h) - M(x - h)) / (2 h) = V(x)` away from a load point and the supports.
#[test]
fn p_dm_dx_is_shear() {
    let length = 8.0_f64;
    let h = length / 1024.0;
    let (e, i) = (3.0_f64, 0.5);
    let point = FixedPoint::new(length, 3.0, 7.0).unwrap();
    let uniform = FixedUniform::new(length, 2.5).unwrap();
    // Each station is more than `h` from `x = 0`, from the point force at `x = 3`, and from
    // `x = length`. The uniform load has no point force.
    let xs = [1.0, 2.0, 4.5, 6.0, 7.0];
    for beam in [&point as &dyn Beam<f64>, &uniform] {
        let scale = max_abs(beam, e, i, |r| r.shear);
        for x in xs {
            let (lo, mid, hi) = (
                beam.at(x - h, e, i).unwrap(),
                beam.at(x, e, i).unwrap(),
                beam.at(x + h, e, i).unwrap(),
            );
            let dm = (hi.moment - lo.moment) / (2.0 * h);
            assert!((dm - mid.shear).abs() <= 1e-5 * scale, "x = {x}");
        }
    }
}

/// Route P: a load times 2 gives each reaction and each `at` field times 2 exactly.
#[test]
fn p_load_times_two() {
    let (span, e, i) = (8.0_f64, 5.0, 2.0);
    let one = FixedPoint::new(span, 3.0, 4.0).unwrap();
    let two = FixedPoint::new(span, 3.0, 8.0).unwrap();
    let (r1, r2) = (one.reactions().unwrap(), two.reactions().unwrap());
    assert_eq!(
        (r2.force_a, r2.force_b, r2.moment_a, r2.moment_b),
        (
            2.0 * r1.force_a,
            2.0 * r1.force_b,
            2.0 * r1.moment_a,
            2.0 * r1.moment_b
        )
    );
    let u1 = FixedUniform::new(span, 1.25).unwrap();
    let u2 = FixedUniform::new(span, 2.5).unwrap();
    let (s1, s2) = (u1.reactions().unwrap(), u2.reactions().unwrap());
    assert_eq!(
        (s2.force_a, s2.force_b, s2.moment_a, s2.moment_b),
        (
            2.0 * s1.force_a,
            2.0 * s1.force_b,
            2.0 * s1.moment_a,
            2.0 * s1.moment_b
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
        let (a, b) = (u1.at(x, e, i).unwrap(), u2.at(x, e, i).unwrap());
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

/// Route P for `FixedPoint`: zero slope and deflection at the ends, the mirror force, and
/// Maxwell-Betti for two unit forces.
#[test]
fn p_point_ends_mirror_betti() {
    let (span, e, i) = (8.0_f64, 4.0, 2.0);
    let left = FixedPoint::new(span, 2.5, 5.0).unwrap();
    let right = FixedPoint::new(span, span - 2.5, 5.0).unwrap();
    let field = |beam: &FixedPoint<f64>, f: fn(&Response<f64>) -> f64| max_abs(beam, e, i, f);
    let shear = field(&left, |r| r.shear).max(field(&right, |r| r.shear));
    let moment = field(&left, |r| r.moment).max(field(&right, |r| r.moment));
    let slope = field(&left, |r| r.slope).max(field(&right, |r| r.slope));
    let defl = field(&left, |r| r.deflection).max(field(&right, |r| r.deflection));
    for beam in [&left, &right] {
        for x in [0.0, span] {
            let r = beam.at(x, e, i).unwrap();
            assert_zero(r.slope, slope);
            assert_zero(r.deflection, defl);
        }
    }
    // Off the force, shear changes sign under the mirror. At the force, shear is the value on
    // the right (S4); the mirror of that side is the left of the mirror force.
    for x in [0.0, 0.5, 1.25, 3.0, 4.0, 6.0, 7.5, span] {
        let (a, b) = (left.at(x, e, i).unwrap(), right.at(span - x, e, i).unwrap());
        assert_zero(a.shear + b.shear, shear);
        assert_zero(a.moment - b.moment, moment);
        assert_zero(a.slope + b.slope, slope);
        assert_zero(a.deflection - b.deflection, defl);
    }
    let (at_force, at_mirror) = (left.at(2.5, e, i).unwrap(), right.at(span - 2.5, e, i).unwrap());
    assert_zero(at_force.moment - at_mirror.moment, moment);
    assert_zero(at_force.slope + at_mirror.slope, slope);
    assert_zero(at_force.deflection - at_mirror.deflection, defl);
    let (ra, rb) = (left.reactions().unwrap(), right.reactions().unwrap());
    assert_zero(
        ra.force_a - rb.force_b,
        ra.force_a.abs().max(rb.force_b.abs()),
    );
    assert_zero(
        ra.force_b - rb.force_a,
        ra.force_b.abs().max(rb.force_a.abs()),
    );
    assert_zero(
        ra.moment_a - rb.moment_b,
        ra.moment_a.abs().max(rb.moment_b.abs()),
    );
    assert_zero(
        ra.moment_b - rb.moment_a,
        ra.moment_b.abs().max(rb.moment_a.abs()),
    );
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
        assert_zero(ab - ba, ab.abs().max(ba.abs()));
    }
}

/// Route P for `FixedUniform`: zero slope and deflection at the ends, and symmetry about the
/// middle.
#[test]
fn p_uniform_ends_and_symmetry() {
    let (span, e, i) = (8.0_f64, 4.0, 2.0);
    let beam = FixedUniform::new(span, 3.0).unwrap();
    let shear = max_abs(&beam, e, i, |r| r.shear);
    let moment = max_abs(&beam, e, i, |r| r.moment);
    let slope = max_abs(&beam, e, i, |r| r.slope);
    let defl = max_abs(&beam, e, i, |r| r.deflection);
    for x in [0.0, span] {
        let r = beam.at(x, e, i).unwrap();
        assert_zero(r.slope, slope);
        assert_zero(r.deflection, defl);
    }
    for x in [0.5, 1.5, 2.5, 3.25, 4.0] {
        let (a, b) = (beam.at(x, e, i).unwrap(), beam.at(span - x, e, i).unwrap());
        assert_zero(a.shear + b.shear, shear);
        assert_zero(a.moment - b.moment, moment);
        assert_zero(a.slope + b.slope, slope);
        assert_zero(a.deflection - b.deflection, defl);
    }
}
