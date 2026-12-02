//! Both-overhang oracle replay and limiting-case, mirror and equilibrium properties.
#[expect(dead_code, reason = "shared fixture helpers cover other beam families")]
mod common;
use ricemath_beams::{Beam, Error, Float, SimpleUniform, overhang::OverhangBothUniform};

fn result<T: Float>(c: &[T], call: &[T], what: &str) -> Result<Vec<T>, Error> {
    let b = OverhangBothUniform::new(c[0], c[1], c[2], c[3])?;
    match what {
        "new" => Ok(vec![]),
        "reactions" => { let r = b.reactions()?; Ok(vec![r.force_a, r.force_b, r.moment_a, r.moment_b]) }
        "at" => { let r = b.at(call[0], call[1], call[2])?; Ok(vec![r.shear, r.moment, r.slope, r.deflection]) }
        _ => panic!("unknown operation"),
    }
}
fn check<T: Float>(got: &[T], want: &[f64], scale: &[f64], k: f64) {
    assert_eq!(got.len(), want.len());
    for ((a, b), s) in got.iter().zip(want).zip(scale) {
        assert!(a.is_finite() && (a.to_f64() - b).abs() <= k * T::EPSILON.to_f64() * s,
            "got {a:?}, want {b}, scale {s}, k {k}");
    }
}
// Given generated O/S data, when replayed, then values and error tags match in both types.
fn replay<T: Float>(text: &str) {
    let mut counts = [0; 3];
    for line in text.lines().filter(|l| !l.starts_with(#)).skip(1) {
        let f: Vec<_> = line.split(t).collect();
        let parse = |s: &str| -> Vec<f64> { if s == "-" { vec![] } else { s.split(,).map(|x| x.parse().unwrap()).collect() } };
        let (c, a) = f[3].split_once(
