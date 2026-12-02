//! Both-overhang oracle replay and limiting-case, mirror and equilibrium properties.
mod common;
use ricemath_beams::{Beam, Error, Float, SimpleUniform, overhang::OverhangBothUniform};

fn result<T: Float>(c: &[T], call: &[T], what: &str) -> Result<Vec<T>, Error> {
    let b = OverhangBothUniform::new(c[0], c[1], c[2], c[3])?;
    match what {
        "new" => Ok(vec![]),
        "reactions" => {
            let r = b.reactions()?;
            Ok(vec![r.force_a, r.force_b, r.moment_a, r.moment_b])
        }
        "at" => {
            let r = b.at(call[0], call[1], call[2])?;
            Ok(vec![r.shear, r.moment, r.slope, r.deflection])
        }
        _ => panic!("unknown operation"),
    }
}
fn check<T: Float>(got: &[T], want: &[f64], scale: &[f64], k: f64) {
    assert_eq!(got.len(), want.len());
    for ((a, b), s) in got.iter().zip(want).zip(scale) {
        assert!(
            a.is_finite() && (a.to_f64() - b).abs() <= k * T::EPSILON.to_f64() * s,
            "got {a:?}, want {b}, scale {s}, k {k}"
        );
    }
}
// Given generated O/S data, when replayed, then values and error tags match in both types.
fn replay<T: Float>(text: &str) {
    // Keep the shared helper API type-checked without adding lint exceptions for this row.
    let _ = (
        common::loads::<T>,
        common::supports,
        common::train::<T>,
        common::spans::<T>,
    );
    let _ = (common::BeamReport::counts, common::BeamReport::max_o_err);
    let _ = common::replay_beam::<
        T,
        OverhangBothUniform<T>,
        fn(&[T]) -> Result<OverhangBothUniform<T>, Error>,
    >;
    let _ = common::replay_extremes::<
        T,
        OverhangBothUniform<T>,
        fn(&[T]) -> Result<OverhangBothUniform<T>, Error>,
        fn(&OverhangBothUniform<T>, T, T) -> Result<ricemath_beams::Extremes<T>, Error>,
    >;
    let mut counts = [0; 3];
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        let parse = |s: &str| -> Vec<f64> {
            s.split(',')
                .filter(|x| *x != "-")
                .map(|x| x.parse().unwrap())
                .collect()
        };
        let (c, a) = f[3].split_once(';').unwrap();
        let typed = |s| parse(s).into_iter().map(T::from_f64).collect::<Vec<_>>();
        let got = result(&typed(c), &typed(a), f[1]);
        counts[match f[1] {
            "new" => 0,
            "reactions" => 1,
            "at" => 2,
            _ => panic!(),
        }] += 1;
        if let Some(tag) = f[4].strip_prefix("err:") {
            assert_eq!(common::tag(&got.unwrap_err()), tag, "{line}");
        } else {
            check(
                &got.unwrap(),
                &parse(f[4]),
                &parse(f[5]),
                f[6].parse().unwrap(),
            );
        }
    }
    assert_eq!(counts, [4, 9, 12]);
    // Given existing right-overhang value rows, when left = 0, then their bounds hold.
    for what in ["reactions", "at"] {
        common::replay::<T, _>("overhang_uniform", what, |c, a| {
            result(&[T::ZERO, c[0], c[1], c[2]], a, what)
        });
    }
}
#[test]
fn oracle_f64() {
    replay::<f64>(include_str!("data/overhang_both_uniform.tsv"));
    properties::<f64>();
}
#[test]
fn oracle_f32() {
    replay::<f32>(include_str!("data/overhang_both_uniform_f32.tsv"));
    properties::<f32>();
}

// Given mirrored beams and zero overhangs, when sampled, then symmetry, equilibrium and limits hold.
fn properties<T: Float>() {
    let n = T::from_f64;
    for (a, b) in [(2.0, 1.0), (0.0, 0.0), (0.0, 2.0), (4.0, 4.0)] {
        let beam = OverhangBothUniform::new(n(a), n(6.0), n(b), n(3.0)).unwrap();
        let mirror = OverhangBothUniform::new(n(b), n(6.0), n(a), n(3.0)).unwrap();
        let r = beam.reactions().unwrap();
        let total = 3.0 * (a + 6.0 + b);
        let close = |x: T, y: f64| check(&[x], &[y], &[x.to_f64().abs() + y.abs()], 16.0);
        close(r.force_a + r.force_b, total);
        close(r.force_b * n(6.0), total * ((6.0 + b - a) / 2.0));
        for x in [a, a + 6.0] {
            assert_eq!(beam.at(n(x), n(2.0), n(4.0)).unwrap().deflection, T::ZERO);
        }
        for x in [0.0, 0.5, 3.0, 5.5, a + 6.0 + b] {
            let y = beam.at(n(x), n(2.0), n(4.0)).unwrap();
            let z = mirror.at(beam.length() - n(x), n(2.0), n(4.0)).unwrap();
            // S4 counts the support on the right, except at the beam right end.
            if n(x) != n(a) && n(x) != n(a + 6.0) {
                close(y.shear, -z.shear.to_f64());
            }
            close(y.moment, z.moment.to_f64());
            close(y.slope, -z.slope.to_f64());
            close(y.deflection, z.deflection.to_f64());
            if a == 0.0 && b == 0.0 {
                assert_eq!(
                    y,
                    SimpleUniform::new(n(6.0), n(3.0))
                        .unwrap()
                        .at(n(x), n(2.0), n(4.0))
                        .unwrap()
                );
            }
        }
    }
}
