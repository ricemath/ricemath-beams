//! Number forms preserve input precision and report conversion errors at the C boundary.
use core::ptr;
use ricemath_beams_capi::*;

#[test]
fn rounded_ratio_rejects_an_integer_that_double_cannot_hold() {
    let mut out = 17.0;
    // SAFETY: out is writable and separate; null detail is allowed.
    let code = unsafe {
        rm_beams_influence_reaction_a_ratio(
            RmRatio {
                num: 9_007_199_254_740_993,
                den: 1,
            },
            RmRatio { num: 2, den: 1 },
            &raw mut out,
            ptr::null_mut(),
        )
    };
    assert_eq!(rm_beams_error_kind(code), RM_BEAMS_INVALID_INPUT);
    assert_eq!(out.to_bits(), 17.0_f64.to_bits());
}
