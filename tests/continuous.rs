//! Fixture replay and route P checks for continuous beams.

mod common;

use ricemath_beams::continuous::{continuous_at, continuous_span_ends};
use ricemath_beams::{Error, Float, SpanLoad};

/// Route P (property check on f64): the bound is `|lhs - rhs| <= k_p * scale` with `k_p = K_P`, the
/// relative multiplier of the scale (about 4500 eps for f64). `scale` is stated at each use.
const K_P: f64 = 1e-12;

fn ends_n<T: Float, const N: usize>(s: Vec<SpanLoad<T>>) -> Result<Vec<T>, Error> {
    let a: [SpanLoad<T>; N] = s.try_into().expect("N spans");
    Ok(continuous_span_ends(&a)?
        .iter()
        .flat_map(|r| [r.moment_left, r.moment_right, r.shear_left, r.shear_right])
        .collect())
}

fn ends<T: Float>(s: Vec<SpanLoad<T>>) -> Result<Vec<T>, Error> {
    match s.len() {
        0 => ends_n::<T, 0>(s),
        1 => ends_n::<T, 1>(s),
        2 => ends_n::<T, 2>(s),
        3 => ends_n::<T, 3>(s),
        4 => ends_n::<T, 4>(s),
        5 => ends_n::<T, 5>(s),
        n => panic!("unsupported span count {n}"),
    }
}

fn at_n<T: Float, const N: usize>(s: Vec<SpanLoad<T>>, rest: &[T]) -> Result<Vec<T>, Error> {
    let a: [SpanLoad<T>; N] = s.try_into().expect("N spans");
    let r = continuous_at(
        &a,
        common::size(rest[0].to_f64()),
        rest[1],
        rest[2],
        rest[3],
    )?;
    Ok(vec![r.shear, r.moment, r.slope, r.deflection])
}

fn at<T: Float>(s: Vec<SpanLoad<T>>, rest: &[T]) -> Result<Vec<T>, Error> {
    match s.len() {
        0 => at_n::<T, 0>(s, rest),
        1 => at_n::<T, 1>(s, rest),
        2 => at_n::<T, 2>(s, rest),
        3 => at_n::<T, 3>(s, rest),
        4 => at_n::<T, 4>(s, rest),
        5 => at_n::<T, 5>(s, rest),
        n => panic!("unsupported span count {n}"),
    }
}

// Given oracle and error rows, when replayed, then every field meets the shared checks.
fn replay_ends<T: Float>() {
    let r = common::replay::<T, _>("continuous_span_ends", "value", |c, _| {
        ends(common::spans(c).0)
    });
    assert_eq!((r.rows, r.errors), (12, 4));
}

fn replay_at<T: Float>() {
    let r = common::replay::<T, _>("continuous_at", "value", |c, _| {
        let (s, rest) = common::spans(c);
        at(s, &rest)
    });
    assert_eq!((r.rows, r.errors), (115, 5));
}

#[test]
fn continuous_span_ends_f64() {
    replay_ends::<f64>();
}
#[test]
fn continuous_span_ends_f32() {
    replay_ends::<f32>();
}
#[test]
fn continuous_at_f64() {
    replay_at::<f64>();
}
#[test]
fn continuous_at_f32() {
    replay_at::<f32>();
}

fn beam() -> [SpanLoad<f64>; 3] {
    [
        SpanLoad {
            length: 3.0,
            w: 2.0,
            p: 4.0,
            a: 1.0,
        },
        SpanLoad {
            length: 5.0,
            w: 1.0,
            p: 3.0,
            a: 4.0,
        },
        SpanLoad {
            length: 4.0,
            w: 3.0,
            p: 2.0,
            a: 2.5,
        },
    ]
}

// Given one span or two equal loaded spans, when solved, then known moments and shears agree.
#[test]
fn p_known_spans() {
    let s = SpanLoad {
        length: 5.0_f64,
        w: 2.0,
        p: 3.0,
        a: 2.0,
    };
    let r = continuous_span_ends(&[s]).unwrap()[0];
    assert_eq!(r.moment_left, 0.0);
    assert_eq!(r.moment_right, 0.0);
    let left = s.w * s.length / 2.0 + s.p * (s.length - s.a) / s.length;
    let right = -(s.w * s.length / 2.0 + s.p * s.a / s.length);
    assert!((r.shear_left - left).abs() <= 4.0 * f64::EPSILON * left.abs());
    assert!((r.shear_right - right).abs() <= 4.0 * f64::EPSILON * right.abs());
    let s = SpanLoad {
        length: 4.0_f64,
        w: 3.0,
        p: 0.0,
        a: 0.0,
    };
    let r = continuous_span_ends(&[s; 2]).unwrap();
    assert!((r[0].moment_right + 6.0).abs() <= K_P * 6.0); // route P, k_p = K_P, scale = 6 kN·m
}

// Given unequal loaded spans, when solved, then moments are shared and support forces balance.
#[test]
fn p_equilibrium() {
    let s = beam();
    let r = continuous_span_ends(&s).unwrap();
    let mut force = r[0].shear_left - r[2].shear_right;
    for q in 0..2 {
        assert_eq!(r[q].moment_right, r[q + 1].moment_left);
        force += r[q + 1].shear_left - r[q].shear_right;
    }
    let total: f64 = s.iter().map(|s| s.w * s.length + s.p).sum();
    assert!((force - total).abs() <= K_P * total); // route P, k_p = K_P, scale = total load
}

// Given unequal spans, when evaluated at supports, then deflections, slopes and moments agree.
#[test]
fn p_support_conditions() {
    let s = beam();
    let ends = continuous_span_ends(&s).unwrap();
    let responses: Vec<_> = s
        .iter()
        .enumerate()
        .map(|(q, span)| {
            [
                continuous_at(&s, q, 0.0, 3.0, 0.5).unwrap(),
                continuous_at(&s, q, span.length, 3.0, 0.5).unwrap(),
            ]
        })
        .collect();
    let mut scales = [0.0_f64; 3];
    for (q, span) in s.iter().enumerate() {
        for k in 0..=64 {
            let r = continuous_at(&s, q, span.length * f64::from(k) / 64.0, 3.0, 0.5).unwrap();
            for (scale, value) in scales.iter_mut().zip([r.moment, r.slope, r.deflection]) {
                *scale = scale.max(value.abs());
            }
        }
    }
    for q in 0..3 {
        for r in responses[q] {
            // route P, k_p = K_P, scale = max |deflection|
            assert!(r.deflection.abs() <= K_P * scales[2]);
        }
        // route P, k_p = K_P, scale = max |moment|
        assert!((responses[q][0].moment - ends[q].moment_left).abs() <= K_P * scales[0]);
        assert!((responses[q][1].moment - ends[q].moment_right).abs() <= K_P * scales[0]);
        if q < 2 {
            // route P, k_p = K_P, scale = max |slope|
            assert!((responses[q][1].slope - responses[q + 1][0].slope).abs() <= K_P * scales[1]);
        }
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

// Given point-beam fixtures, when replayed through both helpers, then coverage and error summaries agree.
#[test]
fn fixture_beam_reports_cover_all_rows() {
    let make = |c: &[f64]| ricemath_beams::SimplePoint::new(c[0], c[1], c[2]);
    let report = common::replay_beam("simple_point", make);
    let counts = report.counts();
    assert!(
        counts
            .iter()
            .all(|(rows, errors)| rows >= errors && *rows > 0)
    );
    assert_eq!(
        report.max_o_err(),
        report
            .new
            .max_o_err
            .max(report.reactions.max_o_err)
            .max(report.at.max_o_err)
    );
    let extremes = common::replay_extremes(
        "simple_point",
        make,
        ricemath_beams::ClosedFormExtremes::extremes,
    );
    assert!(extremes.rows > extremes.errors);
    assert!(extremes.max_o_err.is_finite());
    assert_eq!(extremes.values.len(), extremes.rows - extremes.errors);
}
