use ricemath_beams::{Beam, overhang::OverhangBothUniform};

#[test]
fn both_supports_have_zero_deflection() {
    let beam = OverhangBothUniform::new(2.0_f64, 6.0, 1.0, 3.0).unwrap();
    assert_eq!(beam.length(), 9.0);
    for x in [2.0, 8.0] {
        assert_eq!(beam.at(x, 2.0, 4.0).unwrap().deflection, 0.0);
    }
}
