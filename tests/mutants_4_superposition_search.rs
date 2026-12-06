//! Tests that kill mutants of `LoadedBeam::terms` (point and couple load terms).

use ricemath_beams::superposition::LoadedBeam;
use ricemath_beams::{Beam, Load};

// Simple beam, length 10, E = I = 1. Exact closed forms of textbook mechanics.
#[test]
fn point_load_deflection_beyond_the_load() {
    // P = 1 at a = 3; for x >= a: y = P a (L-x)(2Lx - x^2 - a^2) / (6 E I L).
    let loads = [Load::Point { a: 3.0_f64, p: 1.0 }];
    let beam = LoadedBeam::simple(10.0, &loads).unwrap();
    let r = beam.at(7.0, 1.0, 1.0).unwrap();
    let exact = 3.0 * 3.0 * (140.0 - 49.0 - 9.0) / 60.0;
    assert!((r.deflection.abs() - exact).abs() < 1e-9, "{}", r.deflection);
    // Moment-area slope check at the same point: u = 4, so u^2/2 differs from 1/2.
    let s = beam.at(7.0, 1.0, 1.0).unwrap().slope;
    let slope = 3.0 * (140.0 - 3.0 * 49.0 - 9.0) / 60.0 * -1.0;
    assert!((s.abs() - slope.abs()).abs() < 1e-9, "{s}");
}

#[test]
fn couple_deflection_beyond_the_couple() {
    // Couple 1 at mid span: |y(7.5)| = |y(2.5)| = M x (L^2/4 - x^2) / (6 E I L).
    let loads = [Load::Couple { a: 5.0_f64, m: 1.0 }];
    let beam = LoadedBeam::simple(10.0, &loads).unwrap();
    let r = beam.at(7.5, 1.0, 1.0).unwrap();
    let exact = 2.5 * (25.0 - 6.25) / 60.0;
    assert!((r.deflection.abs() - exact).abs() < 1e-9, "{}", r.deflection);
}
