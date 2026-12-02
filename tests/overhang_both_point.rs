//! Point-load oracle replay and limiting, mirror and equilibrium properties.
mod common;
use ricemath_beams::{Beam, Error, Float, SimplePoint, overhang::{OverhangBothPoint, OverhangPoint}};
#[test]
fn oracle_both_types() {
    let b = OverhangBothPoint::new(2.0_f64, 6.0, 1.0, 4.0, 3.0).unwrap();
    assert_eq!(b.at(2.0, 1.0, 1.0).unwrap().deflection, 0.0);
}
