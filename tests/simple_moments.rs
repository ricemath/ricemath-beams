//! Fixture replay and route P properties for applied couples and end moments.

mod common;

use ricemath_beams::simple_moments::{SimpleCouple, SimpleEndMoments};
use ricemath_beams::{Beam, Error, Float};

/// Route X (central finite difference of the moment against the shear): the bound is
/// `|fd - shear| <= k_x * scale` with `k_x = K_X_FD`. It is coarse, not a `k * eps * scale` bound.
const K_X_FD: f64 = 1e-5;

fn simple_couple<T: Float>(c: &[T]) -> Result<SimpleCouple<T>, Error> {
    SimpleCouple::new(c[0], c[1], c[2])
}

fn simple_end_moments<T: Float>(c: &[T]) -> Result<SimpleEndMoments<T>, Error> {
    SimpleEndMoments::new(c[0], c[1], c[2])
}

// Given fixture reactions, when replayed, then forces and moments balance (route P).
fn replay<T: Float>(couple: bool) {
    let r = if couple {
        common::replay_beam::<T, _, _>("simple_couple", simple_couple)
    } else {
        common::replay_beam::<T, _, _>("simple_end_moments", simple_end_moments)
    };
    let counts = if couple {
        [(9, 9), (18, 0), (252, 9)]
    } else {
        [(8, 8), (20, 0), (229, 9)]
    };
    assert_eq!(r.counts(), counts);
    assert!(r.max_o_err().is_finite());
    let eps = T::EPSILON.to_f64();
    for (row, y) in &r.reactions.values {
        assert!((y[0] + y[1]).abs() <= 16.0 * eps * (y[0].abs() + y[1].abs()));
        let (lhs, rhs, scale) = if couple {
            let lhs = y[1] * row.ctor[0];
            (lhs, row.ctor[2], lhs.abs() + row.ctor[2].abs())
        } else {
            let lhs = y[0] * row.ctor[0];
            let (ma, mb) = (row.ctor[1], row.ctor[2]);
            (lhs, mb - ma, lhs.abs() + mb.abs() + ma.abs())
        };
        assert!((lhs - rhs).abs() <= 16.0 * eps * scale, "{row:?}");
    }
}

#[test]
fn simple_couple_f64() {
    replay::<f64>(true);
}

#[test]
fn simple_couple_f32() {
    replay::<f32>(true);
}

#[test]
fn simple_end_moments_f64() {
    replay::<f64>(false);
}

#[test]
fn simple_end_moments_f32() {
    replay::<f32>(false);
}

// Given either beam, when moments are differentiated away from a load, then dM/dx = V.
#[test]
fn p_derivatives() {
    let couple = SimpleCouple::new(8.0_f64, 3.0, 7.0).unwrap();
    let ends = SimpleEndMoments::new(8.0_f64, -2.0, 5.0).unwrap();
    let beams: [&dyn Beam<f64>; 2] = [&couple, &ends];
    for beam in beams {
        let h = beam.length() / 1024.0;
        let scale = beam.at(0.0, 3.0, 0.5).unwrap().shear.abs();
        for x in [0.5, 2.5, 3.5, 5.0, 7.5] {
            let lo = beam.at(x - h, 3.0, 0.5).unwrap();
            let hi = beam.at(x + h, 3.0, 0.5).unwrap();
            let mid = beam.at(x, 3.0, 0.5).unwrap();
            assert!(((hi.moment - lo.moment) / (2.0 * h) - mid.shear).abs() <= K_X_FD * scale); // route X, k_x = K_X_FD
        }
    }
}

// Given a beam, when all moments double, then every result field doubles exactly.
fn scaling<T: Float>() {
    let n = T::from_f64;
    let couple = SimpleCouple::new(n(8.0), n(3.0), n(7.0)).unwrap();
    let couple2 = SimpleCouple::new(n(8.0), n(3.0), n(14.0)).unwrap();
    let ends = SimpleEndMoments::new(n(8.0), n(-2.0), n(5.0)).unwrap();
    let ends2 = SimpleEndMoments::new(n(8.0), n(-4.0), n(10.0)).unwrap();
    let pairs: [(&dyn Beam<T>, &dyn Beam<T>); 2] = [(&couple, &couple2), (&ends, &ends2)];
    for (a, b) in pairs {
        let (r, s) = (a.reactions().unwrap(), b.reactions().unwrap());
        for (u, v) in [
            (r.force_a, s.force_a),
            (r.force_b, s.force_b),
            (r.moment_a, s.moment_a),
            (r.moment_b, s.moment_b),
        ] {
            assert_eq!(n(2.0) * u, v);
        }
        for x in [0.0, 0.5, 2.5, 3.0, 3.5, 5.0, 8.0] {
            let (r, s) = (
                a.at(n(x), n(3.0), n(0.5)).unwrap(),
                b.at(n(x), n(3.0), n(0.5)).unwrap(),
            );
            for (u, v) in [
                (r.shear, s.shear),
                (r.moment, s.moment),
                (r.slope, s.slope),
                (r.deflection, s.deflection),
            ] {
                assert_eq!(n(2.0) * u, v);
            }
        }
    }
}

#[test]
fn p_scaling() {
    scaling::<f64>();
    scaling::<f32>();
}

// Given support conditions and moments, when evaluated, then endpoints and the jump agree.
#[test]
fn p_supports_and_moments() {
    let couple = SimpleCouple::new(8.0_f64, 3.0, 7.0).unwrap();
    let ends = SimpleEndMoments::new(8.0_f64, -2.0, 5.0).unwrap();
    let equal = SimpleEndMoments::new(8.0_f64, 5.0, 5.0).unwrap();
    let beams: [&dyn Beam<f64>; 3] = [&couple, &ends, &equal];
    for beam in beams {
        let scale = (0..=1024)
            .map(|k| {
                beam.at(f64::from(k) / 128.0, 3.0, 0.5)
                    .unwrap()
                    .deflection
                    .abs()
            })
            .fold(0.0_f64, f64::max);
        for x in [0.0, 8.0] {
            assert!(beam.at(x, 3.0, 0.5).unwrap().deflection.abs() <= 64.0 * f64::EPSILON * scale);
        }
    }
    assert_eq!(ends.at(0.0, 3.0, 0.5).unwrap().moment, -2.0);
    assert_eq!(ends.at(8.0, 3.0, 0.5).unwrap().moment, 5.0);
    for x in [0.0, 0.5, 2.5, 3.0, 5.0, 8.0] {
        assert_eq!(equal.at(x, 3.0, 0.5).unwrap().moment, 5.0);
    }
    let left = couple
        .at(f64::from_bits(3.0_f64.to_bits() - 1), 3.0, 0.5)
        .unwrap();
    let right = couple.at(3.0, 3.0, 0.5).unwrap();
    assert!(
        (right.moment - left.moment - 7.0).abs()
            <= 64.0 * f64::EPSILON * right.moment.abs().max(left.moment.abs())
    );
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

// Given valid extreme fixtures, when replayed, then value and error row counts agree.
#[test]
fn fixture_extremes_accepts_valid_point_rows() {
    let r = common::replay_extremes::<f64, _, _, _>(
        "simple_point",
        |c| ricemath_beams::SimplePoint::new(c[0], c[1], c[2]),
        ricemath_beams::ClosedFormExtremes::extremes,
    );
    assert_eq!((r.rows, r.errors), (25, 2));
    assert!(r.max_o_err.is_finite());
}
