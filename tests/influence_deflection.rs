//! Route O replay and route P reciprocity and unit-force equivalence, for both scalar types.
#[expect(
    dead_code,
    reason = "shared fixture helpers also serve other beam modules"
)]
mod common;
use ricemath_beams::influence::{influence_deflection, influence_slope};
use ricemath_beams::{Beam, Float, SimplePoint};
fn replay<T: Float>(text: &str) {
    let mut counts = [0; 4];
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        assert_eq!(f.len(), 7);
        assert_eq!(f[1], "value");
        let v: Vec<T> = f[3]
            .split(';')
            .next()
            .unwrap()
            .split(',')
            .map(|s| T::from_f64(s.parse().unwrap()))
            .collect();
        let deflection = f[0] == "influence_deflection";
        let result = if deflection {
            influence_deflection(v[0], v[1], v[2], v[3], v[4])
        } else {
            assert_eq!(f[0], "influence_slope");
            influence_slope(v[0], v[1], v[2], v[3], v[4])
        };
        let index = usize::from(!deflection) * 2;
        counts[index] += 1;
        if let Some(tag) = f[4].strip_prefix("err:") {
            counts[index + 1] += 1;
            assert_eq!(common::tag(&result.unwrap_err()), tag, "{line}");
            continue;
        }
        let y = result.unwrap().to_f64();
        let oracle: f64 = f[4].parse().unwrap();
        let bound =
            f[6].parse::<f64>().unwrap() * T::EPSILON.to_f64() * f[5].parse::<f64>().unwrap();
        assert!(y.is_finite() && (y - oracle).abs() <= bound, "{line}: {y}");
        let response = SimplePoint::new(v[0], v[2], T::ONE)
            .unwrap()
            .at(v[1], v[3], v[4])
            .unwrap();
        let point = if deflection {
            response.deflection
        } else {
            response.slope
        };
        assert_eq!(y, point.to_f64(), "SimplePoint: {line}");
        if deflection {
            let swapped = influence_deflection(v[0], v[2], v[1], v[3], v[4]).unwrap();
            // O is also the exact Maxwell partner, so each ordinate meets its bound.
            assert!(
                (swapped.to_f64() - oracle).abs() <= bound,
                "Maxwell: {line}"
            );
            assert!(
                (y - swapped.to_f64()).abs() <= 2.0 * bound,
                "Maxwell: {line}"
            );
            if v[1] == T::ZERO || v[1] == v[0] || v[2] == T::ZERO || v[2] == v[0] {
                assert_eq!(y, 0.0, "support: {line}");
            }
        }
    }
    assert_eq!(counts, [19, 6, 19, 6]);
}
fn unit_rows<T: Float>() {
    let mut units = 0;
    for row in common::rows::<T>("simple_point", "at") {
        if row.ctor[2].to_bits() != 1.0_f64.to_bits() || row.o.is_err() {
            continue;
        }
        units += 1;
        let c: Vec<T> = row.ctor.iter().copied().map(T::from_f64).collect();
        let a: Vec<T> = row.call.iter().copied().map(T::from_f64).collect();
        let expected = row.o.unwrap();
        for (index, result) in [
            (2, influence_slope(c[0], a[0], c[1], a[1], a[2])),
            (3, influence_deflection(c[0], a[0], c[1], a[1], a[2])),
        ] {
            assert!(
                (result.unwrap().to_f64() - expected[index]).abs()
                    <= row.k * T::EPSILON.to_f64() * row.scale[index]
            );
        }
    }
    assert!(units > 0);
    let r = common::replay_beam::<T, _, _>("simple_point", |c| SimplePoint::new(c[0], c[1], c[2]));
    assert!(r.counts().iter().all(|&(n, _)| n > 0));
    assert!(r.max_o_err().is_finite());
    assert!(!r.at.values.is_empty());
    let ext = common::replay_extremes::<T, _, _, _>(
        "simple_point",
        |c| SimplePoint::new(c[0], c[1], c[2]),
        |b, e, i| ricemath_beams::ClosedFormExtremes::extremes(b, e, i),
    );
    assert!(ext.rows > ext.errors);
    // The shared module also supplies readers for other load families.
    let _ = (
        common::loads::<T>,
        common::supports,
        common::train::<T>,
        common::spans::<T>,
    );
}
#[test]
fn influence_deflection_f64() {
    unit_rows::<f64>();
    replay::<f64>(include_str!("data/influence_deflection.tsv"));
}
#[test]
fn influence_deflection_f32() {
    unit_rows::<f32>();
    replay::<f32>(include_str!("data/influence_deflection_f32.tsv"));
}
