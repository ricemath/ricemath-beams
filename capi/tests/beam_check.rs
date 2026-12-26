//! The C function `rm_beams_beam_check` gives the same bits as the Rust `beam_check`.
use core::ptr;
use ricemath_beams::whole_task::{BeamCase, beam_check};
use ricemath_beams_capi::*;

const E_STEEL: f64 = 210e9;
const I_STEEL: f64 = 8.356e-5;

fn call(c: (f64, i32, f64, f64, f64, f64, f64)) -> (i32, RmBeamsBeamCheck, RmBeamsErrorDetail) {
    let mut out = RmBeamsBeamCheck::default();
    let mut d = fault_of(&ricemath_beams::Error::NoValue { reason: "old" }, &[]).detail();
    // SAFETY: out and detail are live, separate and writable.
    let s =
        unsafe { rm_beams_beam_check(c.0, c.1, c.2, c.3, c.4, c.5, c.6, &raw mut out, &raw mut d) };
    (s, out, d)
}

fn close(got: f64, want: f64) {
    assert!(((got - want) / want).abs() < 1e-9, "{got} vs {want}");
}

// Given the simple span example, when C calls it, then the fields match the task values and the Rust bits.
#[test]
fn simple_uniform_example_and_bits() {
    let (s, o, d) = call((
        6.0,
        RM_BEAMS_CASE_SIMPLE_UNIFORM,
        0.0,
        10000.0,
        E_STEEL,
        I_STEEL,
        0.15,
    ));
    assert_eq!((s, d.code), (0, 0));
    let r = beam_check(
        6.0,
        BeamCase::SimpleUniform { w: 10000.0 },
        E_STEEL,
        I_STEEL,
        0.15,
    )
    .unwrap();
    assert_eq!(o.force_a.to_bits(), r.reactions.force_a.to_bits());
    assert_eq!(o.moment_value.to_bits(), r.extremes.moment.value.to_bits());
    assert_eq!(
        o.deflection_value.to_bits(),
        r.extremes.deflection.value.to_bits()
    );
    assert_eq!(o.stress.to_bits(), r.stress.to_bits());
    assert_eq!(o.span_ratio.to_bits(), r.span_ratio.unwrap().to_bits());
    assert_eq!(o.has_span_ratio, 1);
    close(o.force_a, 30000.0);
    close(o.force_b, 30000.0);
    close(o.largest_shear, 30000.0);
    close(o.moment_value, 45000.0);
    close(o.moment_x, 3.0);
    close(o.deflection_value, -0.009_616_699_719_62);
    close(o.stress, 80_780_277.644_8);
    close(o.span_ratio, 623.914_666_667);
}

// Given the cantilever example, when C calls it, then the fields match the task values and the Rust bits.
#[test]
fn cantilever_point_example_and_bits() {
    let i = 0.1 * 0.2_f64.powi(3) / 12.0;
    let (s, o, _) = call((
        2.0,
        RM_BEAMS_CASE_CANTILEVER_POINT,
        2.0,
        5000.0,
        11e9,
        i,
        0.1,
    ));
    assert_eq!(s, 0);
    let r = beam_check(
        2.0,
        BeamCase::CantileverPoint { a: 2.0, p: 5000.0 },
        11e9,
        i,
        0.1,
    )
    .unwrap();
    assert_eq!(o.moment_a.to_bits(), r.reactions.moment_a.to_bits());
    assert_eq!(o.stress.to_bits(), r.stress.to_bits());
    close(o.force_a, 5000.0);
    close(o.moment_a, -10000.0);
    close(o.moment_value, -10000.0);
    close(o.deflection_value, -0.018_181_818_181_8);
    close(o.deflection_x, 2.0);
    close(o.stress, 15_000_000.0);
    close(o.span_ratio, 110.0);
}

// Given a zero load, when C calls it, then the span ratio is NaN and its flag is 0.
#[test]
fn absent_span_ratio() {
    let (s, o, _) = call((
        6.0,
        RM_BEAMS_CASE_SIMPLE_UNIFORM,
        0.0,
        0.0,
        E_STEEL,
        I_STEEL,
        0.15,
    ));
    assert_eq!(s, 0);
    assert_eq!(o.has_span_ratio, 0);
    assert!(o.span_ratio.is_nan());
}

// Given an invalid input, when C calls it, then the code names the argument and the output is unchanged.
#[test]
fn invalid_input_names_argument() {
    let cases = [
        (
            (f64::NAN, 1, 0.0, 1.0, E_STEEL, I_STEEL, 0.15),
            "length",
            257,
        ),
        ((6.0, 99, 0.0, 1.0, E_STEEL, I_STEEL, 0.15), "case", 513),
        (
            (6.0, 0, 1.0, f64::INFINITY, E_STEEL, I_STEEL, 0.15),
            "load",
            1025,
        ),
        ((6.0, 1, 0.0, 1.0, 0.0, I_STEEL, 0.15), "e", 1281),
        ((6.0, 1, 0.0, 1.0, E_STEEL, -1.0, 0.15), "i", 1537),
        (
            (6.0, 1, 0.0, 1.0, E_STEEL, I_STEEL, 0.0),
            "extreme_fibre",
            1793,
        ),
    ];
    for (c, name, code) in cases {
        let (s, o, d) = call(c);
        assert_eq!((s, d.code), (code, code), "{name}");
        let field: Vec<u8> = d
            .field
            .iter()
            .take_while(|b| **b != 0)
            .map(|b| b.to_ne_bytes()[0])
            .collect();
        assert_eq!(String::from_utf8(field).unwrap(), name);
        assert_eq!(o, RmBeamsBeamCheck::default());
    }
}

// Given a null out pointer, when C calls it, then the code is null_pointer for out.
#[test]
fn null_out_pointer() {
    let mut d = RmBeamsErrorDetail {
        ..fault_of(&ricemath_beams::Error::NoValue { reason: "old" }, &[]).detail()
    };
    // SAFETY: the null output is rejected unread; detail is live and writable.
    let s = unsafe {
        rm_beams_beam_check(
            6.0,
            1,
            0.0,
            1.0,
            E_STEEL,
            I_STEEL,
            0.15,
            ptr::null_mut(),
            &raw mut d,
        )
    };
    assert_eq!(s, 4 + 256 * 8);
    assert_eq!(d.code, s);
}
