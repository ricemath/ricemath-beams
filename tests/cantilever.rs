//! Fixture replays and route P properties for the two cantilever load cases.

mod common;

use ricemath_beams::cantilever::{CantileverPoint, CantileverUniform};
use ricemath_beams::{Beam, ClosedFormExtremes, Error, Float};

/// Route X (central finite difference of the moment against the shear): the bound is
/// `|fd - shear| <= k_x * scale` with `k_x = K_X_FD`. It is coarse, not a `k * eps * scale` bound.
const K_X_FD: f64 = 1e-5;

fn cantilever_point<T: Float>(c: &[T]) -> Result<CantileverPoint<T>, Error> {
    CantileverPoint::new(c[0], c[1], c[2])
}

fn cantilever_uniform<T: Float>(c: &[T]) -> Result<CantileverUniform<T>, Error> {
    CantileverUniform::new(c[0], c[1])
}

// Route P: force and moment equilibrium on every replayed reaction row.
fn equilibrium<T: Float>(report: &common::BeamReport, point: bool) {
    for (row, y) in &report.reactions.values {
        let c = &row.ctor;
        let (force, moment) = if point {
            (c[2], -(c[2] * c[1]))
        } else {
            let f = c[1] * c[0];
            (f, -(f * c[0]) / 2.0)
        };
        for (actual, expected) in [(y[0], force), (y[2], moment), (y[1], 0.0), (y[3], 0.0)] {
            let tol = 16.0 * T::EPSILON.to_f64() * (actual.abs() + expected.abs());
            assert!((actual - expected).abs() <= tol, "{row:?}");
        }
    }
}

fn replay_point<T: Float>(counts: [(usize, usize); 4]) {
    let r = common::replay_beam::<T, _, _>("cantilever_point", cantilever_point);
    assert!(r.max_o_err().is_finite());
    assert_eq!(r.counts(), [counts[0], counts[1], counts[2]]);
    let x =
        common::replay_extremes::<T, _, _, _>("cantilever_point", cantilever_point, |b, e, i| {
            b.extremes(e, i)
        });
    assert_eq!((x.rows, x.errors), counts[3]);
    equilibrium::<T>(&r, true);
}

fn replay_uniform<T: Float>(counts: [(usize, usize); 4]) {
    let r = common::replay_beam::<T, _, _>("cantilever_uniform", cantilever_uniform);
    assert!(r.max_o_err().is_finite());
    assert_eq!(r.counts(), [counts[0], counts[1], counts[2]]);
    let x = common::replay_extremes::<T, _, _, _>(
        "cantilever_uniform",
        cantilever_uniform,
        ClosedFormExtremes::extremes,
    );
    assert_eq!((x.rows, x.errors), counts[3]);
    equilibrium::<T>(&r, false);
}

#[test]
fn cantilever_point_f64() {
    replay_point::<f64>([(9, 9), (23, 0), (318, 9), (25, 2)]);
}

#[test]
fn cantilever_point_f32() {
    replay_point::<f32>([(9, 9), (23, 0), (303, 9), (24, 2)]);
}

#[test]
fn cantilever_uniform_f64() {
    replay_uniform::<f64>([(6, 6), (12, 0), (141, 9), (14, 2)]);
}

#[test]
fn cantilever_uniform_f32() {
    replay_uniform::<f32>([(6, 6), (12, 0), (140, 9), (14, 2)]);
}

// Route P: central differences away from the force and supports give dM/dx = V.
#[test]
fn p_derivatives() {
    let point = CantileverPoint::new(8.0_f64, 3.0, 7.0).unwrap();
    let uniform = CantileverUniform::new(8.0_f64, 2.5).unwrap();
    let h = 8.0 / 1024.0;
    let beams: [(&dyn Beam<f64>, f64); 2] = [(&point, 7.0), (&uniform, 20.0)];
    for (beam, scale) in beams {
        for x in [0.5, 1.5, 2.5, 4.5, 7.5] {
            let lo = beam.at(x - h, 3.0, 0.5).unwrap();
            let hi = beam.at(x + h, 3.0, 0.5).unwrap();
            let mid = beam.at(x, 3.0, 0.5).unwrap();
            assert!(((hi.moment - lo.moment) / (2.0 * h) - mid.shear).abs() <= K_X_FD * scale); // route X, k_x = K_X_FD
        }
    }
}

// Route P: doubling the load doubles every reaction and response field exactly.
#[test]
fn p_load_doubling() {
    let p1 = CantileverPoint::new(8.0_f64, 3.0, 2.75).unwrap();
    let p2 = CantileverPoint::new(8.0_f64, 3.0, 5.5).unwrap();
    let u1 = CantileverUniform::new(8.0_f64, 0.375).unwrap();
    let u2 = CantileverUniform::new(8.0_f64, 0.75).unwrap();
    let beams: [(&dyn Beam<f64>, &dyn Beam<f64>); 2] = [(&p1, &p2), (&u1, &u2)];
    for (one, two) in beams {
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
        for x in [0.0, 0.5, 2.5, 3.0, 4.5, 8.0] {
            let (r, s) = (one.at(x, 3.0, 0.5).unwrap(), two.at(x, 3.0, 0.5).unwrap());
            assert_eq!(
                (s.shear, s.moment, s.slope, s.deflection),
                (
                    2.0 * r.shear,
                    2.0 * r.moment,
                    2.0 * r.slope,
                    2.0 * r.deflection
                )
            );
        }
    }
}

// Route P: fixed-end displacement and free-end forces vanish, including at the point force.
#[test]
fn p_boundaries() {
    for a in [0.0, 3.0, 8.0] {
        let point = CantileverPoint::new(8.0_f64, a, 7.0).unwrap();
        let fixed = point.at(0.0, 3.0, 0.5).unwrap();
        let tip = point.at(8.0, 3.0, 0.5).unwrap();
        assert!(fixed.slope.abs() <= 64.0 * f64::EPSILON * tip.slope.abs());
        assert!(fixed.deflection.abs() <= 64.0 * f64::EPSILON * tip.deflection.abs());
        for x in [a, f64::midpoint(a, 8.0), 8.0] {
            let r = point.at(x, 3.0, 0.5).unwrap();
            assert!(r.shear.abs() <= 64.0 * f64::EPSILON * 7.0);
            assert!(r.moment.abs() <= 64.0 * f64::EPSILON * (7.0 * a));
        }
    }
    let uniform = CantileverUniform::new(8.0_f64, 2.5).unwrap();
    let fixed = uniform.at(0.0, 3.0, 0.5).unwrap();
    let tip = uniform.at(8.0, 3.0, 0.5).unwrap();
    assert!(fixed.slope.abs() <= 64.0 * f64::EPSILON * tip.slope.abs());
    assert!(fixed.deflection.abs() <= 64.0 * f64::EPSILON * tip.deflection.abs());
    assert!(tip.shear.abs() <= 64.0 * f64::EPSILON * fixed.shear.abs());
    assert!(tip.moment.abs() <= 64.0 * f64::EPSILON * fixed.moment.abs());
}

// Route P: the deflections from two unit forces satisfy Maxwell-Betti reciprocity.
#[test]
fn p_maxwell_betti() {
    for (a, b) in [(0.0, 8.0), (0.25, 7.5), (3.0, 4.0), (6.0, 2.0), (5.0, 5.0)] {
        let at_b = CantileverPoint::new(8.0_f64, a, 1.0)
            .unwrap()
            .at(b, 3.0, 0.5)
            .unwrap();
        let at_a = CantileverPoint::new(8.0_f64, b, 1.0)
            .unwrap()
            .at(a, 3.0, 0.5)
            .unwrap();
        let tol = 64.0 * f64::EPSILON * at_b.deflection.abs().max(at_a.deflection.abs());
        assert!((at_b.deflection - at_a.deflection).abs() <= tol);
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
