//! `search_extremes` against the rows `extremes` of the two seed beams, and the route P checks.

mod common;

use ricemath_beams::search::search_extremes;
use ricemath_beams::{Beam, Error, Extremes, Reactions, Response, SimplePoint, SimpleUniform};

/// Route P (property check on f64): the bound is `|lhs - rhs| <= k_p * scale` with `k_p = K_P`, the
/// relative multiplier of the scale (about 4500 eps for f64). `scale` is stated at each use.
const K_P: f64 = 1e-12;

#[test]
fn simple_point_f64() {
    let x = common::replay_extremes::<f64, _, _, _>(
        "simple_point",
        |c| SimplePoint::new(c[0], c[1], c[2]),
        |b, e, i| search_extremes(b, e, i, &[]),
    );
    assert_eq!((x.rows, x.errors), (25, 2));
}

#[test]
fn simple_point_f32() {
    let x = common::replay_extremes::<f32, _, _, _>(
        "simple_point",
        |c| SimplePoint::new(c[0], c[1], c[2]),
        |b, e, i| search_extremes(b, e, i, &[]),
    );
    assert_eq!((x.rows, x.errors), (25, 2));
}

#[test]
fn simple_uniform_f64() {
    let x = common::replay_extremes::<f64, _, _, _>(
        "simple_uniform",
        |c| SimpleUniform::new(c[0], c[1]),
        |b, e, i| search_extremes(b, e, i, &[]),
    );
    assert_eq!((x.rows, x.errors), (14, 2));
}

#[test]
fn simple_uniform_f32() {
    let x = common::replay_extremes::<f32, _, _, _>(
        "simple_uniform",
        |c| SimpleUniform::new(c[0], c[1]),
        |b, e, i| search_extremes(b, e, i, &[]),
    );
    assert_eq!((x.rows, x.errors), (14, 2));
}

/// Route P: a point load and its mirror give mirror deflection positions and equal values.
#[test]
fn mirror_deflection() {
    for a in [1.0_f64, 2.5, 4.0] {
        let left =
            search_extremes(&SimplePoint::new(10.0, a, 3.0).unwrap(), 1.0, 1.0, &[]).unwrap();
        let right = search_extremes(
            &SimplePoint::new(10.0, 10.0 - a, 3.0).unwrap(),
            1.0,
            1.0,
            &[],
        )
        .unwrap();
        assert!(
            (left.deflection.x + right.deflection.x - 10.0).abs() <= K_P * 10.0, // route P, scale = span 10 m
            "a = {a}"
        );
        let scale = left.deflection.value.abs();
        assert!(
            (left.deflection.value - right.deflection.value).abs() <= K_P * scale, // route P, k_p = K_P, scale = |deflection|
            "a = {a}"
        );
    }
}

/// `e`, `i` and a couple position that is not inside the beam.
#[test]
fn rejects_bad_inputs() {
    let beam = SimplePoint::new(10.0_f64, 4.0, 3.0).unwrap();
    assert!(matches!(
        search_extremes(&beam, 0.0, 1.0, &[]),
        Err(Error::InvalidInput { name: "e", .. })
    ));
    assert!(matches!(
        search_extremes(&beam, 1.0, f64::NAN, &[]),
        Err(Error::InvalidInput { name: "i", .. })
    ));
    for c in [f64::NAN, -0.5, 10.5] {
        assert!(
            matches!(
                search_extremes(&beam, 1.0, 1.0, &[c]),
                Err(Error::InvalidInput {
                    name: "couples",
                    ..
                })
            ),
            "couple {c}"
        );
    }
}

/// Moment `x` left of 2.5 and `x - 2` at and right of 2.5. Shear is 1 everywhere, so the
/// search never bisects: only panel ends and the couple sides are candidates.
struct JumpBeam;

impl Beam<f64> for JumpBeam {
    fn length(&self) -> f64 {
        4.0
    }

    fn reactions(&self) -> Result<Reactions<f64>, Error> {
        Ok(Reactions {
            force_a: 0.0,
            force_b: 0.0,
            moment_a: 0.0,
            moment_b: 0.0,
        })
    }

    fn at(&self, x: f64, _e: f64, _i: f64) -> Result<Response<f64>, Error> {
        let moment = if x < 2.5 { x } else { x - 2.0 };
        Ok(Response {
            shear: 1.0,
            moment,
            slope: 0.0,
            deflection: 0.0,
        })
    }
}

#[test]
fn couples_reach_the_left_of_the_jump() {
    let beam = JumpBeam;
    let with: Extremes<f64> = search_extremes(&beam, 1.0, 1.0, &[2.5]).unwrap();
    assert!((with.moment.value - 2.5).abs() <= K_P * 2.5); // route P, k_p = K_P, scale = 2.5
    assert!(with.moment.x < 2.5);
    // Without the couple the left limit is missed. The moment at x = 4 is 2, but the panel
    // end 4 * 39/64 = 2.4375 lies on the left of the jump and is larger, so that end wins.
    assert_eq!(beam.at(4.0, 1.0, 1.0).unwrap().moment, 2.0);
    let bare = search_extremes(&beam, 1.0, 1.0, &[]).unwrap();
    assert_eq!(bare.moment.value, 4.0 * 39.0 / 64.0);
    assert_eq!(bare.moment.x, bare.moment.value);
    assert!(bare.moment.value < 2.5);
}

struct FailingBeam;

impl Beam<f64> for FailingBeam {
    fn length(&self) -> f64 {
        4.0
    }

    fn reactions(&self) -> Result<Reactions<f64>, Error> {
        Ok(Reactions {
            force_a: 0.0,
            force_b: 0.0,
            moment_a: 0.0,
            moment_b: 0.0,
        })
    }

    fn at(&self, _x: f64, _e: f64, _i: f64) -> Result<Response<f64>, Error> {
        Err(Error::NoValue {
            reason: "at failed",
        })
    }
}

#[test]
fn returns_the_error_of_at() {
    assert_eq!(
        search_extremes(&FailingBeam, 1.0, 1.0, &[]).unwrap_err(),
        Error::NoValue {
            reason: "at failed",
        }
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

// Given valid point fixtures, when replayed as a beam, then counts and oracle errors agree.
#[test]
fn fixture_beam_report_accepts_valid_point_rows() {
    let r =
        common::replay_beam::<f64, _, _>("simple_point", |c| SimplePoint::new(c[0], c[1], c[2]));
    assert_eq!(r.counts(), [(9, 9), (23, 0), (318, 9)]);
    assert!(r.max_o_err().is_finite());
}
