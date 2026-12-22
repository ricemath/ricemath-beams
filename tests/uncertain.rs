//! Exact uncertainty propagation, validation, and seam regression tests.
use ricemath_beams::uncertain::{Measured, UncertainError};
use ricemath_beams::influence::{influence_reaction_a_u, influence_reaction_a_propagate};

#[test]
fn measured_checks_standard_deviations() {
    for bad in [-1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(matches!(Measured::new(1.0, bad), Err(UncertainError::InvalidInput { name: "std_dev", .. })));
    }
    assert_eq!(Measured::exact(3.0).std_dev, 0.0);
}

#[test]
fn reaction_gradient_and_bits() {
    let got = influence_reaction_a_propagate([4.0_f64, 1.0], [0.1, 0.2], None).unwrap();
    assert_eq!(got.gradient, [0.0625, -0.25]);
    assert_eq!(got.value.to_bits(), ricemath_beams::influence_reaction_a(4.0_f64, 1.0).unwrap().to_bits());
    assert!((got.std_dev - libm::sqrt(0.00625_f64 * 0.00625 + 0.05 * 0.05)).abs() < 1e-15);
    let exact = influence_reaction_a_u(Measured::exact(4.0_f64), Measured::exact(1.0)).unwrap();
    assert_eq!(exact.std_dev, 0.0);
}
