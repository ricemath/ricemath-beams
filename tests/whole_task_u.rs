//! `beam_check_u`: value bit for bit the plain result; standard deviations against the analytic derivative.

use ricemath_beams::uncertain::Measured;
use ricemath_beams::whole_task::{BeamCase, beam_check, beam_check_u};

fn m(v: f64, s: f64) -> Measured<f64> {
    Measured::new(v, s).unwrap()
}

#[test]
fn values_are_the_plain_results_bit_for_bit() {
    let cases: [(BeamCase<f64>, BeamCase<Measured<f64>>); 5] = [
        (
            BeamCase::SimplePoint { a: 2.0, p: 500.0 },
            BeamCase::SimplePoint {
                a: m(2.0, 0.01),
                p: m(500.0, 5.0),
            },
        ),
        (
            BeamCase::SimpleUniform { w: 900.0 },
            BeamCase::SimpleUniform { w: m(900.0, 9.0) },
        ),
        (
            BeamCase::CantileverPoint { a: 3.0, p: 500.0 },
            BeamCase::CantileverPoint {
                a: m(3.0, 0.01),
                p: m(500.0, 5.0),
            },
        ),
        (
            BeamCase::CantileverUniform { w: 900.0 },
            BeamCase::CantileverUniform { w: m(900.0, 9.0) },
        ),
        (
            BeamCase::FixedUniform { w: 900.0 },
            BeamCase::FixedUniform { w: m(900.0, 9.0) },
        ),
    ];
    for (plain_case, measured_case) in cases {
        let plain = beam_check(6.0, plain_case, 210e9, 8.356e-5, 0.15).unwrap();
        let u = beam_check_u(
            m(6.0, 0.0),
            measured_case,
            m(210e9, 0.0),
            m(8.356e-5, 0.0),
            m(0.15, 0.0),
        )
        .unwrap();
        assert_eq!(u.force_a.value.to_bits(), plain.reactions.force_a.to_bits());
        assert_eq!(u.stress.value.to_bits(), plain.stress.to_bits());
        assert_eq!(
            u.deflection.value.to_bits(),
            plain.extremes.deflection.value.to_bits()
        );
    }
}

#[test]
fn cantilever_uniform_matches_the_analytic_derivative() {
    // moment at the fixed end = -w l^2 / 2, stress = |moment| c / i.
    let (l, w, c, i) = (3.0_f64, 900.0_f64, 0.1_f64, 8.0e-5_f64);
    let u = beam_check_u(
        m(l, 0.01),
        BeamCase::CantileverUniform { w: m(w, 9.0) },
        m(210e9, 0.0),
        m(i, 1.0e-6),
        m(c, 0.001),
    )
    .unwrap();
    let stress = w * l * l / 2.0 * c / i;
    let parts = [
        w * l * c / i * 0.01,
        l * l / 2.0 * c / i * 9.0,
        w * l * l / 2.0 / i * 0.001,
        stress / i * 1.0e-6,
    ];
    let expect = parts.iter().fold(0.0_f64, |a, p| a.hypot(*p));
    assert!(
        (u.stress.std_dev / expect - 1.0).abs() < 1e-6,
        "{} {}",
        u.stress.std_dev,
        expect
    );
    assert!((u.stress.value / stress - 1.0).abs() < 1e-12);
}

#[test]
fn an_invalid_nominal_input_is_an_error() {
    assert!(
        beam_check_u(
            m(-1.0, 0.0),
            BeamCase::SimpleUniform { w: m(1.0, 0.0) },
            m(1.0, 0.0),
            m(1.0, 0.0),
            m(1.0, 0.0)
        )
        .is_err()
    );
}
