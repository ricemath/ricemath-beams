//! Fixture replay and route P checks for distributed cantilever loads.

mod common;
use ricemath_beams::cantilever_distributed::{CantileverPartialUniform, CantileverTriangular};
use ricemath_beams::{Beam, ClosedFormExtremes, Error, Float};

/// Route X (central finite difference of the moment against the shear): the bound is
/// `|fd - shear| <= k_x * scale` with `k_x = K_X_FD`. It is coarse, not a `k * eps * scale` bound.
const K_X_FD: f64 = 1e-5;

fn cantilever_partial_uniform<T: Float>(c: &[T]) -> Result<CantileverPartialUniform<T>, Error> {
    CantileverPartialUniform::new(c[0], c[1], c[2], c[3])
}
fn cantilever_triangular<T: Float>(c: &[T]) -> Result<CantileverTriangular<T>, Error> {
    CantileverTriangular::new(c[0], c[1])
}

fn equilibrium<T: Float>(r: &common::BeamReport, partial: bool) {
    for (row, y) in &r.reactions.values {
        let c = &row.ctor;
        let (force, arm) = if partial {
            (c[3] * (c[2] - c[1]), f64::midpoint(c[1], c[2]))
        } else {
            (c[1] * c[0] / 2.0, c[0] / 3.0)
        };
        let moment = force * arm;
        let tol = 16.0 * T::EPSILON.to_f64();
        assert!((y[0] - force).abs() <= tol * (y[0].abs() + force.abs()));
        assert!((y[2] + moment).abs() <= tol * (y[2].abs() + moment.abs()));
        assert_eq!((y[1], y[3]), (0.0, 0.0));
    }
}
fn replay_partial<T: Float>(counts: [(usize, usize); 4]) {
    let r =
        common::replay_beam::<T, _, _>("cantilever_partial_uniform", cantilever_partial_uniform);
    assert!(r.max_o_err().is_finite());
    assert_eq!(r.counts(), [counts[0], counts[1], counts[2]]);
    let x = common::replay_extremes::<T, _, _, _>(
        "cantilever_partial_uniform",
        cantilever_partial_uniform,
        ClosedFormExtremes::extremes,
    );
    assert_eq!((x.rows, x.errors), counts[3]);
    equilibrium::<T>(&r, true);
}
fn replay_triangular<T: Float>(counts: [(usize, usize); 4]) {
    let r = common::replay_beam::<T, _, _>("cantilever_triangular", cantilever_triangular);
    assert!(r.max_o_err().is_finite());
    assert_eq!(r.counts(), [counts[0], counts[1], counts[2]]);
    let x = common::replay_extremes::<T, _, _, _>(
        "cantilever_triangular",
        cantilever_triangular,
        ClosedFormExtremes::extremes,
    );
    assert_eq!((x.rows, x.errors), counts[3]);
    equilibrium::<T>(&r, false);
}
#[test]
fn cantilever_partial_uniform_f64() {
    replay_partial::<f64>([(12, 12), (22, 0), (331, 9), (24, 2)]);
}
#[test]
fn cantilever_partial_uniform_f32() {
    replay_partial::<f32>([(12, 12), (22, 0), (314, 9), (23, 2)]);
}
#[test]
fn cantilever_triangular_f64() {
    replay_triangular::<f64>([(6, 6), (12, 0), (141, 9), (14, 2)]);
}
#[test]
fn cantilever_triangular_f32() {
    replay_triangular::<f32>([(6, 6), (12, 0), (140, 9), (14, 2)]);
}

#[test]
fn p_moment_derivative_is_shear() {
    let partial = CantileverPartialUniform::new(8.0, 2.0, 6.0, 2.5).unwrap();
    let triangular = CantileverTriangular::new(8.0, 2.5).unwrap();
    let beams: [&dyn Beam<f64>; 2] = [&partial, &triangular];
    for b in beams {
        let h = b.length() / 1024.0;
        let scale = b.at(0.0, 3.0, 0.5).unwrap().shear.abs();
        for x in [0.5, 1.5, 3.0, 5.5, 7.5] {
            let lo = b.at(x - h, 3.0, 0.5).unwrap();
            let hi = b.at(x + h, 3.0, 0.5).unwrap();
            let mid = b.at(x, 3.0, 0.5).unwrap();
            assert!(((hi.moment - lo.moment) / (2.0 * h) - mid.shear).abs() <= K_X_FD * scale); // route X, k_x = K_X_FD
        }
    }
}

fn scaling_and_boundaries<T: Float>() {
    let n = T::from_f64;
    let partial = CantileverPartialUniform::new(n(8.0), n(2.0), n(6.0), n(2.5)).unwrap();
    let partial2 = CantileverPartialUniform::new(n(8.0), n(2.0), n(6.0), n(5.0)).unwrap();
    let triangular = CantileverTriangular::new(n(8.0), n(2.5)).unwrap();
    let triangular2 = CantileverTriangular::new(n(8.0), n(5.0)).unwrap();
    let pairs: [(&dyn Beam<T>, &dyn Beam<T>); 2] =
        [(&partial, &partial2), (&triangular, &triangular2)];
    for (index, (b, twice)) in pairs.into_iter().enumerate() {
        let (r, r2) = (b.reactions().unwrap(), twice.reactions().unwrap());
        assert_eq!(
            [r2.force_a, r2.force_b, r2.moment_a, r2.moment_b],
            [r.force_a, r.force_b, r.moment_a, r.moment_b].map(|v| n(2.0) * v)
        );
        let samples: Vec<_> = [0.0, 1.0, 2.0, 4.0, 6.0, 7.0, 8.0]
            .map(|x| {
                let (r, r2) = (
                    b.at(n(x), n(3.0), n(0.5)).unwrap(),
                    twice.at(n(x), n(3.0), n(0.5)).unwrap(),
                );
                assert_eq!(
                    [r2.shear, r2.moment, r2.slope, r2.deflection],
                    [r.shear, r.moment, r.slope, r.deflection].map(|v| n(2.0) * v)
                );
                [r.shear, r.moment, r.slope, r.deflection]
            })
            .into_iter()
            .collect();
        let scales: [T; 4] = core::array::from_fn(|j| {
            samples
                .iter()
                .fold(T::ZERO, |a, r| if r[j].abs() > a { r[j].abs() } else { a })
        });
        let zero = |v: T, j: usize| assert!(v.abs() <= n(64.0) * T::EPSILON * scales[j]);
        zero(samples[0][2], 2);
        zero(samples[0][3], 3);
        zero(samples[6][0], 0);
        zero(samples[6][1], 1);
        if index == 0 {
            for r in &samples[5..] {
                zero(r[0], 0);
                zero(r[1], 1);
                zero(r[2] - samples[4][2], 2);
            }
        }
    }
}
#[test]
fn p_scaling_and_boundaries() {
    scaling_and_boundaries::<f64>();
    scaling_and_boundaries::<f32>();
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
