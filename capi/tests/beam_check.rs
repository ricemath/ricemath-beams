//! The C export of the whole-beam check gives the numbers of the Rust function, bit for bit.

use core::ptr;
use ricemath_beams::whole_task::{BeamCase, beam_check};
use ricemath_beams_capi::*;

fn near(got: f64, want: f64) {
    assert!((got / want - 1.0).abs() < 1e-9, "{got} against {want}");
}

#[test]
fn worked_examples() {
    let mut out = RmBeamsBeamCheck::<f64>::default();
    // SAFETY: out is one writable record; detail is null.
    let code = unsafe {
        rm_beams_beam_check(
            6.0,
            RM_BEAMS_CASE_SIMPLE_UNIFORM,
            0.0,
            10000.0,
            210e9,
            8.356e-5,
            0.15,
            &raw mut out,
            ptr::null_mut(),
        )
    };
    assert_eq!(code, RM_BEAMS_OK);
    near(out.force_a, 30000.0);
    near(out.force_b, 30000.0);
    near(out.largest_shear, 30000.0);
    near(out.moment_value, 45000.0);
    near(out.moment_x, 3.0);
    near(out.deflection_value, -0.009_616_699_719_62);
    near(out.deflection_x, 3.0);
    near(out.stress, 80_780_277.644_8);
    near(out.span_ratio, 623.914_666_667);
    assert_eq!(out.has_span_ratio, 1);

    let i = 0.1 * 0.2_f64.powi(3) / 12.0;
    // SAFETY: as above.
    let code = unsafe {
        rm_beams_beam_check(
            2.0,
            RM_BEAMS_CASE_CANTILEVER_POINT,
            2.0,
            5000.0,
            11e9,
            i,
            0.1,
            &raw mut out,
            ptr::null_mut(),
        )
    };
    assert_eq!(code, RM_BEAMS_OK);
    near(out.force_a, 5000.0);
    near(out.moment_a, -10000.0);
    near(out.moment_value, -10000.0);
    assert_eq!(out.moment_x, 0.0);
    near(out.deflection_value, -0.018_181_818_181_8);
    near(out.deflection_x, 2.0);
    near(out.stress, 15_000_000.0);
    near(out.span_ratio, 110.0);
}

macro_rules! same_bits {
    ($name:ident, $t:ty, $f:ident) => {
        #[test]
        fn $name() {
            let cases: [(i32, BeamCase<$t>); 8] = [
                (0, BeamCase::SimplePoint { a: 1.5, p: 7.0 }),
                (1, BeamCase::SimpleUniform { w: 7.0 }),
                (2, BeamCase::CantileverPoint { a: 1.5, p: 7.0 }),
                (3, BeamCase::CantileverUniform { w: 7.0 }),
                (4, BeamCase::FixedPoint { a: 1.5, p: 7.0 }),
                (5, BeamCase::FixedUniform { w: 7.0 }),
                (6, BeamCase::ProppedPoint { a: 1.5, p: 7.0 }),
                (7, BeamCase::ProppedUniform { w: 7.0 }),
            ];
            for (kind, case) in cases {
                let want = beam_check::<$t>(4.0, case, 2.0, 3.0, 0.5).unwrap();
                let mut out = RmBeamsBeamCheck::<$t>::default();
                // SAFETY: out is one writable record; detail is null.
                let code = unsafe {
                    $f(
                        4.0,
                        kind,
                        1.5,
                        7.0,
                        2.0,
                        3.0,
                        0.5,
                        &raw mut out,
                        ptr::null_mut(),
                    )
                };
                assert_eq!(code, RM_BEAMS_OK);
                let got = [
                    out.force_a,
                    out.force_b,
                    out.moment_a,
                    out.moment_b,
                    out.largest_shear,
                    out.moment_value,
                    out.moment_x,
                    out.deflection_value,
                    out.deflection_x,
                    out.stress,
                    out.span_ratio,
                ];
                let r = want.reactions;
                let expect = [
                    r.force_a,
                    r.force_b,
                    r.moment_a,
                    r.moment_b,
                    want.largest_shear,
                    want.extremes.moment.value,
                    want.extremes.moment.x,
                    want.extremes.deflection.value,
                    want.extremes.deflection.x,
                    want.stress,
                    want.span_ratio.unwrap(),
                ];
                for (g, w) in got.iter().zip(expect) {
                    assert_eq!(g.to_bits(), w.to_bits());
                }
                assert_eq!(out.has_span_ratio, 1);
            }
        }
    };
}
same_bits!(bits_f64, f64, rm_beams_beam_check);
same_bits!(bits_f32, f32, rm_beams_beam_check_f32);

#[test]
fn absent_span_ratio_is_nan_with_flag_zero() {
    // A cantilever with a load of 0 does not bend.
    let mut out = RmBeamsBeamCheck::<f64>::default();
    // SAFETY: out is one writable record; detail is null.
    let code = unsafe {
        rm_beams_beam_check(
            2.0,
            RM_BEAMS_CASE_CANTILEVER_UNIFORM,
            0.0,
            0.0,
            2.0,
            3.0,
            0.5,
            &raw mut out,
            ptr::null_mut(),
        )
    };
    if code == RM_BEAMS_OK {
        assert_eq!(out.has_span_ratio, 0);
        assert!(out.span_ratio.is_nan());
    } else {
        assert_eq!(rm_beams_error_kind(code), RM_BEAMS_INVALID_INPUT);
    }
}

fn field(d: &RmBeamsErrorDetail) -> String {
    let bytes: Vec<u8> = d
        .field
        .iter()
        .take_while(|c| **c != 0)
        .map(|c| c.to_ne_bytes()[0])
        .collect();
    String::from_utf8_lossy(&bytes).into_owned()
}

#[test]
fn invalid_inputs_name_the_argument() {
    // Each row: the changed argument as (length, case, a, load, e, i, extreme_fibre), its name, its position.
    type Args = (f64, i32, f64, f64, f64, f64, f64);
    let ok: Args = (6.0, 1, 0.0, 10000.0, 210e9, 8.356e-5, 0.15);
    let bad: [(Args, &str, i32); 6] = [
        ((f64::NAN, ok.1, ok.2, ok.3, ok.4, ok.5, ok.6), "length", 1),
        ((ok.0, 99, ok.2, ok.3, ok.4, ok.5, ok.6), "case", 2),
        (
            (ok.0, ok.1, ok.2, f64::INFINITY, ok.4, ok.5, ok.6),
            "load",
            4,
        ),
        ((ok.0, ok.1, ok.2, ok.3, f64::NAN, ok.5, ok.6), "e", 5),
        ((ok.0, ok.1, ok.2, ok.3, ok.4, -1.0, ok.6), "i", 6),
        (
            (ok.0, ok.1, ok.2, ok.3, ok.4, ok.5, 0.0),
            "extreme_fibre",
            7,
        ),
    ];
    for ((l, k, a, w, e, i, f), name, position) in bad {
        let mut out = RmBeamsBeamCheck::<f64>::default();
        let mut d = RmBeamsErrorDetail {
            code: 0,
            set: 0,
            expected: 0,
            found: 0,
            index: 0,
            expected_value: 0.0,
            found_value: 0.0,
            field: [0; 32],
            reason: [0; 128],
        };
        // SAFETY: out and d are separate writable records.
        let code = unsafe { rm_beams_beam_check(l, k, a, w, e, i, f, &raw mut out, &raw mut d) };
        assert_eq!(rm_beams_error_kind(code), RM_BEAMS_INVALID_INPUT, "{name}");
        assert_eq!(field(&d), name);
        assert_eq!(code >> 8, position, "{name}");
        assert_eq!(d.code, code);
    }
}

#[test]
fn null_out_pointer_is_refused() {
    // SAFETY: the null output is the case under test; detail is null.
    let code = unsafe {
        rm_beams_beam_check(
            6.0,
            1,
            0.0,
            1.0,
            2.0,
            3.0,
            0.5,
            ptr::null_mut(),
            ptr::null_mut(),
        )
    };
    assert_eq!(rm_beams_error_kind(code), RM_BEAMS_NULL_POINTER);
}
