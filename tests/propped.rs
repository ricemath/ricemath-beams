//! `ProppedPoint` and `ProppedUniform` against every fixture row (routes O and P; see
//! `tests/common/mod.rs`), for f64 and f32. Routes S and X are generator checks.

mod common;

use ricemath_beams::propped::{ProppedPoint, ProppedUniform};
use ricemath_beams::{Beam, ClosedFormExtremes, Error, Float};

/// Route X (central finite difference of the moment against the shear): the bound is
/// `|fd - shear| <= k_x * scale` with `k_x = K_X_FD`. It is coarse, not a `k * eps * scale` bound.
const K_X_FD: f64 = 1e-5;

fn propped_point<T: Float>(c: &[T]) -> Result<ProppedPoint<T>, Error> {
    ProppedPoint::new(c[0], c[1], c[2])
}

fn propped_uniform<T: Float>(c: &[T]) -> Result<ProppedUniform<T>, Error> {
    ProppedUniform::new(c[0], c[1])
}

/// `(rows, error rows)` of `new`, `reactions` and `at`. This row does not replay `extremes`.
fn replay_point<T: Float>(counts: [(usize, usize); 3]) {
    let r = common::replay_beam::<T, _, _>("propped_point", propped_point);
    assert_eq!(r.counts(), counts);
    assert!(r.max_o_err() < 4.0);
}

fn replay_uniform<T: Float>(counts: [(usize, usize); 3], extremes: (usize, usize)) {
    let r = common::replay_beam::<T, _, _>("propped_uniform", propped_uniform);
    assert_eq!(r.counts(), counts);
    let x = common::replay_extremes::<T, _, _, _>("propped_uniform", propped_uniform, |b, e, i| {
        b.extremes(e, i)
    });
    assert_eq!((x.rows, x.errors), extremes);
    assert!(r.max_o_err() < 4.0 && x.max_o_err < 4.0);
}

#[test]
fn propped_point_f64() {
    replay_point::<f64>([(9, 9), (23, 0), (318, 9)]);
}

#[test]
fn propped_point_f32() {
    replay_point::<f32>([(9, 9), (23, 0), (303, 9)]);
}

#[test]
fn propped_uniform_f64() {
    replay_uniform::<f64>([(6, 6), (12, 0), (141, 9)], (14, 2));
}

#[test]
fn propped_uniform_f32() {
    replay_uniform::<f32>([(6, 6), (12, 0), (140, 9)], (14, 2));
}

fn near(got: f64, terms: f64) {
    assert!(
        got.abs() <= 16.0 * f64::EPSILON * terms,
        "{got} vs terms {terms}"
    );
}

/// Route P: reactions balance the load. Moments are taken about the simple support.
#[test]
fn p_equilibrium() {
    let r = common::replay_beam::<f64, _, _>("propped_point", propped_point);
    for (row, y) in &r.reactions.values {
        let (span, a, p) = (row.ctor[0], row.ctor[1], row.ctor[2]);
        near(y[0] + y[1] - p, y[0].abs() + y[1].abs() + p.abs());
        let arm = span - a;
        near(
            y[2] + y[0] * span - p * arm,
            y[2].abs() + (y[0] * span).abs() + (p * arm).abs(),
        );
        assert_eq!(y[3], 0.0);
    }
    let r = common::replay_beam::<f64, _, _>("propped_uniform", propped_uniform);
    for (row, y) in &r.reactions.values {
        let (span, w) = (row.ctor[0], row.ctor[1]);
        let total = w * span;
        near(y[0] + y[1] - total, y[0].abs() + y[1].abs() + total.abs());
        let load_moment = w * span * span / 2.0;
        near(
            y[2] + y[0] * span - load_moment,
            y[2].abs() + (y[0] * span).abs() + load_moment.abs(),
        );
        assert_eq!(y[3], 0.0);
    }
}

/// The largest absolute shear, moment, slope and deflection on a uniform sample of the span.
fn peaks(beam: &dyn Beam<f64>, e: f64, i: f64) -> [f64; 4] {
    let mut peak = [0.0; 4];
    let n = 1024_i32;
    for j in 0..=n {
        let x = beam.length() * f64::from(j) / f64::from(n);
        let r = beam.at(x, e, i).unwrap();
        for (p, y) in peak
            .iter_mut()
            .zip([r.shear, r.moment, r.slope, r.deflection])
        {
            *p = f64::max(*p, y.abs());
        }
    }
    peak
}

/// Route P: `(M(x + h) - M(x - h)) / (2 h) = V(x)` away from a load point and the supports.
#[test]
fn p_moment_slope_matches_shear() {
    let length = 8.0_f64;
    let h = length / 1024.0;
    let (e, i) = (1.0, 1.0);
    let positions = [1.0, 2.0, 4.0, 5.5, 7.0];
    let point = ProppedPoint::new(length, 3.0, 12.0).unwrap();
    let uniform = ProppedUniform::new(length, 2.0).unwrap();
    let beams: [(&dyn Beam<f64>, &[f64]); 2] =
        [(&point, &[0.0, 3.0, length]), (&uniform, &[0.0, length])];
    for (beam, guards) in beams {
        assert!(positions.iter().all(|&x| {
            (x - h) >= 0.0 && (x + h) <= length && guards.iter().all(|&g| (x - g).abs() > h)
        }));
        let shear = peaks(beam, e, i)[0];
        for x in positions {
            let (lo, mid, hi) = (
                beam.at(x - h, e, i).unwrap(),
                beam.at(x, e, i).unwrap(),
                beam.at(x + h, e, i).unwrap(),
            );
            let d_m = (hi.moment - lo.moment) / (2.0 * h);
            assert!((d_m - mid.shear).abs() <= K_X_FD * shear, "x = {x}"); // route X, k_x = K_X_FD
        }
    }
}

/// Route P: a load times 2 gives each reaction and each `at` field times 2 exactly.
#[test]
fn p_double_load() {
    let (span, a, e, i) = (8.0_f64, 3.0, 5.0, 0.25);
    let one = ProppedPoint::new(span, a, 4.0).unwrap();
    let two = ProppedPoint::new(span, a, 8.0).unwrap();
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
    let u1 = ProppedUniform::new(span, 1.5).unwrap();
    let u2 = ProppedUniform::new(span, 3.0).unwrap();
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
        let (a1, a2) = (one.at(x, e, i).unwrap(), two.at(x, e, i).unwrap());
        assert_eq!(
            (a2.shear, a2.moment, a2.slope, a2.deflection),
            (
                2.0 * a1.shear,
                2.0 * a1.moment,
                2.0 * a1.slope,
                2.0 * a1.deflection
            )
        );
        let (b1, b2) = (u1.at(x, e, i).unwrap(), u2.at(x, e, i).unwrap());
        assert_eq!(
            (b2.shear, b2.moment, b2.slope, b2.deflection),
            (
                2.0 * b1.shear,
                2.0 * b1.moment,
                2.0 * b1.slope,
                2.0 * b1.deflection
            )
        );
    }
}

/// Route P: slope and deflection are 0 at the fixed end; deflection and moment are 0 at the
/// simple support.
#[test]
fn p_support_values() {
    let (e, i) = (2.0_f64, 3.0);
    let point = ProppedPoint::new(8.0, 3.0, 12.0).unwrap();
    let uniform = ProppedUniform::new(8.0, 2.0).unwrap();
    let beams: [&dyn Beam<f64>; 2] = [&point, &uniform];
    for beam in beams {
        let peak = peaks(beam, e, i);
        let eps = 64.0 * f64::EPSILON;
        let left = beam.at(0.0, e, i).unwrap();
        let right = beam.at(beam.length(), e, i).unwrap();
        assert!(left.slope.abs() <= eps * peak[2]);
        assert!(left.deflection.abs() <= eps * peak[3]);
        assert!(right.deflection.abs() <= eps * peak[3]);
        assert!(right.moment.abs() <= eps * peak[1]);
    }
}

// Given malformed loads data, when decoded, then the fixture helper rejects it.
#[test]
fn fixture_loads_rejects_malformed_input() {
    assert!(std::panic::catch_unwind(|| common::loads(&[1.0_f64])).is_err());
}

// Given malformed supports data, when decoded, then the fixture helper rejects it.
#[test]
fn fixture_supports_rejects_malformed_input() {
    assert!(std::panic::catch_unwind(|| common::supports(4.0)).is_err());
}

// Given malformed train data, when decoded, then the fixture helper rejects it.
#[test]
fn fixture_train_rejects_malformed_input() {
    assert!(std::panic::catch_unwind(|| common::train(&[1.0_f64, 0.0])).is_err());
}

// Given malformed spans data, when decoded, then the fixture helper rejects it.
#[test]
fn fixture_spans_rejects_malformed_input() {
    assert!(std::panic::catch_unwind(|| common::spans(&[1.0_f64])).is_err());
}
