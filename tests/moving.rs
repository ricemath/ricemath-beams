//! Replay and property checks for moving axle loads.
#[expect(dead_code, reason = "lint standard v1 baseline: refactory clears it")]
mod common;
use ricemath_beams::influence::influence_moment;
use ricemath_beams::moving::{moving_max_moment, moving_max_moment_at};
use ricemath_beams::{Error, Float};

fn replay_at<T: Float>() -> common::Report {
    common::replay::<T, _>("moving_max_moment_at", "value", |c, _| {
        let (ax, sp) = common::train(&c[2..]);
        moving_max_moment_at(c[0], c[1], &ax, &sp).map(|m| vec![m.value, m.section, m.front])
    })
}

fn replay_absolute<T: Float>() -> common::Report {
    common::replay::<T, _>("moving_max_moment", "value", |c, _| {
        let (ax, sp) = common::train(&c[1..]);
        moving_max_moment(c[0], &ax, &sp).map(|m| vec![m.value, m.section, m.front])
    })
}

#[test]
fn moving_at_f64() {
    let r = replay_at::<f64>();
    assert_eq!((r.rows, r.errors), (53, 8));
}

#[test]
fn moving_at_f32() {
    let r = replay_at::<f32>();
    assert_eq!((r.rows, r.errors), (53, 8));
}

#[test]
fn moving_absolute_f64() {
    let r = replay_absolute::<f64>();
    assert_eq!((r.rows, r.errors), (25, 5));
}

#[test]
fn moving_absolute_f32() {
    let r = replay_absolute::<f32>();
    assert_eq!((r.rows, r.errors), (25, 5));
}

fn train_moment(span: f64, section: f64, front: f64) -> Result<f64, Error> {
    let mut value = 0.0;
    for (k, p) in [8.0, 32.0, 32.0].iter().enumerate() {
        let position = front - f64::from(u32::try_from(k).unwrap()) * 14.0;
        if (0.0..=span).contains(&position) {
            value += p * influence_moment(span, section, position)?;
        }
    }
    Ok(value)
}

#[test]
fn p_at_matches_influence_and_bounds_front_grid() {
    for section in [15.0, 30.0, 36.0] {
        let m = moving_max_moment_at(60.0, section, &[8.0, 32.0, 32.0], &[14.0, 14.0]).unwrap();
        let tolerance = 1e-12 * m.value;
        assert!((m.value - train_moment(60.0, section, m.front).unwrap()).abs() <= tolerance);
        for j in 0..=2000 {
            let front = f64::from(j) * 88.0 / 2000.0;
            assert!(train_moment(60.0, section, front).unwrap() <= m.value + tolerance);
        }
    }
}

#[test]
fn p_single_axle() {
    let m = moving_max_moment(30.0, &[10.0], &[]).unwrap();
    assert_eq!((m.value, m.section, m.front), (75.0, 15.0, 15.0));
}

#[test]
fn p_absolute_bounds_section_grid_and_is_attained() {
    for span in [30.0, 60.0] {
        let axles = [8.0, 32.0, 32.0];
        let spacings = [14.0, 14.0];
        let m = moving_max_moment(span, &axles, &spacings).unwrap();
        let tolerance = 1e-12 * m.value;
        for j in 0..=200 {
            let section = f64::from(j) * span / 200.0;
            let at = moving_max_moment_at(span, section, &axles, &spacings).unwrap();
            assert!(at.value <= m.value + tolerance);
        }
        let at = moving_max_moment_at(span, m.section, &axles, &spacings).unwrap();
        assert!((at.value - m.value).abs() <= tolerance);
    }
}

#[test]
fn p_zero_train() {
    let m = moving_max_moment(60.0, &[0.0, 0.0, 0.0], &[14.0, 14.0]).unwrap();
    assert_eq!((m.value, m.section, m.front), (0.0, 0.0, 0.0));
    for section in [0.0, 15.0, 30.0, 60.0] {
        let at = moving_max_moment_at(60.0, section, &[0.0, 0.0, 0.0], &[14.0, 14.0]).unwrap();
        assert_eq!(at.value, 0.0);
    }
}
