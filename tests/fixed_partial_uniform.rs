//! Given generated O/S data and load symmetries, then both precisions obey the fixed-span rules.
mod common;
use ricemath_beams::{Beam, Error, Float, Response, fixed::FixedPartialUniform};
fn fields<T: Float>(r: Response<T>) -> Vec<T> {
    vec![r.shear, r.moment, r.slope, r.deflection]
}
fn result<T: Float>(c: &[T], a: &[T], what: &str) -> Result<Vec<T>, Error> {
    let b = FixedPartialUniform::new(c[0], c[1], c[2], c[3])?;
    match what {
        "new" => Ok(vec![]),
        "reactions" => {
            let r = b.reactions()?;
            Ok(vec![r.force_a, r.force_b, r.moment_a, r.moment_b])
        }
        "at" => Ok(fields(b.at(a[0], a[1], a[2])?)),
        _ => panic!("unknown operation"),
    }
}
fn close<T: Float>(a: T, b: f64, scale: f64, k: f64) {
    assert!(
        a.is_finite() && (a.to_f64() - b).abs() <= k * T::EPSILON.to_f64() * scale,
        "got {a:?}, want {b}, scale {scale}, k {k}"
    );
}
fn replay<T: Float>(text: &str) {
    type B<T> = FixedPartialUniform<T>;
    type Make<T> = fn(&[T]) -> Result<B<T>, Error>;
    type Ext<T> = fn(&B<T>, T, T) -> Result<ricemath_beams::Extremes<T>, Error>;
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
        counts[["new", "reactions", "at"]
            .iter()
            .position(|s| *s == f[1])
            .unwrap()] += 1;
        if let Some(tag) = f[4].strip_prefix("err:") {
            assert_eq!(common::tag(&got.unwrap_err()), tag, "{line}");
        } else {
            let got = got.unwrap();
            assert_eq!(got.len(), parse(f[4]).len());
            for ((v, o), s) in got.into_iter().zip(parse(f[4])).zip(parse(f[5])) {
                close(v, o, s, f[6].parse().unwrap());
            }
        }
    }
    assert_eq!(counts, [5, 9, 12]);
    // Given full-span intervals, when replayed, then the existing FixedUniform bounds hold.
    for what in ["reactions", "at"] {
        common::replay::<T, _>("fixed_uniform", what, |c, a| {
            result(&[c[0], T::ZERO, c[0], c[1]], a, what)
        });
    }
    properties::<T>();
}
fn properties<T: Float>() {
    let n = T::from_f64;
    for (a, b, w) in [
        (2.0, 5.0, 3.0),
        (0.0, 8.0, -2.0),
        (0.0, 3.0, 0.0),
        (7.0, 8.0, 2.0),
    ] {
        let make = |a, b| FixedPartialUniform::new(n(8.0), n(a), n(b), n(w)).unwrap();
        let (beam, mirror, c) = (make(a, b), make(8.0 - b, 8.0 - a), f64::midpoint(a, b));
        let (left, right, total) = (make(a, c), make(c, b), w * (b - a));
        let r = beam.reactions().unwrap();
        close(r.force_a + r.force_b, total, total.abs(), 16.0);
        close(
            r.moment_a + r.force_a * n(8.0) - r.moment_b,
            total * (8.0 - c),
            total.abs() * 16.0,
            16.0,
        );
        for x in [0.0, 8.0] {
            let y = beam.at(n(x), n(2.0), n(4.0)).unwrap();
            assert_eq!((y.slope, y.deflection), (T::ZERO, T::ZERO));
        }
        for x in [0.0, a, c, b, 8.0] {
            let at =
                |beam: &FixedPartialUniform<T>, x| fields(beam.at(n(x), n(2.0), n(4.0)).unwrap());
            let (y, z, u, v) = (
                at(&beam, x),
                at(&mirror, 8.0 - x),
                at(&left, x),
                at(&right, x),
            );
            for j in 0..4 {
                let scale = total.abs() * [1.0, 8.0, 8.0, 64.0][j];
                close(y[j], z[j].to_f64() * [-1.0, 1.0, -1.0, 1.0][j], scale, 16.0);
                close(y[j], (u[j] + v[j]).to_f64(), scale, 16.0);
            }
        }
    }
}
#[test]
fn oracle_and_properties_both_types() {
    replay::<f64>(include_str!("data/fixed_partial_uniform.tsv"));
    replay::<f32>(include_str!("data/fixed_partial_uniform_f32.tsv"));
}
