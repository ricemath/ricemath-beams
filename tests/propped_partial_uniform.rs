//! Partial uniform propped cantilever: oracle and property checks.
use ricemath_beams::{Beam, propped::ProppedPartialUniform};
#[test]
fn support_conditions() {
    let b = ProppedPartialUniform::new(8.0_f64, 2.0, 6.0, 3.0).unwrap();
    assert_eq!(b.at(0.0, 2.0, 4.0).unwrap().deflection, 0.0);
    assert_eq!(b.at(8.0, 2.0, 4.0).unwrap().deflection, 0.0);
}
