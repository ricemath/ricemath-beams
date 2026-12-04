//! Tests that kill mutants of `couple_positions`, `span_ends_dyn` and `continuous_extremes_vec`.
use ricemath_beams::continuous::{continuous_extremes, continuous_span_ends};
use ricemath_beams::{Error, Load, SpanEnds, SpanLoad};
use ricemath_beams_capi::{
    RmBeamsExtremes, RmBeamsSpanLoad, couple_positions, rm_beams_continuous_extremes, span_ends_dyn,
};

fn span(length: f64) -> SpanLoad<f64> {
    SpanLoad {
        length,
        w: 2.0,
        p: 3.0,
        a: length / 2.0,
    }
}

const ZERO_ENDS: SpanEnds<f64> = SpanEnds {
    moment_left: 0.0,
    moment_right: 0.0,
    shear_left: 0.0,
    shear_right: 0.0,
};

#[test]
fn couple_positions_keeps_couples_in_load_order() {
    let loads = [
        Load::Point { a: 1.0, p: 5.0 },
        Load::Couple { a: 2.5, m: 1.0 },
        Load::Distributed {
            a1: 0.5,
            a2: 1.5,
            w1: 1.0,
            w2: 2.0,
        },
        Load::Couple { a: 0.75, m: -2.0 },
    ];
    assert_eq!(couple_positions(&loads), vec![2.5, 0.75]);
    assert_eq!(couple_positions::<f64>(&[]).len(), 0);
}

#[test]
fn span_ends_accepts_exactly_sixteen_spans() {
    let spans = [span(4.0); 16];
    let mut out = [ZERO_ENDS; 16];
    span_ends_dyn(&spans, &mut out).expect("16 spans are allowed");
    assert_eq!(out, continuous_span_ends(&spans).expect("core"));
}

#[test]
fn span_ends_limit_error_comes_before_length_check() {
    let spans = [span(4.0); 17];
    let mut out: [SpanEnds<f64>; 0] = [];
    let got = span_ends_dyn(&spans, &mut out);
    assert!(matches!(
        got,
        Err(Error::InvalidInput { name: "spans", .. })
    ));
}

#[test]
fn continuous_extremes_export_matches_core() {
    let spans = [span(4.0), span(5.0)];
    let c_spans: Vec<RmBeamsSpanLoad<f64>> = spans
        .iter()
        .map(|s| RmBeamsSpanLoad {
            length: s.length,
            w: s.w,
            p: s.p,
            a: s.a,
        })
        .collect();
    let mut out = [RmBeamsExtremes::<f64>::default(); 2];
    // SAFETY: c_spans has 2 readable records, out has room for 2 items, detail is null.
    let code = unsafe {
        rm_beams_continuous_extremes(
            c_spans.as_ptr(),
            2,
            200.0,
            3.0,
            out.as_mut_ptr(),
            core::ptr::null_mut(),
        )
    };
    assert_eq!(code, 0);
    let want = continuous_extremes(&spans, 200.0, 3.0).expect("core");
    for (got, want) in out.iter().zip(want.iter()) {
        assert_eq!(got.moment_value, want.moment.value);
        assert_eq!(got.moment_x, want.moment.x);
        assert_eq!(got.deflection_value, want.deflection.value);
        assert_eq!(got.deflection_x, want.deflection.x);
    }
}
