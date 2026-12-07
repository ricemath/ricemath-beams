//! Fixture replay (routes O, S and X) and route P properties for the end couple.

mod common;

use ricemath_beams::cantilever_couple::CantileverEndCouple;
use ricemath_beams::{Beam, Error, Float};

/// Route X (central finite difference of the moment against the shear): the bound is
/// `|fd - shear| <= k_x * scale` with `k_x = K_X_FD`. It is coarse, not a `k * eps * scale` bound.
const K_X_FD: f64 = 1e-5;

fn cantilever_end_couple<T: Float>(c: &[T]) -> Result<CantileverEndCouple<T>, Error> {
    CantileverEndCouple::new(c[0], c[1])
}

fn replay<T: Float>(at_count: usize) {
    let r = common::replay_beam::<T, _, _>("cantilever_end_couple", cantilever_end_couple);
    assert!(r.max_o_err().is_finite());
    assert_eq!(r.counts(), [(6, 6), (12, 0), (at_count, 9)]);
    let x = common::replay_extremes::<T, _, _, _>(
        "cantilever_end_couple",
        cantilever_end_couple,
        ricemath_beams::ClosedFormExtremes::extremes,
    );
    assert_eq!((x.rows, x.errors), (14, 2));

    // Route P: equilibrium on every reaction row, including zero and reversed couples.
    assert_eq!(r.reactions.values.len(), 12);
    for (row, y) in &r.reactions.values {
        let m = row.ctor[1];
        let eps = 16.0 * T::EPSILON.to_f64();
        assert!(y[0].abs() <= eps * y[0].abs(), "{row:?}");
        assert!(y[1].abs() <= eps * y[1].abs(), "{row:?}");
        assert!((y[2] + m).abs() <= eps * (y[2].abs() + m.abs()), "{row:?}");
        assert!(y[3].abs() <= eps * y[3].abs(), "{row:?}");
    }
}

#[test]
fn cantilever_end_couple_f64() {
    replay::<f64>(141);
}

#[test]
fn cantilever_end_couple_f32() {
    replay::<f32>(140);
}

/// Route P: central differences of the constant moment give the zero shear.
#[test]
fn p_moment_derivative() {
    let beam = CantileverEndCouple::new(8.0_f64, 7.0).unwrap();
    let h = beam.length() / 1024.0;
    let shear_scale = 0.0;
    for x in [0.5, 1.5, 3.0, 5.25, 7.5] {
        let lo = beam.at(x - h, 3.0, 0.5).unwrap();
        let mid = beam.at(x, 3.0, 0.5).unwrap();
        let hi = beam.at(x + h, 3.0, 0.5).unwrap();
        assert!(((hi.moment - lo.moment) / (2.0 * h) - mid.shear).abs() <= K_X_FD * shear_scale); // route X, k_x = K_X_FD
    }
}

fn properties<T: Float>() {
    let t = T::from_f64;
    for m in [0.0, 2.75, -2.75] {
        let one = CantileverEndCouple::new(t(8.0), t(m)).unwrap();
        let two = CantileverEndCouple::new(t(8.0), t(2.0 * m)).unwrap();
        let (r1, r2) = (one.reactions().unwrap(), two.reactions().unwrap());
        assert_eq!(
            (r2.force_a, r2.force_b, r2.moment_a, r2.moment_b),
            (
                t(2.0) * r1.force_a,
                t(2.0) * r1.force_b,
                t(2.0) * r1.moment_a,
                t(2.0) * r1.moment_b
            )
        );
        let tip = one.at(t(8.0), t(3.0), t(0.5)).unwrap();
        let root = one.at(T::ZERO, t(3.0), t(0.5)).unwrap();
        let tol = t(64.0) * T::EPSILON;
        assert!(root.slope.abs() <= tol * tip.slope.abs());
        assert!(root.deflection.abs() <= tol * tip.deflection.abs());
        for x in [0.0, 0.5, 1.5, 3.0, 5.25, 7.5, 8.0] {
            let a = one.at(t(x), t(3.0), t(0.5)).unwrap();
            let b = two.at(t(x), t(3.0), t(0.5)).unwrap();
            assert!(a.shear.abs() <= tol * T::ZERO);
            assert!((a.moment + t(m)).abs() <= tol * t(m).abs());
            assert_eq!(
                (b.shear, b.moment, b.slope, b.deflection),
                (
                    t(2.0) * a.shear,
                    t(2.0) * a.moment,
                    t(2.0) * a.slope,
                    t(2.0) * a.deflection
                )
            );
        }
    }
}

/// Route P: exact load scaling, constant moment and zero shear, and the fixed-end conditions.
#[test]
fn p_scaling_and_boundary_conditions() {
    properties::<f64>();
    properties::<f32>();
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
