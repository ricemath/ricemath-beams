//! Fixture replays (routes O, S and X) and route P properties for distributed simple loads.
mod common;
use ricemath_beams::simple_distributed::{SimplePartialUniform, SimpleTriangular};
use ricemath_beams::{Beam, ClosedFormExtremes, Error, Float};
use ricemath_beams::{Response, SimpleUniform};

/// Route X (central finite difference of the moment against the shear): the bound is
/// `|fd - shear| <= k_x * scale` with `k_x = K_X_FD`. It is coarse, not a `k * eps * scale` bound.
const K_X_FD: f64 = 1e-5;

fn simple_partial_uniform<T: Float>(c: &[T]) -> Result<SimplePartialUniform<T>, Error> {
    SimplePartialUniform::new(c[0], c[1], c[2], c[3])
}
fn simple_triangular<T: Float>(c: &[T]) -> Result<SimpleTriangular<T>, Error> {
    SimpleTriangular::new(c[0], c[1])
}

fn replay_partial<T: Float>(at: usize) {
    let r = common::replay_beam::<T, _, _>("simple_partial_uniform", simple_partial_uniform);
    assert!(r.max_o_err().is_finite());
    assert_eq!(r.counts(), [(12, 12), (22, 0), (at, 9)]);
    equilibrium(&r.reactions, T::EPSILON.to_f64(), true);
}
fn replay_triangular<T: Float>(at: usize) {
    let r = common::replay_beam::<T, _, _>("simple_triangular", simple_triangular);
    assert!(r.max_o_err().is_finite());
    assert_eq!(r.counts(), [(6, 6), (12, 0), (at, 9)]);
    let x =
        common::replay_extremes::<T, _, _, _>("simple_triangular", simple_triangular, |b, e, i| {
            b.extremes(e, i)
        });
    assert_eq!((x.rows, x.errors), (14, 2));
    equilibrium(&r.reactions, T::EPSILON.to_f64(), false);
}
#[test]
fn simple_partial_uniform_f64() {
    replay_partial::<f64>(331);
}
#[test]
fn simple_partial_uniform_f32() {
    replay_partial::<f32>(322);
}
#[test]
fn simple_triangular_f64() {
    replay_triangular::<f64>(141);
}
#[test]
fn simple_triangular_f32() {
    replay_triangular::<f32>(140);
}

// Route P: force and moment equilibrium for every reaction fixture, for both precisions.
fn equilibrium(r: &common::Report, eps: f64, partial: bool) {
    for (row, y) in &r.values {
        let c = &row.ctor;
        let (total, center) = if partial {
            (c[3] * (c[2] - c[1]), f64::midpoint(c[1], c[2]))
        } else {
            (c[1] * c[0] / 2.0, 2.0 * c[0] / 3.0)
        };
        let tol = 16.0 * eps;
        assert!((y[0] + y[1] - total).abs() <= tol * (y[0].abs() + y[1].abs() + total.abs()));
        let (a, b) = (y[1] * c[0], total * center);
        assert!((a - b).abs() <= tol * (a.abs() + b.abs()), "{row:?}");
    }
}

fn fields<T: Float>(r: Response<T>) -> [T; 4] {
    [r.shear, r.moment, r.slope, r.deflection]
}
// Route P: central differences away from supports and both partial-load boundaries.
#[test]
fn p_derivatives() {
    fn check<B: Beam<f64>>(b: &B) {
        let h = b.length() / 1024.0;
        let max_v = b
            .at(0.0, 3.0, 0.5)
            .unwrap()
            .shear
            .abs()
            .max(b.at(8.0, 3.0, 0.5).unwrap().shear.abs());
        for x in [0.5, 2.5, 4.0, 5.5, 7.5] {
            let left = b.at(x - h, 3.0, 0.5).unwrap();
            let right = b.at(x + h, 3.0, 0.5).unwrap();
            let v = b.at(x, 3.0, 0.5).unwrap().shear;
            assert!(((right.moment - left.moment) / (2.0 * h) - v).abs() <= K_X_FD * max_v); // route X, k_x = K_X_FD
        }
    }
    check(&SimplePartialUniform::new(8.0, 2.0, 6.0, 3.0).unwrap());
    check(&SimpleTriangular::new(8.0, 3.0).unwrap());
}

// Route P: exact doubling of every reaction and response field, including boundary pieces.
fn doubling<T: Float, B: Beam<T>>(a: &B, b: &B) {
    let two = T::from_f64(2.0);
    let (r, s) = (a.reactions().unwrap(), b.reactions().unwrap());
    assert_eq!(
        [s.force_a, s.force_b, s.moment_a, s.moment_b],
        [
            r.force_a * two,
            r.force_b * two,
            r.moment_a * two,
            r.moment_b * two
        ]
    );
    for x in [0.0, 0.5, 2.0, 2.5, 4.0, 6.0, 7.5, 8.0] {
        let r = fields(a.at(T::from_f64(x), two, two).unwrap());
        let s = fields(b.at(T::from_f64(x), two, two).unwrap());
        for j in 0..4 {
            assert_eq!(s[j], r[j] * two);
        }
    }
}
fn linearity<T: Float>() {
    let n = T::from_f64;
    for w in [-3.0, 0.0, 3.0] {
        doubling(
            &SimplePartialUniform::new(n(8.0), n(2.0), n(6.0), n(w)).unwrap(),
            &SimplePartialUniform::new(n(8.0), n(2.0), n(6.0), n(2.0 * w)).unwrap(),
        );
        doubling(
            &SimpleTriangular::new(n(8.0), n(w)).unwrap(),
            &SimpleTriangular::new(n(8.0), n(2.0 * w)).unwrap(),
        );
    }
}
#[test]
fn p_linearity() {
    linearity::<f64>();
    linearity::<f32>();
}

// Route P: full partial load and reflected triangular loads recover the uniform load.
fn uniform_limits<T: Float>() {
    let n = T::from_f64;
    for w in [-3.0, 0.0, 3.0] {
        let u = SimpleUniform::new(n(8.0), n(w)).unwrap();
        let p = SimplePartialUniform::new(n(8.0), n(0.0), n(8.0), n(w)).unwrap();
        let t = SimpleTriangular::new(n(8.0), n(w)).unwrap();
        let mut scale = [0.0_f64; 4];
        // Sample all fields to supply absolute bounds when a comparison is near zero.
        for j in 0..=128 {
            let x = n(f64::from(j) / 16.0);
            for b in [
                fields(u.at(x, n(3.0), n(0.5)).unwrap()),
                fields(p.at(x, n(3.0), n(0.5)).unwrap()),
                fields(t.at(x, n(3.0), n(0.5)).unwrap()),
            ] {
                for k in 0..4 {
                    scale[k] = scale[k].max(b[k].to_f64().abs());
                }
            }
        }
        for x in [0.0, 0.5, 2.0, 4.0, 6.0, 7.5, 8.0] {
            let a = fields(u.at(n(x), n(3.0), n(0.5)).unwrap());
            let b = fields(p.at(n(x), n(3.0), n(0.5)).unwrap());
            let c = fields(t.at(n(x), n(3.0), n(0.5)).unwrap());
            let d = fields(t.at(n(8.0 - x), n(3.0), n(0.5)).unwrap());
            for k in 0..4 {
                let tol = 64.0 * T::EPSILON.to_f64() * scale[k];
                assert!((a[k] - b[k]).to_f64().abs() <= tol);
                if k == 1 || k == 3 {
                    assert!((c[k] + d[k] - a[k]).to_f64().abs() <= tol);
                }
            }
        }
        let (a, b) = (u.reactions().unwrap(), p.reactions().unwrap());
        assert_eq!(a, b);
    }
}
#[test]
fn p_uniform_limits() {
    uniform_limits::<f64>();
    uniform_limits::<f32>();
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
