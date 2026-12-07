//! Support-pair fixture replay (routes O/S) and equilibrium constraints (route P).

mod common;

use ricemath_beams::superposition::LoadedBeam;
use ricemath_beams::{Beam, Error, Float, Load, Supports};

/// Route P (property check on f64): the bound is `|lhs - rhs| <= k_p * scale` with `k_p = K_P`, the
/// relative multiplier of the scale (about 4500 eps for f64). `scale` is stated at each use.
const K_P: f64 = 1e-12;

fn replay<T: Float>(at_rows: usize) {
    let r = common::replay::<T, _>("loaded_beam_supports", "new", |c, _| {
        let loads = common::loads(&c[2..]);
        LoadedBeam::new(c[1], common::supports(c[0].to_f64()), &loads).map(|_| Vec::new())
    });
    assert_eq!((r.rows, r.errors), (9, 9));
    let r = common::replay::<T, _>("loaded_beam_supports", "reactions", |c, _| {
        let loads = common::loads(&c[2..]);
        let r = LoadedBeam::new(c[1], common::supports(c[0].to_f64()), &loads)?.reactions()?;
        Ok(vec![r.force_a, r.force_b, r.moment_a, r.moment_b])
    });
    assert_eq!((r.rows, r.errors), (33, 0));
    let r = common::replay::<T, _>("loaded_beam_supports", "at", |c, a| {
        let loads = common::loads(&c[2..]);
        let r =
            LoadedBeam::new(c[1], common::supports(c[0].to_f64()), &loads)?.at(a[0], a[1], a[2])?;
        Ok(vec![r.shear, r.moment, r.slope, r.deflection])
    });
    assert_eq!((r.rows, r.errors), (at_rows, 4));
}

// Given generated support rows, when replayed, then oracle values and errors agree.
#[test]
fn supports_f64() {
    replay::<f64>(298);
}

#[test]
fn supports_f32() {
    replay::<f32>(281);
}

const XS: [f64; 5] = [0.0, 1.0, 2.5, 4.0, 6.0];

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

// Given mixed loads, when each support pair is used, then equilibrium and constraints hold.
#[test]
fn p_support_constraints() {
    let loads = mixed_loads();
    let total: f64 = loads
        .iter()
        .map(|load| match *load {
            Load::Point { p, .. } => p,
            Load::Couple { .. } => 0.0,
            Load::Distributed { a1, a2, w1, w2 } => (a2 - a1) * (w1 + w2) / 2.0,
        })
        .sum();
    for supports in [
        Supports::FixedFree,
        Supports::FixedFixed,
        Supports::FixedSimple,
    ] {
        let beam = LoadedBeam::new(6.0, supports, &loads).unwrap();
        let r = beam.reactions().unwrap();
        // route P, k_p = K_P, scale = total load
        assert!((r.force_a + r.force_b - total).abs() <= K_P * total.abs());
        let values = XS.map(|x| beam.at(x, 3.0, 0.5).unwrap());
        let slope_scale = values.iter().map(|r| r.slope.abs()).fold(0.0, f64::max);
        let deflection_scale = values
            .iter()
            .map(|r| r.deflection.abs())
            .fold(0.0, f64::max);
        // route P, k_p = K_P, scale = max |slope| and max |deflection| over the sample points
        assert!(values[0].slope.abs() <= K_P * slope_scale);
        assert!(values[0].deflection.abs() <= K_P * deflection_scale);
        match supports {
            Supports::FixedFree => {
                assert_eq!(r.force_b, 0.0);
                assert_eq!(r.moment_b, 0.0);
            }
            Supports::FixedFixed => {
                // route P, k_p = K_P, same scales as above
                assert!(values[4].slope.abs() <= K_P * slope_scale);
                assert!(values[4].deflection.abs() <= K_P * deflection_scale);
            }
            Supports::FixedSimple => {
                // route P, k_p = K_P, same deflection scale as above
                assert!(values[4].deflection.abs() <= K_P * deflection_scale);
                assert_eq!(r.moment_b, 0.0);
            }
            Supports::SimpleSimple => panic!("fixed-support test received simple supports"),
        }
    }
}

// Given simple supports, when constructed either way, then all results have identical bits.
#[test]
fn p_simple_constructor_equivalence() {
    let loads = mixed_loads();
    let a = LoadedBeam::new(6.0, Supports::SimpleSimple, &loads).unwrap();
    let b = LoadedBeam::simple(6.0, &loads).unwrap();
    let ra = a.reactions().unwrap();
    let rb = b.reactions().unwrap();
    assert_eq!(
        [ra.force_a, ra.force_b, ra.moment_a, ra.moment_b].map(f64::to_bits),
        [rb.force_a, rb.force_b, rb.moment_a, rb.moment_b].map(f64::to_bits)
    );
    for x in XS {
        let ra = a.at(x, 3.0, 0.5).unwrap();
        let rb = b.at(x, 3.0, 0.5).unwrap();
        assert_eq!(
            [ra.shear, ra.moment, ra.slope, ra.deflection].map(f64::to_bits),
            [rb.shear, rb.moment, rb.slope, rb.deflection].map(f64::to_bits)
        );
    }
}

// Given a centered point force on fixed ends, when solved, then end moments agree.
#[test]
fn p_fixed_fixed_symmetry() {
    let loads = [Load::Point { a: 3.0, p: 7.0 }];
    let r = LoadedBeam::new(6.0, Supports::FixedFixed, &loads)
        .unwrap()
        .reactions()
        .unwrap();
    assert!((r.moment_a - r.moment_b).abs() <= K_P * r.moment_a.abs()); // route P, k_p = K_P, scale = |moment_a|
}

// Given invalid length and loads, when constructed, then length is checked first.
#[test]
fn new_check_order() {
    let loads = [Load::Point {
        a: -1.0,
        p: f64::NAN,
    }];
    assert!(matches!(
        LoadedBeam::new(0.0, Supports::FixedFree, &loads),
        Err(Error::InvalidInput { name: "length", .. })
    ));
    assert!(matches!(
        LoadedBeam::new(6.0, Supports::FixedFree, &loads),
        Err(Error::InvalidInput { name: "loads", .. })
    ));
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
    let r = common::replay_beam::<f64, _, _>("simple_point", |c| {
        ricemath_beams::SimplePoint::new(c[0], c[1], c[2])
    });
    assert_eq!(r.counts(), [(9, 9), (23, 0), (318, 9)]);
    assert!(r.max_o_err().is_finite());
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
