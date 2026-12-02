use ricemath_beams::influence::{influence_deflection, influence_slope};

#[test]
fn unit_force_at_midspan() {
    assert!(influence_deflection(4.0_f64, 2.0, 2.0, 1.0, 1.0).unwrap() < 0.0);
    assert_eq!(influence_slope(4.0_f64, 2.0, 2.0, 1.0, 1.0), Ok(0.0));
}
