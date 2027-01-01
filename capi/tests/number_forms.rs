//! Number forms preserve input precision and report conversion errors at the C boundary.
use core::ptr;
use ricemath_beams_capi::*;
macro_rules! ffi {
    ($call:expr) => {{
        // SAFETY: each test supplies valid separate buffers and valid counts.
        unsafe { $call }
    }};
}

#[test]
fn rounded_ratio_rejects_an_integer_that_double_cannot_hold() {
    let mut out = 17.0;
    // SAFETY: out is writable and separate; null detail is allowed.
    let code = ffi!(rm_beams_influence_reaction_a_ratio(
        RmRatio {
            num: 9_007_199_254_740_993,
            den: 1,
        },
        RmRatio { num: 2, den: 1 },
        &raw mut out,
        ptr::null_mut(),
    ));
    assert_eq!(rm_beams_error_kind(code), RM_BEAMS_INVALID_INPUT);
    assert_eq!(out.to_bits(), 17.0_f64.to_bits());
}

#[test]
fn index_forms_have_a_declaration_or_a_named_exclusion() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap();
    let index = std::fs::read_to_string(root.join("docs/number-forms.tsv")).unwrap();
    let header = std::fs::read_to_string(root.join("capi/include/ricemath_beams.h")).unwrap();
    let page = std::fs::read_to_string(root.join("docs/c-api.md")).unwrap();
    let mut checked = 0;
    for row in index.lines().skip(1) {
        let cells: Vec<_> = row.split('\t').collect();
        for (column, suffix) in [(3, "f32"), (5, "ratio"), (6, "i64")] {
            if cells[column] == "-" {
                continue;
            }
            let name = format!("rm_beams_{}_{suffix}(", cells[1]);
            assert!(
                header.contains(&name)
                    || page.lines().any(|line| {
                        line.starts_with(&format!("| `{}` |", cells[1]))
                            && line.contains(suffix)
                            && line.contains("work memory")
                    }),
                "{name} has no declaration or reason"
            );
            checked += 1;
        }
    }
    assert!(checked >= 27);
}

#[test]
fn ratios_are_normalized_and_integers_are_never_silently_rounded() {
    let r = |num, den| RmRatio { num, den };
    let mut out = 17.0_f64;
    // SAFETY: output and detail are separate writable records.

    for span in [r(8, 2), r(-8, -2)] {
        assert_eq!(
            ffi!(rm_beams_influence_reaction_a_ratio(
                span,
                r(1, 3),
                &raw mut out,
                ptr::null_mut()
            )),
            0
        );
        let want = ricemath_beams::influence_reaction_a(4.0_f64, 1.0 / 3.0).unwrap();
        assert_eq!(out.to_bits(), want.to_bits());
    }
    for span in [r(9_007_199_254_740_993, 1), r(-9_007_199_254_740_993, -1)] {
        assert_eq!(
            ffi!(rm_beams_influence_reaction_a_ratio(
                span,
                r(2, 1),
                &raw mut out,
                ptr::null_mut()
            )),
            257
        );
    }
    // MIN / -1 is a valid ratio whose normalized numerator exceeds i64.
    assert_eq!(
        ffi!(rm_beams_influence_reaction_a_ratio(
            r(i64::MIN, -1),
            r(0, 1),
            &raw mut out,
            ptr::null_mut()
        )),
        0
    );
    assert_eq!(out.to_bits(), 1.0_f64.to_bits());
    assert_eq!(
        ffi!(rm_beams_influence_reaction_a_i64(
            9_007_199_254_740_994,
            0,
            &raw mut out,
            ptr::null_mut()
        )),
        0
    );
    assert_eq!(out.to_bits(), 1.0_f64.to_bits());
}

#[test]
fn errors_name_the_argument_preserve_output_and_clear_detail_on_success() {
    let mut out = 17.0_f64;
    let mut detail = core::mem::MaybeUninit::<RmBeamsErrorDetail>::uninit();
    let valid = RmRatio { num: 4, den: 1 };
    let bad = RmRatio { num: 1, den: 0 };
    // SAFETY: output and detail are separate writable records, with detail initialized by finish.

    assert_eq!(
        ffi!(rm_beams_influence_reaction_a_ratio(
            valid,
            bad,
            &raw mut out,
            detail.as_mut_ptr()
        )),
        513
    );
    let failed = ffi!(detail.assume_init());
    assert_eq!(failed.code, 513);
    assert_eq!(failed.field[0], 108);
    assert_eq!(out.to_bits(), 17.0_f64.to_bits());
    assert_eq!(
        ffi!(rm_beams_influence_reaction_a_i64(
            4,
            2,
            &raw mut out,
            detail.as_mut_ptr()
        )),
        0
    );
    let cleared = ffi!(detail.assume_init());
    assert_eq!(cleared.code, 0);
    assert_eq!(cleared.set, 0);
    assert!(cleared.field.iter().all(|x| *x == 0));
    assert!(cleared.reason.iter().all(|x| *x == 0));
    assert_eq!(
        ffi!(rm_beams_influence_reaction_a_i64(
            4,
            2,
            ptr::null_mut(),
            detail.as_mut_ptr()
        )),
        772
    );
    assert_eq!(ffi!(detail.assume_init()).code, 772);
}

#[test]
fn f32_rejects_nonfinite_input_and_overflow_without_writing_output() {
    let mut out = 17.0_f32;
    // SAFETY: output is writable and null detail is allowed.

    let code = ffi!(rm_beams_influence_reaction_a_f32(
        f32::INFINITY,
        0.0,
        &raw mut out,
        ptr::null_mut()
    ));
    assert_eq!(rm_beams_error_kind(code), RM_BEAMS_INVALID_INPUT);
    let code = ffi!(rm_beams_influence_deflection_f32(
        f32::MAX,
        f32::MAX / 2.0,
        f32::MAX / 2.0,
        1.0,
        1.0,
        &raw mut out,
        ptr::null_mut(),
    ));
    assert_eq!(rm_beams_error_kind(code), RM_BEAMS_NO_VALUE);

    assert_eq!(out.to_bits(), 17.0_f32.to_bits());
}

#[test]
fn structured_f32_examples_match_the_core() {
    let axles = [10.0_f32, 10.0];
    let spacings = [2.0_f32];
    let mut out = RmBeamsMovingMoment {
        value: 0.0,
        section: 0.0,
        front: 0.0,
    };
    // SAFETY: input arrays remain readable and outputs are separate and writable.

    assert_eq!(
        ffi!(rm_beams_moving_max_moment_at_f32(
            30.0,
            15.0,
            axles.as_ptr(),
            2,
            spacings.as_ptr(),
            1,
            &raw mut out,
            ptr::null_mut()
        )),
        0
    );
    let want = ricemath_beams::moving_max_moment_at(30.0, 15.0, &axles, &spacings).unwrap();
    assert_eq!(out.value.to_bits(), want.value.to_bits());
    assert_eq!(
        ffi!(rm_beams_moving_max_moment_f32(
            30.0,
            axles.as_ptr(),
            2,
            spacings.as_ptr(),
            1,
            &raw mut out,
            ptr::null_mut()
        )),
        0
    );
    let want = ricemath_beams::moving_max_moment(30.0, &axles, &spacings).unwrap();
    assert_eq!(out.value.to_bits(), want.value.to_bits());
}
