//! `SimplePoint` and `SimpleUniform` against every fixture row (routes O and P; see
//! `tests/common/mod.rs`), for f64 and f32. Routes S and X are generator checks (the exact
//! piecewise integration and the finite differences of `tools/oracle/`).
mod common;

use ricemath_beams::{Beam, ClosedFormExtremes, Error, Float, SimplePoint, SimpleUniform};

/// Route X (central finite difference of slope and deflection): the bound is `|fd - y| <= k_x * scale`
/// with `k_x = K_X_FD`. It is coarse, not a `k * eps * scale` bound.
const K_X_FD: f64 = 1e-5;

fn point<T: Float>(c: &[T]) -> Result<SimplePoint<T>, Error> {
    SimplePoint::new(c[0], c[1], c[2])
}

fn uniform<T: Float>(c: &[T]) -> Result<SimpleUniform<T>, Error> {
    SimpleUniform::new(c[0], c[1])
}

/// `counts`: (rows, error rows) of new, reactions, at and extremes.
fn replay_point<T: Float>(counts: [(usize, usize); 4]) {
    let r = common::replay_beam::<T, _, _>("simple_point", point);
    assert_eq!(r.counts(), [counts[0], counts[1], counts[2]]);
    let x =
        common::replay_extremes::<T, _, _, _>("simple_point", point, ClosedFormExtremes::extremes);
    assert_eq!((x.rows, x.errors), counts[3]);
    eprintln!(
        "simple_point: max O error {:.2} (new, reactions, at), {:.2} (extremes) eps*scale",
        r.max_o_err(),
        x.max_o_err
    );
    assert!(r.max_o_err() < 4.0 && x.max_o_err < 4.0);
}

fn replay_uniform<T: Float>(counts: [(usize, usize); 4]) {
    let r = common::replay_beam::<T, _, _>("simple_uniform", uniform);
    assert_eq!(r.counts(), [counts[0], counts[1], counts[2]]);
    let x = common::replay_extremes::<T, _, _, _>("simple_uniform", uniform, |b, e, i| {
        b.extremes(e, i)
    });
    assert_eq!((x.rows, x.errors), counts[3]);
    eprintln!(
        "simple_uniform: max O error {:.2} (new, reactions, at), {:.2} (extremes) eps*scale",
        r.max_o_err(),
        x.max_o_err
    );
    assert!(r.max_o_err() < 4.0 && x.max_o_err < 4.0);
}

#[test]
fn simple_point_f64() {
    replay_point::<f64>([(9, 9), (23, 0), (318, 9), (25, 2)]);
}

#[test]
fn simple_point_f32() {
    replay_point::<f32>([(9, 9), (23, 0), (313, 9), (25, 2)]);
}

#[test]
fn simple_uniform_f64() {
    replay_uniform::<f64>([(6, 6), (12, 0), (141, 9), (14, 2)]);
}

#[test]
fn simple_uniform_f32() {
    replay_uniform::<f32>([(6, 6), (12, 0), (140, 9), (14, 2)]);
}

/// Route P: the reactions are in equilibrium with the load (forces, and moments about A).
#[test]
fn p_equilibrium() {
    let r = common::replay::<f64, _>("simple_point", "reactions", |c, _| {
        let r = point(c)?.reactions()?;
        Ok(vec![r.force_a, r.force_b, r.moment_a, r.moment_b])
    });
    for (row, y) in &r.values {
        let (span, a, p) = (row.ctor[0], row.ctor[1], row.ctor[2]);
        let tol = 4.0 * f64::EPSILON * (y[0].abs() + y[1].abs() + p.abs());
        assert!((y[0] + y[1] - p).abs() <= tol, "forces: {row:?}");
        assert!(
            (y[1] * span - p * a).abs() <= tol * span,
            "moments: {row:?}"
        );
    }
    let r = common::replay::<f32, _>("simple_uniform", "reactions", |c, _| {
        let r = uniform(c)?.reactions()?;
        Ok(vec![r.force_a, r.force_b, r.moment_a, r.moment_b])
    });
    assert_eq!(r.values.len(), 12);
    for (row, y) in &r.values {
        let total = row.ctor[1] * row.ctor[0];
        let tol = 4.0 * f64::from(f32::EPSILON) * total.abs();
        assert!((y[0] + y[1] - total).abs() <= tol, "forces: {row:?}");
        assert!((y[1] - total / 2.0).abs() <= tol, "moments: {row:?}");
    }
}

/// Route P: `dM/dx = V`, `d slope/dx = M / (E I)` and `d deflection/dx = slope`, by central
/// differences away from the load point (f64).
#[test]
fn p_derivatives() {
    let (span, e, i) = (8.0_f64, 3.0, 0.5);
    let h = span / 1024.0;
    let point = SimplePoint::new(span, 3.0, 7.0).unwrap();
    let uniform = SimpleUniform::new(span, 2.5).unwrap();
    let beams: [(&dyn Beam<f64>, f64); 2] = [(&point, 21.0), (&uniform, 80.0)];
    for (beam, m_scale) in beams {
        for x in [0.5, 1.0, 2.5, 3.5, 4.0, 5.25, 7.5] {
            let (lo, mid, hi) = (
                beam.at(x - h, e, i).unwrap(),
                beam.at(x, e, i).unwrap(),
                beam.at(x + h, e, i).unwrap(),
            );
            let d = |a: f64, b: f64| (b - a) / (2.0 * h);
            // M is a polynomial of degree 2 at most in a piece: the central difference is exact.
            assert!((d(lo.moment, hi.moment) - mid.shear).abs() <= 1e-10 * m_scale);
            // The slope has degree 3 and the deflection degree 4: the error is of the order h^2.
            let t_scale = m_scale * span / (e * i);
            assert!(
                (d(lo.slope, hi.slope) - mid.moment / (e * i)).abs() <= K_X_FD * t_scale / span
            ); // route X, k_x = K_X_FD
            assert!((d(lo.deflection, hi.deflection) - mid.slope).abs() <= K_X_FD * t_scale); // route X, k_x = K_X_FD
        }
    }
}

/// Route P: the mirror load at the mirror position gives the mirror result (shear and slope
/// change sign).
#[test]
fn p_symmetry() {
    let (span, e, i) = (8.0_f64, 2.0, 4.0);
    let left = SimplePoint::new(span, 3.0, 5.0).unwrap();
    let right = SimplePoint::new(span, 5.0, 5.0).unwrap();
    let even = SimpleUniform::new(span, 1.5).unwrap();
    for x in [0.0, 0.5, 1.0, 2.0, 3.5, 4.0, 6.0, 7.25] {
        let (a, b) = (left.at(x, e, i).unwrap(), right.at(span - x, e, i).unwrap());
        let tol = 8.0 * f64::EPSILON;
        assert!((a.shear + b.shear).abs() <= tol * 5.0, "x = {x}");
        assert!((a.moment - b.moment).abs() <= tol * 40.0, "x = {x}");
        assert!((a.slope + b.slope).abs() <= tol * 40.0, "x = {x}");
        assert!(
            (a.deflection - b.deflection).abs() <= tol * 320.0,
            "x = {x}"
        );
        let (a, b) = (even.at(x, e, i).unwrap(), even.at(span - x, e, i).unwrap());
        assert!((a.shear + b.shear).abs() <= tol * 12.0);
        assert!((a.moment - b.moment).abs() <= tol * 96.0);
        assert!((a.slope + b.slope).abs() <= tol * 96.0);
        assert!((a.deflection - b.deflection).abs() <= tol * 768.0);
    }
    // The extreme deflection of the mirror load is at the mirror position.
    let (a, b) = (left.extremes(e, i).unwrap(), right.extremes(e, i).unwrap());
    assert!((a.deflection.x + b.deflection.x - span).abs() <= 8.0 * f64::EPSILON * span);
    assert!((a.deflection.value - b.deflection.value).abs() <= 1e-14);
    assert_eq!((a.moment.x, b.moment.x), (3.0, 5.0));
}

/// Route P: the result is linear in the load. A load times 2 gives each value times 2 exactly;
/// the sum of two loads gives the sum of the results.
#[test]
fn p_linear_superposition() {
    let (span, a, e, i) = (3.7_f64, 1.3, 210_000.0, 85.0);
    let one = SimplePoint::new(span, a, 2.75).unwrap();
    let two = SimplePoint::new(span, a, 5.5).unwrap();
    let other = SimplePoint::new(span, a, 4.0).unwrap();
    let sum = SimplePoint::new(span, a, 6.75).unwrap();
    let u1 = SimpleUniform::new(3.7_f32, 0.375).unwrap();
    let u2 = SimpleUniform::new(3.7_f32, 0.75).unwrap();
    for x in [0.0, 0.4, 1.3, 2.0, 3.7] {
        let (r1, r2) = (one.at(x, e, i).unwrap(), two.at(x, e, i).unwrap());
        assert_eq!(
            (r2.shear, r2.moment, r2.slope, r2.deflection),
            (
                2.0 * r1.shear,
                2.0 * r1.moment,
                2.0 * r1.slope,
                2.0 * r1.deflection
            )
        );
        let (ro, rs) = (other.at(x, e, i).unwrap(), sum.at(x, e, i).unwrap());
        let tol = 8.0 * f64::EPSILON;
        assert!((r1.shear + ro.shear - rs.shear).abs() <= tol * rs.shear.abs());
        assert!((r1.moment + ro.moment - rs.moment).abs() <= tol * rs.moment.abs());
        assert!((r1.slope + ro.slope - rs.slope).abs() <= tol * (r1.slope.abs() + ro.slope.abs()));
        assert!((r1.deflection + ro.deflection - rs.deflection).abs() <= tol * rs.deflection.abs());
        let x = <f32 as Float>::from_f64(x);
        let (s1, s2) = (
            u1.at(x, 210_000.0, 85.0).unwrap(),
            u2.at(x, 210_000.0, 85.0).unwrap(),
        );
        assert_eq!(
            (s2.shear, s2.moment, s2.deflection),
            (2.0 * s1.shear, 2.0 * s1.moment, 2.0 * s1.deflection)
        );
    }
}

/// Route P: Maxwell-Betti. The deflection at `b` from a unit force at `a` is equal to the
/// deflection at `a` from a unit force at `b`.
#[test]
fn p_maxwell_betti() {
    let (span, e, i) = (12.0_f64, 29000.0, 428.0);
    for (a, b) in [(1.0, 7.5), (3.0, 4.0), (0.25, 11.5), (6.0, 2.0), (5.0, 5.0)] {
        let at_b = SimplePoint::new(span, a, 1.0).unwrap().at(b, e, i).unwrap();
        let at_a = SimplePoint::new(span, b, 1.0).unwrap().at(a, e, i).unwrap();
        let tol = 64.0 * f64::EPSILON * at_b.deflection.abs();
        assert!(
            (at_b.deflection - at_a.deflection).abs() <= tol,
            "a = {a}, b = {b}: {} vs {}",
            at_b.deflection,
            at_a.deflection
        );
    }
}

/// Route P: the extreme values are values of `at`, and no sampled position has a larger
/// absolute value.
#[test]
fn p_extremes_are_the_largest_values() {
    fn check<B: ClosedFormExtremes<f64>>(beam: &B, e: f64, i: f64) {
        let ext = beam.extremes(e, i).unwrap();
        let at_m = beam.at(ext.moment.x, e, i).unwrap();
        let at_d = beam.at(ext.deflection.x, e, i).unwrap();
        assert!((at_m.moment - ext.moment.value).abs() <= 1e-13 * ext.moment.value.abs());
        assert!(
            (at_d.deflection - ext.deflection.value).abs() <= 1e-13 * ext.deflection.value.abs()
        );
        for j in 0..=1000 {
            let r = beam
                .at(beam.length() * f64::from(j) / 1000.0, e, i)
                .unwrap();
            assert!(r.moment.abs() <= ext.moment.value.abs() * (1.0 + 1e-13));
            assert!(r.deflection.abs() <= ext.deflection.value.abs() * (1.0 + 1e-13));
        }
    }
    for a in [0.0625, 1.0, 2.9, 5.0, 6.1, 9.99] {
        check(&SimplePoint::new(10.0, a, -3.0).unwrap(), 2.0e5, 31.0);
    }
    check(&SimpleUniform::new(10.0, 4.0).unwrap(), 2.0e5, 31.0);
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
