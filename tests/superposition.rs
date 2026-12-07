//! `LoadedBeam` fixture replay (routes O/S) and superposition properties (route P).

mod common;

use ricemath_beams::superposition::LoadedBeam;
use ricemath_beams::{Beam, Error, Float, Load, SimplePoint, SimpleUniform};

/// Route P (property check on f64): the bound is `|lhs - rhs| <= k_p * scale` with `k_p = K_P`, the
/// relative multiplier of the scale (about 4500 eps for f64). `scale` is stated at each use.
const K_P: f64 = 1e-12;

fn replay_new<T: Float>() {
    let r = common::replay::<T, _>("loaded_beam", "new", |c, _| {
        let l = common::loads(&c[1..]);
        LoadedBeam::simple(c[0], &l).map(|_| Vec::new())
    });
    assert_eq!((r.rows, r.errors), (9, 9));
}

fn replay_reactions<T: Float>() {
    let r = common::replay::<T, _>("loaded_beam", "reactions", |c, _| {
        let l = common::loads(&c[1..]);
        let r = LoadedBeam::simple(c[0], &l)?.reactions()?;
        Ok(vec![r.force_a, r.force_b, r.moment_a, r.moment_b])
    });
    assert_eq!((r.rows, r.errors), (11, 0));
}

fn replay_at<T: Float>(rows: usize) {
    let r = common::replay::<T, _>("loaded_beam", "at", |c, a| {
        let l = common::loads(&c[1..]);
        let r = LoadedBeam::simple(c[0], &l)?.at(a[0], a[1], a[2])?;
        Ok(vec![r.shear, r.moment, r.slope, r.deflection])
    });
    assert_eq!((r.rows, r.errors), (rows, 4));
}

#[test]
fn loaded_beam_f64() {
    replay_new::<f64>();
    replay_reactions::<f64>();
    replay_at::<f64>(102);
}

#[test]
fn loaded_beam_f32() {
    replay_new::<f32>();
    replay_reactions::<f32>();
    replay_at::<f32>(97);
}

const XS: [f64; 5] = [0.0, 1.0, 2.5, 4.0, 6.0];

fn reactions(b: &impl Beam<f64>) -> [f64; 4] {
    let r = b.reactions().unwrap();
    [r.force_a, r.force_b, r.moment_a, r.moment_b]
}

fn responses(b: &impl Beam<f64>) -> [[f64; 4]; 5] {
    XS.map(|x| {
        let r = b.at(x, 3.0, 0.5).unwrap();
        [r.shear, r.moment, r.slope, r.deflection]
    })
}

fn close(actual: &[[f64; 4]], expected: &[[f64; 4]]) {
    for field in 0..4 {
        let scale = expected.iter().map(|r| r[field].abs()).fold(0.0, f64::max);
        for (a, b) in actual.iter().zip(expected) {
            assert!(
                (a[field] - b[field]).abs() <= K_P * scale, // route P, k_p = K_P, scale as computed above
                "field {field}: {} vs {}, scale {scale}",
                a[field],
                b[field]
            );
        }
    }
}

// Given one elementary load, when evaluated, then the closed-form partner agrees (route P).
#[test]
fn p_closed_form_partners() {
    let point = [Load::Point { a: 2.0, p: 7.0 }];
    let uniform = [Load::Distributed {
        a1: 0.0,
        a2: 6.0,
        w1: 2.5,
        w2: 2.5,
    }];
    let bp = LoadedBeam::simple(6.0, &point).unwrap();
    let bu = LoadedBeam::simple(6.0, &uniform).unwrap();
    let sp = SimplePoint::new(6.0, 2.0, 7.0).unwrap();
    let su = SimpleUniform::new(6.0, 2.5).unwrap();
    assert_eq!(bp.length(), 6.0);
    close(&[reactions(&bp)], &[reactions(&sp)]);
    close(&responses(&bp), &responses(&sp));
    close(&[reactions(&bu)], &[reactions(&su)]);
    close(&responses(&bu), &responses(&su));
}

fn mixed_loads() -> [Load<f64>; 3] {
    [
        Load::Point { a: 2.0, p: 7.0 },
        Load::Couple { a: 2.5, m: 4.0 },
        Load::Distributed {
            a1: 1.0,
            a2: 4.0,
            w1: 2.0,
            w2: 5.0,
        },
    ]
}

// Given three loads, when combined, then each field is the sum of the separate beams.
#[test]
fn p_superposition() {
    let loads = mixed_loads();
    let beam = LoadedBeam::simple(6.0, &loads).unwrap();
    let mut rr = [0.0; 4];
    let mut at = [[0.0; 4]; 5];
    for load in &loads {
        let single = LoadedBeam::simple(6.0, core::slice::from_ref(load)).unwrap();
        for (sum, value) in rr.iter_mut().zip(reactions(&single)) {
            *sum += value;
        }
        for (sum, value) in at.iter_mut().zip(responses(&single)) {
            for (s, v) in sum.iter_mut().zip(value) {
                *s += v;
            }
        }
    }
    close(&[reactions(&beam)], &[rr]);
    close(&responses(&beam), &at);
}

// Given no loads, when evaluated, then every reaction and response field is zero.
#[test]
fn p_empty() {
    let beam = LoadedBeam::simple(6.0, &[]).unwrap();
    assert_eq!(reactions(&beam), [0.0; 4]);
    assert_eq!(responses(&beam), [[0.0; 4]; 5]);
}

// Given a clockwise couple, when crossing its position, then moment jumps upward by m.
#[test]
fn p_couple_sign_and_jump() {
    let loads = [Load::Couple { a: 2.5, m: 4.0 }];
    let beam = LoadedBeam::simple(6.0, &loads).unwrap();
    let r = beam.reactions().unwrap();
    let tol = 4.0 * f64::EPSILON * 4.0;
    assert!((r.force_b * 6.0 - 4.0).abs() <= tol);
    assert!((r.force_a + r.force_b).abs() <= tol);
    let right = beam.at(2.5, 3.0, 0.5).unwrap();
    let left = beam.at(2.5 * (1.0 - f64::EPSILON), 3.0, 0.5).unwrap();
    assert!((right.moment - left.moment - 4.0).abs() <= K_P * 4.0); // route P, k_p = K_P, scale = 4 kN·m couple
}

// Given doubled loads, when evaluated, then every field doubles exactly.
#[test]
fn p_exact_load_scaling() {
    for load in mixed_loads() {
        let doubled = match load {
            Load::Point { a, p } => Load::Point { a, p: p * 2.0 },
            Load::Couple { a, m } => Load::Couple { a, m: m * 2.0 },
            Load::Distributed { a1, a2, w1, w2 } => Load::Distributed {
                a1,
                a2,
                w1: w1 * 2.0,
                w2: w2 * 2.0,
            },
        };
        let b = LoadedBeam::simple(6.0, core::slice::from_ref(&load)).unwrap();
        let d = LoadedBeam::simple(6.0, core::slice::from_ref(&doubled)).unwrap();
        assert_eq!(reactions(&d), reactions(&b).map(|v| v * 2.0));
        assert_eq!(responses(&d), responses(&b).map(|r| r.map(|v| v * 2.0)));
    }
}

// Given invalid inputs, when checked, then length precedes loads and x precedes stiffness.
#[test]
fn input_check_order() {
    let loads = [Load::Point {
        a: -1.0,
        p: f64::NAN,
    }];
    assert!(matches!(
        LoadedBeam::simple(0.0, &loads),
        Err(Error::InvalidInput { name: "length", .. })
    ));
    assert!(matches!(
        LoadedBeam::simple(6.0, &loads),
        Err(Error::InvalidInput { name: "loads", .. })
    ));
    let beam = LoadedBeam::simple(6.0, &[]).unwrap();
    for (x, e, i, name) in [
        (7.0, 0.0, 0.0, "x"),
        (0.0, 0.0, 0.0, "e"),
        (0.0, 1.0, 0.0, "i"),
    ] {
        assert!(matches!(beam.at(x, e, i),
            Err(Error::InvalidInput { name: got, .. }) if got == name));
    }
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

// Given valid point fixtures, when replayed as a beam, then counts and oracle errors agree.
#[test]
fn fixture_beam_report_accepts_valid_point_rows() {
    let r =
        common::replay_beam::<f64, _, _>("simple_point", |c| SimplePoint::new(c[0], c[1], c[2]));
    assert_eq!(r.counts(), [(9, 9), (23, 0), (318, 9)]);
    assert!(r.max_o_err().is_finite());
}

// Given valid extreme fixtures, when replayed, then value and error row counts agree.
#[test]
fn fixture_extremes_accepts_valid_point_rows() {
    let r = common::replay_extremes::<f64, _, _, _>(
        "simple_point",
        |c| SimplePoint::new(c[0], c[1], c[2]),
        ricemath_beams::ClosedFormExtremes::extremes,
    );
    assert_eq!((r.rows, r.errors), (25, 2));
    assert!(r.max_o_err.is_finite());
}
