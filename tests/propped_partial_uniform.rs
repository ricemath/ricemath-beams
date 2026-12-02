//! Partial propped uniform load: oracle replay and properties.
#[expect(
    dead_code,
    reason = "this row uses the shared error tag, not all replay adapters"
)]
mod common;
use ricemath_beams::{
    Beam, Error, Float,
    propped::{ProppedPartialUniform, ProppedUniform},
};
type B<T> = ProppedPartialUniform<T>;
fn result<T: Float>(c: &[T], call: &[T], what: &str) -> Result<Vec<T>, Error> {
    let b = ProppedPartialUniform::new(c[0], c[1], c[2], c[3])?;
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
    assert_eq!(counts, [4, 8, 11]);
}
#[test]
fn oracle_both_types() {
    replay::<f64>(include_str!("data/propped_partial_uniform.tsv"));
    properties::<f64>();
    replay::<f32>(include_str!("data/propped_partial_uniform_f32.tsv"));
    properties::<f32>();
}
// Given partial and full loads, when evaluated, then additivity, limits and supports hold.
fn properties<T: Float>() {
    let n = T::from_f64;
    let close = |x: T, y: T| {
        check(
            &[x],
            &[y.to_f64()],
            &[x.abs().to_f64() + y.abs().to_f64() + 1.0],
            16.0,
        );
    };
    for (a, b) in [(0.0, 8.0), (2.0, 6.0), (0.0, 1.0), (7.0, 8.0)] {
        let beam = B::new(n(8.0), n(a), n(b), n(3.0)).unwrap();
        let c = n(a + (b - a) / 2.0);
        let left = B::new(n(8.0), n(a), c, n(3.0)).unwrap();
        let right = B::new(n(8.0), c, n(b), n(3.0)).unwrap();
        let r = beam.reactions().unwrap();
        let (u, v) = (left.reactions().unwrap(), right.reactions().unwrap());
        for (all, l, r) in [
            (r.force_a, u.force_a, v.force_a),
            (r.force_b, u.force_b, v.force_b),
            (r.moment_a, u.moment_a, v.moment_a),
        ] {
            close(all, l + r);
        }
        close(r.force_a + r.force_b, n(3.0 * (b - a)));
        close(
            r.force_b * n(8.0) - r.moment_a,
            n(3.0 * (b - a) * (a + b) / 2.0),
        );
        let start = beam.at(T::ZERO, n(2.0), n(4.0)).unwrap();
        let end = beam.at(n(8.0), n(2.0), n(4.0)).unwrap();
        assert_eq!(
            (start.slope, start.deflection, end.moment, end.deflection),
            (T::ZERO, T::ZERO, T::ZERO, T::ZERO)
        );
        for x in [0.0, a, a + (b - a) / 2.0, b, 8.0] {
            let call = [n(x), n(2.0), n(4.0)];
            let all = result(&[n(8.0), n(a), n(b), n(3.0)], &call, "at").unwrap();
            let l = result(&[n(8.0), n(a), c, n(3.0)], &call, "at").unwrap();
            let rr = result(&[n(8.0), c, n(b), n(3.0)], &call, "at").unwrap();
            for j in 0..4 {
                close(all[j], l[j] + rr[j]);
            }
            if a == 0.0 && b > 7.0 {
                let u = ProppedUniform::new(n(8.0), n(3.0)).unwrap();
                let y = u.at(call[0], call[1], call[2]).unwrap();
                for (v, w) in all.iter().zip([y.shear, y.moment, y.slope, y.deflection]) {
                    close(*v, w);
                }
                let q = u.reactions().unwrap();
                for (v, w) in [
                    (r.force_a, q.force_a),
                    (r.force_b, q.force_b),
                    (r.moment_a, q.moment_a),
                ] {
                    close(v, w);
                }
            }
        }
    }
}
