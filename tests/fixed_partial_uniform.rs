//! Generated oracle replay and properties for partial loads on fixed spans.
use ricemath_beams::{Beam, fixed::FixedPartialUniform};

#[test]
fn fixed_ends() {
    let beam = FixedPartialUniform::new(8.0_f64, 2.0, 5.0, 3.0).unwrap();
    for x in [0.0, 8.0] {
        let r = beam.at(x, 2.0, 3.0).unwrap();
        assert_eq!(r.slope, 0.0);
        assert_eq!(r.deflection, 0.0);
    }
}
