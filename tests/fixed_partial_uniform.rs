//! Fixed partial uniform oracle replay and limiting-case, mirror and equilibrium properties.
mod common;
use ricemath_beams::{
    Beam, Error, Float,
    fixed::{FixedPartialUniform, FixedUniform},
};
type B<T> = FixedPartialUniform<T>;
type Make<T> = fn(&[T]) -> Result<B<T>, Error>;
type Ext<T> = fn(&B<T>, T, T) -> Result<ricemath_beams::Extremes<T>, Error>;
fn result<T: Float>(c: &[T], call: &[T], what: &str) -> Result<Vec<T>, Error> {
    let b = FixedPartialUniform::new(c[0], c[1], c[2], c[3])?;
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
    // Given full-span data, when the interval spans the beam, then existing bounds hold.
    for what in ["reactions", "at"] {
        common::replay::<T, _>("fixed_uniform", what, |c, a| {
            result(&[c[0], T::ZERO, c[0], c[1]], a, what)
        });
    }
}
#[test]
fn oracle_and_properties_both_types() {
    replay::<f64>(include_str!("data/fixed_partial_uniform.tsv"));
    properties::<f64>();
    replay::<f32>(include_str!("data/fixed_partial_uniform_f32.tsv"));
    properties::<f32>();
}
// Given partial loads, when split or mirrored, then linearity and fixed support conditions hold.
fn properties<T: Float>() {
    let n = T::from_f64;
    for (a, b, w) in [
        (2.0, 5.0, 3.0),
        (0.0, 8.0, -2.0),
        (0.0, 3.0, 0.0),
        (7.0, 8.0, 2.0),
    ] {
        let beam = FixedPartialUniform::new(n(8.0), n(a), n(b), n(w)).unwrap();
        let mirror = FixedPartialUniform::new(n(8.0), n(8.0 - b), n(8.0 - a), n(w)).unwrap();
        let c = (a + b) / 2.0;
        let left = FixedPartialUniform::new(n(8.0), n(a), n(c), n(w)).unwrap();
        let right = FixedPartialUniform::new(n(8.0), n(c), n(b), n(w)).unwrap();
        let r = beam.reactions().unwrap();
        let total = w * (b - a);
        let close = |x: T, y: f64, scale: f64| check(&[x], &[y], &[scale], 16.0);
        close(r.force_a + r.force_b, total, total.abs());
        close(
            r.moment_a + r.force_a * n(8.0) - r.moment_b,
            total * (8.0 - c),
            total.abs() * 16.0,
        );
        for x in [0.0, 8.0] {
            let y = beam.at(n(x), n(2.0), n(4.0)).unwrap();
            assert_eq!((y.slope, y.deflection), (T::ZERO, T::ZERO));
        }
        for x in [0.0, a, c, b, 8.0] {
            let call = [n(x), n(2.0), n(4.0)];
            let y = result(&[n(8.0), n(a), n(b), n(w)], &call, "at").unwrap();
            let z = mirror.at(n(8.0 - x), n(2.0), n(4.0)).unwrap();
            let u = left.at(call[0], call[1], call[2]).unwrap();
            let v = right.at(call[0], call[1], call[2]).unwrap();
            let mirrored = [-z.shear, z.moment, -z.slope, z.deflection];
            let summed = [
                u.shear + v.shear,
                u.moment + v.moment,
                u.slope + v.slope,
                u.deflection + v.deflection,
            ];
            for j in 0..4 {
                let scale = total.abs() * [1.0, 8.0, 8.0, 64.0][j];
                close(y[j], mirrored[j].to_f64(), scale);
                close(y[j], summed[j].to_f64(), scale);
            }
            if a == 0.0 && b == 8.0 {
                let full = FixedUniform::new(n(8.0), n(w))
                    .unwrap()
                    .at(call[0], call[1], call[2])
                    .unwrap();
                for (j, value) in [full.shear, full.moment, full.slope, full.deflection]
                    .iter()
                    .enumerate()
                {
                    close(y[j], value.to_f64(), total.abs() * [1.0, 8.0, 8.0, 64.0][j]);
                }
            }
        }
    }
}
