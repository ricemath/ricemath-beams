//! Overhang fixture replay (O) and equilibrium, derivatives, scaling and boundaries (P).

mod common;
use ricemath_beams::overhang::{OverhangPoint, OverhangUniform};
use ricemath_beams::{Beam, ClosedFormExtremes, Error, Float};

/// Route X (central finite difference of the moment against the shear): the bound is
/// `|fd - shear| <= k_x * scale` with `k_x = K_X_FD`. It is coarse, not a `k * eps * scale` bound.
const K_X_FD: f64 = 1e-5;

fn overhang_point<T: Float>(c: &[T]) -> Result<OverhangPoint<T>, Error> {
    OverhangPoint::new(c[0], c[1], c[2])
}

fn overhang_uniform<T: Float>(c: &[T]) -> Result<OverhangUniform<T>, Error> {
    OverhangUniform::new(c[0], c[1], c[2])
}

// Given fixture rows, when replayed, then all counts, oracle checks and equilibrium hold.
fn replay<T: Float>(at_rows: usize, point: bool) {
    let r = if point {
        let x =
            common::replay_extremes::<T, _, _, _>("overhang_point", overhang_point, |b, e, i| {
                b.extremes(e, i)
            });
        assert_eq!((x.rows, x.errors), (18, 2));
        common::replay_beam::<T, _, _>("overhang_point", overhang_point)
    } else {
        common::replay_beam::<T, _, _>("overhang_uniform", overhang_uniform)
    };
    assert_eq!(r.counts(), [(10, 10), (16, 0), (at_rows, 9)]);
    assert!(r.max_o_err().is_finite());
    let eps = T::EPSILON.to_f64();
    for (row, y) in &r.reactions.values {
        let (span, c, load) = (row.ctor[0], row.ctor[1], row.ctor[2]);
        let total = if point { load } else { load * (span + c) };
        assert!(
            (y[0] + y[1] - total).abs() <= 16.0 * eps * (y[0].abs() + y[1].abs() + total.abs())
        );
        let a = y[0] * span;
        let b = if point {
            -load * c
        } else {
            total * (span - c) / 2.0
        };
        assert!((a - b).abs() <= 16.0 * eps * (a.abs() + b.abs()), "{row:?}");
    }
}

#[test]
fn overhang_point_f64() {
    replay::<f64>(222, true);
}

#[test]
fn overhang_point_f32() {
    replay::<f32>(219, true);
}

#[test]
fn overhang_uniform_f64() {
    replay::<f64>(222, false);
}

#[test]
fn overhang_uniform_f32() {
    replay::<f32>(219, false);
}

// Given either load case, when the load doubles, then every reaction and response doubles.
fn scaling_and_boundaries<T: Float>() {
    let n = T::from_f64;
    let (p, p2) = (
        OverhangPoint::new(n(6.0), n(2.0), n(3.0)).unwrap(),
        OverhangPoint::new(n(6.0), n(2.0), n(6.0)).unwrap(),
    );
    let (u, u2) = (
        OverhangUniform::new(n(6.0), n(2.0), n(3.0)).unwrap(),
        OverhangUniform::new(n(6.0), n(2.0), n(6.0)).unwrap(),
    );
    let beams: [(&dyn Beam<T>, &dyn Beam<T>, bool); 2] = [(&p, &p2, true), (&u, &u2, false)];
    for (b, twice, point) in beams {
        assert_eq!(b.length(), n(8.0));
        let (r, s) = (b.reactions().unwrap(), twice.reactions().unwrap());
        for (a, doubled) in [
            (r.force_a, s.force_a),
            (r.force_b, s.force_b),
            (r.moment_a, s.moment_a),
            (r.moment_b, s.moment_b),
        ] {
            assert_eq!(doubled, n(2.0) * a);
        }
        let (mut dmax, mut mmax, mut vmax) = (T::ZERO, T::ZERO, T::ZERO);
        for x in [0.0, 1.0, 3.0, 5.0, 6.0, 7.0, 8.0] {
            let a = b.at(n(x), n(2.0), n(4.0)).unwrap();
            let s = twice.at(n(x), n(2.0), n(4.0)).unwrap();
            for (a, doubled) in [
                (a.shear, s.shear),
                (a.moment, s.moment),
                (a.slope, s.slope),
                (a.deflection, s.deflection),
            ] {
                assert_eq!(doubled, n(2.0) * a);
            }
            if a.deflection.abs() > dmax {
                dmax = a.deflection.abs();
            }
            if a.moment.abs() > mmax {
                mmax = a.moment.abs();
            }
            if a.shear.abs() > vmax {
                vmax = a.shear.abs();
            }
        }
        // Given the supports and free end, when sampled, then their boundary values vanish.
        let tol = n(64.0) * T::EPSILON;
        for x in [0.0, 6.0] {
            assert!(b.at(n(x), n(2.0), n(4.0)).unwrap().deflection.abs() <= tol * dmax);
        }
        let tip = b.at(n(8.0), n(2.0), n(4.0)).unwrap();
        assert!(tip.moment.abs() <= tol * mmax);
        assert!(tip.shear.abs() <= tol * vmax);
        if point {
            assert!(b.at(T::ZERO, n(2.0), n(4.0)).unwrap().moment.abs() <= tol * mmax);
        }
    }
}

#[test]
fn properties_f64() {
    scaling_and_boundaries::<f64>();
}

#[test]
fn properties_f32() {
    scaling_and_boundaries::<f32>();
}

// Given five positions away from supports and loads, when differenced, then dM/dx = V.
#[test]
fn moment_derivative() {
    let p = OverhangPoint::new(6.0_f64, 2.0, 3.0).unwrap();
    let u = OverhangUniform::new(6.0_f64, 2.0, 3.0).unwrap();
    let beams: [(&dyn Beam<f64>, f64); 2] = [(&p, 3.0), (&u, 10.0)];
    for (b, vmax) in beams {
        let h = b.length() / 1024.0;
        for x in [0.5, 2.0, 4.0, 6.5, 7.5] {
            let lo = b.at(x - h, 2.0, 4.0).unwrap();
            let hi = b.at(x + h, 2.0, 4.0).unwrap();
            let mid = b.at(x, 2.0, 4.0).unwrap();
            assert!(((hi.moment - lo.moment) / (2.0 * h) - mid.shear).abs() <= K_X_FD * vmax); // route X, k_x = K_X_FD
        }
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
