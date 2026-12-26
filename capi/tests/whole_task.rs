//! The C exports of the whole beam check give the same bits as the Rust function.

use core::ptr;
use ricemath_beams::whole_task::{BeamCase, beam_check};
use ricemath_beams_capi::*;

macro_rules! precision {
    ($test:ident, $t:ty, $export:ident) => {
        #[test]
        fn $test() {
            let cases: [(i32, BeamCase<$t>, $t, $t); 3] = [
                (
                    RM_BEAMS_CASE_SIMPLE_UNIFORM,
                    BeamCase::SimpleUniform { w: 10000.0 },
                    0.0,
                    10000.0,
                ),
                (
                    RM_BEAMS_CASE_CANTILEVER_POINT,
                    BeamCase::CantileverPoint { a: 2.0, p: 5000.0 },
                    2.0,
                    5000.0,
                ),
                (
                    RM_BEAMS_CASE_PROPPED_POINT,
                    BeamCase::ProppedPoint { a: 2.5, p: 800.0 },
                    2.5,
                    800.0,
                ),
            ];
            for (code, case, a, load) in cases {
                let want = beam_check(6.0, case, 210e9, 8.356e-5, 0.15).unwrap();
                let mut out = RmBeamsBeamCheck::<$t>::default();
                let mut detail = RmBeamsErrorDetail {
                    code: 9,
                    set: 0,
                    expected: 0,
                    found: 0,
                    index: 0,
                    expected_value: 0.0,
                    found_value: 0.0,
                    field: [0; 32],
                    reason: [0; 128],
                };
                // SAFETY: all pointers are valid and separate.
                let status = unsafe {
                    $export(
                        6.0,
                        code,
                        a,
                        load,
                        210e9,
                        8.356e-5,
                        0.15,
                        &raw mut out,
                        &raw mut detail,
                    )
                };
                assert_eq!(status, 0);
                assert_eq!(detail.code, 0);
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
                ];
                let exp = [
                    want.reactions.force_a,
                    want.reactions.force_b,
                    want.reactions.moment_a,
                    want.reactions.moment_b,
                    want.largest_shear,
                    want.extremes.moment.value,
                    want.extremes.moment.x,
                    want.extremes.deflection.value,
                    want.extremes.deflection.x,
                    want.stress,
                ];
                for (g, w) in got.iter().zip(exp) {
                    assert_eq!(g.to_bits(), w.to_bits());
                }
                assert_eq!(out.has_span_ratio, i32::from(want.span_ratio.is_some()));
                assert_eq!(out.span_ratio.to_bits(), want.span_ratio.unwrap().to_bits());
            }
        }
    };
}
precision!(f64_bits, f64, rm_beams_beam_check);
precision!(f32_bits, f32, rm_beams_beam_check_f32);

#[test]
fn zero_deflection_has_no_span_ratio() {
    let mut out = RmBeamsBeamCheck::<f64>::default();
    // SAFETY: all pointers are valid; a null detail is allowed.
    let status = unsafe {
        rm_beams_beam_check(
            2.0,
            RM_BEAMS_CASE_SIMPLE_UNIFORM,
            0.0,
            0.0,
            1e9,
            1e-4,
            0.1,
            &raw mut out,
            ptr::null_mut(),
        )
    };
    assert_eq!(status, 0);
    assert_eq!(out.has_span_ratio, 0);
    assert!(out.span_ratio.is_nan());
}

#[test]
fn bad_inputs_name_the_argument() {
    let mut out = RmBeamsBeamCheck::<f64>::default();
    let bad = [f64::NAN, f64::INFINITY, -1.0, 0.0];
    for x in bad {
        // SAFETY: all pointers are valid; a null detail is allowed.
        let status = unsafe {
            rm_beams_beam_check(
                x,
                RM_BEAMS_CASE_FIXED_UNIFORM,
                0.0,
                1.0,
                1.0,
                1.0,
                1.0,
                &raw mut out,
                ptr::null_mut(),
            )
        };
        assert_eq!(status, RM_BEAMS_INVALID_INPUT + 256);
        // SAFETY: as above.
        let status = unsafe {
            rm_beams_beam_check(
                1.0,
                RM_BEAMS_CASE_FIXED_UNIFORM,
                0.0,
                1.0,
                1.0,
                1.0,
                x,
                &raw mut out,
                ptr::null_mut(),
            )
        };
        assert_eq!(status, RM_BEAMS_INVALID_INPUT + 256 * 7);
    }
    // SAFETY: a null output is refused with its position.
    let status = unsafe {
        rm_beams_beam_check(
            1.0,
            0,
            0.5,
            1.0,
            1.0,
            1.0,
            1.0,
            ptr::null_mut(),
            ptr::null_mut(),
        )
    };
    assert_eq!(status, RM_BEAMS_NULL_POINTER + 256 * 8);
}
