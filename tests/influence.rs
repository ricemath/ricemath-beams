//! Influence lines against every fixture row (routes O and P; see `tests/common/mod.rs`), for
//! f64 and f32. Routes S and X are generator checks.

#[expect(dead_code, reason = "lint standard v1 baseline: refactory clears it")]
mod common;

use ricemath_beams::influence::{
    influence_moment, influence_reaction_a, influence_reaction_b, influence_shear,
};
use ricemath_beams::{Beam, Float, SimplePoint};

fn replay_reaction_a<T: Float>() -> common::Report {
    common::replay::<T, _>("influence_reaction_a", "value", |c, _| {
        influence_reaction_a(c[0], c[1]).map(|v| vec![v])
    })
}

fn replay_reaction_b<T: Float>() -> common::Report {
    common::replay::<T, _>("influence_reaction_b", "value", |c, _| {
        influence_reaction_b(c[0], c[1]).map(|v| vec![v])
    })
}

fn replay_shear<T: Float>() -> common::Report {
    common::replay::<T, _>("influence_shear", "value", |c, _| {
        influence_shear(c[0], c[1], c[2]).map(|v| vec![v])
    })
}

fn replay_moment<T: Float>() -> common::Report {
    common::replay::<T, _>("influence_moment", "value", |c, _| {
        influence_moment(c[0], c[1], c[2]).map(|v| vec![v])
    })
}

#[test]
fn influence_reaction_a_f64() {
    let r = replay_reaction_a::<f64>();
    assert_eq!((r.rows, r.errors), (23, 5));
}

#[test]
fn influence_reaction_a_f32() {
    let r = replay_reaction_a::<f32>();
    assert_eq!((r.rows, r.errors), (23, 5));
}

#[test]
fn influence_reaction_b_f64() {
    let r = replay_reaction_b::<f64>();
    assert_eq!((r.rows, r.errors), (23, 5));
}

#[test]
fn influence_reaction_b_f32() {
    let r = replay_reaction_b::<f32>();
    assert_eq!((r.rows, r.errors), (23, 5));
}

#[test]
fn influence_shear_f64() {
    let r = replay_shear::<f64>();
    assert_eq!((r.rows, r.errors), (72, 6));
}

#[test]
fn influence_shear_f32() {
    let r = replay_shear::<f32>();
    assert_eq!((r.rows, r.errors), (72, 6));
}

#[test]
fn influence_moment_f64() {
    let r = replay_moment::<f64>();
    assert_eq!((r.rows, r.errors), (72, 6));
}

#[test]
fn influence_moment_f32() {
    let r = replay_moment::<f32>();
    assert_eq!((r.rows, r.errors), (72, 6));
}

/// Route P: the two reactions of a unit force sum to 1 and match `SimplePoint`.
#[test]
fn p_reactions() {
    let a = replay_reaction_a::<f64>();
    let b = replay_reaction_b::<f64>();
    assert_eq!(a.values.len(), b.values.len());
    for ((row_a, ya), (row_b, yb)) in a.values.iter().zip(&b.values) {
        assert_eq!(row_a.ctor, row_b.ctor);
        let (span, load_x) = (row_a.ctor[0], row_a.ctor[1]);
        assert!(
            (ya[0] + yb[0] - 1.0).abs() <= 2.0 * f64::EPSILON,
            "reactions sum for {row_a:?}"
        );
        let reactions = SimplePoint::new(span, load_x, 1.0)
            .unwrap()
            .reactions()
            .unwrap();
        assert_eq!(ya[0], reactions.force_a, "force_a for {row_a:?}");
        assert_eq!(yb[0], reactions.force_b, "force_b for {row_b:?}");
    }
}

/// Route P: the shear influence equals the shear of a unit point force (sign rule S4).
#[test]
fn p_shear() {
    let report = replay_shear::<f64>();
    for (row, y) in &report.values {
        let (span, section, load_x) = (row.ctor[0], row.ctor[1], row.ctor[2]);
        let shear = SimplePoint::new(span, load_x, 1.0)
            .unwrap()
            .at(section, 1.0, 1.0)
            .unwrap()
            .shear;
        assert_eq!(y[0], shear, "shear for {row:?}");
    }
}

/// Route P: the moment influence matches a unit point force, and the two positions swap.
#[test]
fn p_moment() {
    let report = replay_moment::<f64>();
    for (row, y) in &report.values {
        let (span, section, load_x) = (row.ctor[0], row.ctor[1], row.ctor[2]);
        let moment = SimplePoint::new(span, load_x, 1.0)
            .unwrap()
            .at(section, 1.0, 1.0)
            .unwrap()
            .moment;
        let tol = 4.0 * f64::EPSILON * span;
        assert!(
            (y[0] - moment).abs() <= tol,
            "moment for {row:?}: {} vs {moment}",
            y[0]
        );
        let swapped = influence_moment(span, load_x, section).unwrap();
        assert!(
            (y[0] - swapped).abs() <= tol,
            "moment symmetry for {row:?}: {} vs {swapped}",
            y[0]
        );
    }
}
