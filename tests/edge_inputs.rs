//! Edge inputs: NaN, infinity, -0.0, the smallest and the largest numbers in each argument of each plain function,
//! and wrong lengths. The result is an error or a value without NaN, never a panic. The message names the function.

use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
use ricemath_beams::continuous::continuous_extremes;
use ricemath_beams::fixed::FixedPartialUniform;
use ricemath_beams::influence::{influence_deflection, influence_slope};
use ricemath_beams::overhang::{OverhangBothPoint, OverhangBothUniform};
use ricemath_beams::propped::ProppedPartialUniform;
use ricemath_beams::stiffness::{NodeSupport, StiffnessSpan, stiffness_at, stiffness_solve};
use ricemath_beams::whole_task::{BeamCase, beam_check};
use ricemath_beams::*;
use std::panic::catch_unwind;

// not here: new: the constructors are called in the sweeps of each type.
// not here: simple: LoadedBeam::simple is called in `loaded_beam`.
// not here: contains: a text search of a warning, no numbers.
// not here: length: returns the stored length, no calculation.
// not here: beam_check: called in `whole_task`.
// not here: error_kind: C helper, an error code to a number; no float input.
// not here: error_kind_name: C helper, an error code to a text; no float input.
// not here: kind_name: C helper, gives a text; no float input.
// not here: loaded_at: C name of LoadedBeam::at, called in `loaded_beam`.
// not here: loaded_extremes: C name of LoadedBeam::extremes, called in `loaded_beam`.
// not here: loaded_reactions: C name of LoadedBeam::reactions, called in `loaded_beam`.
// not here: note_text: C helper, gives a text; no float input.
// not here: status_name: C helper, gives a text; no float input.
// not here: version: C helper, gives a text; no float input.
// not here: batch_kernel: gives the name of the kernel, no numbers.

const SPECIAL: [f64; 12] = [
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    0.0,
    -0.0,
    5.0e-324,
    -5.0e-324,
    f64::MIN_POSITIVE,
    f64::MAX,
    f64::MIN,
    1.0,
    -1.0,
];

/// Runs the call; a panic gives the name of the function.
fn run<R: Debug, E: Debug>(name: &str, a: &[f64], call: impl FnOnce() -> Result<R, E>) {
    let result = catch_unwind(AssertUnwindSafe(call));
    let result = result.unwrap_or_else(|_| panic!("panic in {name}{a:?}"));
    if let Ok(value) = result {
        assert!(
            !a.iter().any(|x| x.is_nan()),
            "{name}{a:?}: NaN was accepted"
        );
        let text = format!("{value:?}");
        assert!(!text.contains("NaN"), "{name}{a:?} gave {text}");
    }
}

/// Puts each special value in each argument, alone and in two arguments at the same time.
fn sweep<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    call: impl Fn([f64; N]) -> Result<R, E>,
) {
    assert!(call(good).is_ok(), "{name}: the good input fails");
    for i in 0..N {
        for j in i..N {
            for x in SPECIAL {
                for y in SPECIAL {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    run(name, &a, || call(a));
                }
            }
        }
    }
}

macro_rules! sweeps {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(sweep(stringify!($name), [$($good),+], |[$($a),+]| $call);)+
    };
}

/// A beam type: the arguments of `new`, then `x`, `e` and `i` of the calls on the beam.
macro_rules! beams {
    ($($ty:ident($($a:ident = $good:expr),+);)+) => {
        $(sweep(stringify!($ty), [$($good),+, 1.0, 1.0e6, 2.0], |[$($a),+, x, e, i]| {
            let beam = $ty::new($($a),+)?;
            let reactions = beam.reactions()?;
            let at = beam.at(x, e, i)?;
            let found = search_extremes(&beam, e, i, &[x])?;
            Ok::<_, Error>((reactions, at, found))
        });)+
    };
}

#[test]
fn beam_types() {
    beams! {
        SimplePoint(span = 10.0, a = 4.0, p = 5.0);
        SimpleUniform(span = 10.0, w = 2.0);
        SimplePartialUniform(span = 10.0, a1 = 2.0, a2 = 6.0, w = 2.0);
        SimpleTriangular(span = 10.0, w = 2.0);
        SimpleCouple(span = 10.0, a = 4.0, m = 3.0);
        SimpleEndMoments(span = 10.0, ma = 1.0, mb = 2.0);
        CantileverPoint(length = 10.0, a = 4.0, p = 5.0);
        CantileverUniform(length = 10.0, w = 2.0);
        CantileverEndCouple(length = 10.0, m = 3.0);
        CantileverPartialUniform(length = 10.0, a1 = 2.0, a2 = 6.0, w = 2.0);
        CantileverTriangular(length = 10.0, w = 2.0);
        FixedPoint(span = 10.0, a = 4.0, p = 5.0);
        FixedUniform(span = 10.0, w = 2.0);
        FixedPartialUniform(span = 10.0, a1 = 2.0, a2 = 6.0, w = 2.0);
        ProppedPoint(span = 10.0, a = 4.0, p = 5.0);
        ProppedUniform(span = 10.0, w = 2.0);
        ProppedPartialUniform(span = 10.0, a1 = 2.0, a2 = 6.0, w = 2.0);
        OverhangPoint(span = 10.0, overhang = 2.0, p = 5.0);
        OverhangUniform(span = 10.0, overhang = 2.0, w = 2.0);
        OverhangBothUniform(left = 2.0, span = 10.0, right = 3.0, w = 2.0);
        OverhangBothPoint(left = 2.0, span = 10.0, right = 3.0, a = 4.0, p = 5.0);
    }
}

/// The types with closed-form extremes: the arguments of `new`, then `e` and `i`.
macro_rules! closed {
    ($($ty:ident($($a:ident = $good:expr),+);)+) => {
        $(sweep(stringify!($ty), [$($good),+, 1.0e6, 2.0], |[$($a),+, e, i]| {
            let beam = $ty::new($($a),+)?;
            ClosedFormExtremes::extremes(&beam, e, i)
        });)+
    };
}

#[test]
fn closed_form_extremes() {
    closed! {
        SimplePoint(span = 10.0, a = 4.0, p = 5.0);
        SimpleUniform(span = 10.0, w = 2.0);
        SimpleTriangular(span = 10.0, w = 2.0);
        CantileverPoint(length = 10.0, a = 4.0, p = 5.0);
        CantileverUniform(length = 10.0, w = 2.0);
        CantileverEndCouple(length = 10.0, m = 3.0);
        CantileverPartialUniform(length = 10.0, a1 = 2.0, a2 = 6.0, w = 2.0);
        CantileverTriangular(length = 10.0, w = 2.0);
        FixedPoint(span = 10.0, a = 4.0, p = 5.0);
        FixedUniform(span = 10.0, w = 2.0);
        ProppedUniform(span = 10.0, w = 2.0);
        OverhangPoint(span = 10.0, overhang = 2.0, p = 5.0);
    }
}

#[test]
fn influence_lines() {
    sweeps! {
        influence_reaction_a(span = 10.0, load_x = 4.0) => influence_reaction_a(span, load_x);
        influence_reaction_b(span = 10.0, load_x = 4.0) => influence_reaction_b(span, load_x);
        influence_shear(span = 10.0, section = 3.0, load_x = 4.0) => influence_shear(span, section, load_x);
        influence_moment(span = 10.0, section = 3.0, load_x = 4.0) => influence_moment(span, section, load_x);
        influence_deflection(span = 10.0, section = 3.0, load_x = 4.0, e = 1.0e6, i = 2.0) =>
            influence_deflection(span, section, load_x, e, i);
        influence_slope(span = 10.0, section = 3.0, load_x = 4.0, e = 1.0e6, i = 2.0) =>
            influence_slope(span, section, load_x, e, i);
    }
}

#[test]
fn batches() {
    sweeps! {
        influence_reaction_a_batch(span = 10.0, load_x = 4.0) => {
            let mut out = [Ok(0.0); 1];
            influence_reaction_a_batch(&[span], &[load_x], &mut out).map_err(|e| e.to_string())?;
            out[0].map_err(|e| e.to_string())
        };
        influence_reaction_b_batch(span = 10.0, load_x = 4.0) => {
            let mut out = [Ok(0.0); 1];
            influence_reaction_b_batch(&[span], &[load_x], &mut out).map_err(|e| e.to_string())?;
            out[0].map_err(|e| e.to_string())
        };
        influence_shear_batch(span = 10.0, section = 3.0, load_x = 4.0) => {
            let mut out = [Ok(0.0); 1];
            influence_shear_batch(&[span], &[section], &[load_x], &mut out).map_err(|e| e.to_string())?;
            out[0].map_err(|e| e.to_string())
        };
        influence_moment_batch(span = 10.0, section = 3.0, load_x = 4.0) => {
            let mut out = [Ok(0.0); 1];
            influence_moment_batch(&[span], &[section], &[load_x], &mut out).map_err(|e| e.to_string())?;
            out[0].map_err(|e| e.to_string())
        };
    }
}

#[test]
fn moving_loads() {
    sweeps! {
        moving_max_moment(span = 30.0, a = 10.0, b = 20.0, s = 2.0) =>
            moving_max_moment(span, &[a, b], &[s]);
        moving_max_moment_at(span = 30.0, section = 15.0, a = 10.0, b = 20.0, s = 2.0) =>
            moving_max_moment_at(span, section, &[a, b], &[s]);
    }
}

fn span(length: f64, w: f64, p: f64, a: f64) -> SpanLoad<f64> {
    SpanLoad { length, w, p, a }
}

#[test]
fn continuous_beams() {
    sweeps! {
        continuous_span_ends(l1 = 6.0, w = 2.0, p = 5.0, a = 2.0, l2 = 5.0) =>
            continuous_span_ends(&[span(l1, w, p, a), span(l2, w, 0.0, 0.0)]);
        continuous_at(l1 = 6.0, w = 2.0, p = 5.0, a = 2.0, x = 1.0, e = 1.0e6, i = 2.0) =>
            continuous_at(&[span(l1, w, p, a), span(5.0, w, 0.0, 0.0)], 0, x, e, i);
        continuous_extremes(l1 = 6.0, w = 2.0, p = 5.0, a = 2.0, e = 1.0e6, i = 2.0) =>
            continuous_extremes(&[span(l1, w, p, a), span(5.0, w, 0.0, 0.0)], e, i);
    }
}

#[test]
fn stiffness_method() {
    let supports = [NodeSupport::Pinned, NodeSupport::Pinned, NodeSupport::Fixed];
    sweeps! {
        stiffness_solve(l = 6.0, e = 1.0e6, i = 2.0, a = 2.0, p = 5.0) => {
            let loads = [Load::Point { a, p }];
            let spans = [
                StiffnessSpan { length: l, e, i, loads: &loads },
                StiffnessSpan { length: 5.0, e, i, loads: &[] },
            ];
            stiffness_solve(&spans, &supports)
        };
        stiffness_at(l = 6.0, e = 1.0e6, i = 2.0, a = 2.0, p = 5.0, x = 1.0) => {
            let loads = [Load::Point { a, p }];
            let spans = [
                StiffnessSpan { length: l, e, i, loads: &loads },
                StiffnessSpan { length: 5.0, e, i, loads: &[] },
            ];
            stiffness_at(&spans, &supports, 0, x)
        };
    }
}

#[test]
fn loaded_beam() {
    for supports in [
        Supports::SimpleSimple,
        Supports::FixedFree,
        Supports::FixedFixed,
        Supports::FixedSimple,
    ] {
        sweeps! {
            loaded_beam(l = 10.0, a = 4.0, p = 5.0, m = 3.0, a2 = 6.0, w = 2.0, x = 1.0, e = 1.0e6, i = 2.0) => {
                let loads = [
                    Load::Point { a, p },
                    Load::Couple { a, m },
                    Load::Distributed { a1: a, a2, w1: w, w2: w },
                ];
                let beam = LoadedBeam::new(l, supports, &loads)?;
                Ok::<_, Error>((beam.reactions()?, beam.at(x, e, i)?, search_extremes(&beam, e, i, &[])?))
            };
        }
    }
    sweeps! {
        loaded_beam_simple(l = 10.0, a = 4.0, p = 5.0) => {
            let loads = [Load::Point { a, p }];
            let beam = LoadedBeam::simple(l, &loads)?;
            beam.reactions()
        };
    }
}

#[test]
fn whole_task() {
    sweeps! {
        beam_check(l = 6.0, w = 2.0, e = 1.0e6, i = 2.0, f = 0.1) =>
            beam_check(l, BeamCase::SimpleUniform { w }, e, i, f);
        beam_check_point(l = 6.0, a = 2.0, p = 5.0, e = 1.0e6, i = 2.0, f = 0.1) =>
            beam_check(l, BeamCase::SimplePoint { a, p }, e, i, f);
    }
}

#[test]
fn empty_and_wrong_length_lists() {
    let mut out = [Ok(0.0_f64); 2];
    assert!(influence_reaction_a_batch(&[10.0; 3], &[1.0; 2], &mut out).is_err());
    assert!(influence_reaction_a_batch(&[10.0; 2], &[1.0; 2], &mut out[..1]).is_err());
    assert!(influence_shear_batch(&[10.0; 2], &[1.0; 1], &[1.0; 2], &mut out).is_err());
    let mut none: [Result<f64, Error>; 0] = [];
    run("batch_empty", &[], || {
        influence_reaction_a_batch::<f64>(&[], &[], &mut none)
    });
    run("moving_empty", &[], || moving_max_moment(10.0, &[], &[]));
    run("moving_spacings_short", &[], || {
        moving_max_moment(10.0, &[1.0, 2.0, 3.0], &[1.0])
    });
    run("moving_spacings_long", &[], || {
        moving_max_moment_at(10.0, 5.0, &[1.0], &[1.0, 2.0])
    });
    run("loaded_empty", &[], || {
        LoadedBeam::simple(10.0, &[]).and_then(|b| b.reactions())
    });
    let ok: Result<Extremes<f64>, Error> =
        search_extremes(&SimpleUniform::new(4.0, 1.0).unwrap(), 1.0, 1.0, &[]);
    assert!(ok.is_ok());
}
