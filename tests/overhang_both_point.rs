//! Both-overhang oracle replay and limiting-case, mirror and equilibrium properties.
mod common;
use ricemath_beams::{
    Beam, Error, Float, SimplePoint,
    overhang::{OverhangBothPoint, OverhangPoint},
};
type B<T> = OverhangBothPoint<T>;
type Make<T> = fn(&[T]) -> Result<B<T>, Error>;
type Ext<T> = fn(&B<T>, T, T) -> Result<ricemath_beams::Extremes<T>, Error>;
fn result<T: Float>(c: &[T], call: &[T], what: &str) -> Result<Vec<T>, Error> {
    let b = OverhangBothPoint::new(c[0], c[1], c[2], c[3], c[4])?;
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
    let _ = (
        common::replay_beam::<T, B<T>, Make<T>>,
        common::replay_extremes::<T, B<T>, Make<T>, Ext<T>>,
    );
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
    assert_eq!(counts, [5, 9, 12]);
    // Given existing right-overhang value rows, when left = 0, then their bounds hold.
    for what in ["reactions", "at"] {
        common::replay::<T, _>("overhang_point", what, |c, a| {
            result(&[T::ZERO, c[0], c[1], c[0] + c[1], c[2]], a, what)
        });
    }
}
#[test]
fn oracle_both_types() {
    replay::<f64>(include_str!("data/overhang_both_point.tsv"));
    properties::<f64>();
    replay::<f32>(include_str!("data/overhang_both_point_f32.tsv"));
    properties::<f32>();
}
// Given point-load positions in every region, when sampled, then limits and equilibrium hold.
fn properties<T: Float>() {
    let n = T::from_f64;
    for (l, r) in [(2.0, 1.0), (0.0, 0.0), (0.0, 2.0), (4.0, 4.0)] {
        let length = l + 6.0 + r;
        for a in [0.0, l, l + 2.0, l + 6.0, length] {
            let beam = OverhangBothPoint::new(n(l), n(6.0), n(r), n(a), n(3.0)).unwrap();
            let mirror = OverhangBothPoint::new(n(r), n(6.0), n(l), n(length - a), n(3.0)).unwrap();
            let re = beam.reactions().unwrap();
            check(
                &[re.force_a + re.force_b, re.force_b * n(6.0)],
                &[3.0, 3.0 * (a - l)],
                &[30.0, 300.0],
                16.0,
            );
            for x in [l, l + 6.0] {
                assert_eq!(beam.at(n(x), n(2.0), n(4.0)).unwrap().deflection, T::ZERO);
            }
            for x in [0.0, 0.5, 3.0, 5.5, length] {
                let y = beam.at(n(x), n(2.0), n(4.0)).unwrap();
                let z = mirror.at(n(length - x), n(2.0), n(4.0)).unwrap();
                if n(x) != n(a) && n(x) != n(l) && n(x) != n(l + 6.0) {
                    check(&[y.shear], &[-z.shear.to_f64()], &[30.0], 16.0);
                }
                check(
                    &[y.moment, y.slope, y.deflection],
                    &[z.moment.to_f64(), -z.slope.to_f64(), z.deflection.to_f64()],
                    &[100.0, 100.0, 1000.0],
                    16.0,
                );
                let want = if l == 0.0 && r == 0.0 {
                    Some(
                        SimplePoint::new(n(6.0), n(a), n(3.0))
                            .unwrap()
                            .at(n(x), n(2.0), n(4.0))
                            .unwrap(),
                    )
                } else if l == 0.0 && n(a) == n(length) {
                    Some(
                        OverhangPoint::new(n(6.0), n(r), n(3.0))
                            .unwrap()
                            .at(n(x), n(2.0), n(4.0))
                            .unwrap(),
                    )
                } else {
                    None
                };
                if let Some(w) = want {
                    check(
                        &[y.shear, y.moment, y.slope, y.deflection],
                        &[
                            w.shear.to_f64(),
                            w.moment.to_f64(),
                            w.slope.to_f64(),
                            w.deflection.to_f64(),
                        ],
                        &[30.0, 100.0, 100.0, 1000.0],
                        16.0,
                    );
                }
            }
        }
    }
}
