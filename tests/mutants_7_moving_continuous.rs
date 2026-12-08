//! Regressions (mutation row 7) for the moving-load search and the two-overhang point load.
use ricemath_beams::overhang::OverhangBothPoint;
use ricemath_beams::{Beam, moving_max_moment, moving_max_moment_at};

#[test]
fn overhang_both_point_interior_reactions_are_the_correctly_rounded_lever_ratios() {
    // Given a load inside the span at an integer position and integer supports (so end - a
    // and a - left are exact), when the reactions are read for a unit load, then each one is
    // the correctly rounded quotient of its lever arm and the span: the lever rule, exact.
    let left = 1.0_f64;
    for span in [3.0_f64, 7.0, 11.0, 13.0, 23.0] {
        let end = left + span;
        let mut a = left + 1.0;
        while a < end {
            let b = OverhangBothPoint::new(left, span, 2.0, a, 1.0).unwrap();
            let r = b.reactions().unwrap();
            let (ra, rb) = ((end - a) / span, (a - left) / span);
            assert_eq!(r.force_a.to_bits(), ra.to_bits(), "span {span}, a {a}");
            assert_eq!(r.force_b.to_bits(), rb.to_bits(), "span {span}, a {a}");
            a += 1.0;
        }
    }
}

/// A fixed set of trains: single axles, equal pairs, a zero-load axle, long and short spacings.
fn trains() -> Vec<(f64, Vec<f64>, Vec<f64>)> {
    vec![
        (10.0, vec![10.0], vec![]),
        (10.0, vec![10.0, 10.0], vec![9.0]),
        (10.0, vec![10.0, 10.0], vec![2.0]),
        (10.0, vec![0.0, 10.0], vec![1.0]),
        (10.0, vec![10.0, 0.0, 5.0], vec![3.0, 4.0]),
        (12.0, vec![4.0, 16.0, 16.0], vec![4.3, 9.0]),
        (30.0, vec![5.0, 20.0, 20.0, 20.0], vec![4.0, 1.5, 8.0]),
        (8.0, vec![30.0, 1.0, 30.0], vec![7.0, 7.5]),
    ]
}

#[test]
fn moving_max_moment_is_attained_and_not_beaten_by_any_section_on_a_grid() {
    // Given a train and a span, when the largest moment is searched, then the moment at the
    // reported section (from the per-section search) equals the reported value, and no section
    // of a fine grid gives a larger per-section maximum.
    for (span, axles, spacings) in trains() {
        let m = moving_max_moment(span, &axles, &spacings).unwrap();
        let at = moving_max_moment_at(span, m.section, &axles, &spacings).unwrap();
        let tol = 1e-9 * (1.0 + m.value.abs());
        let gap = (at.value - m.value).abs();
        assert!(gap <= tol, "{span} {axles:?}: {m:?} vs {at:?}");
        let mut grid_max = 0.0_f64;
        for n in 0..=400 {
            let s = span * f64::from(n) / 400.0;
            let v = moving_max_moment_at(span, s, &axles, &spacings)
                .unwrap()
                .value;
            grid_max = grid_max.max(v);
        }
        assert!(
            m.value >= grid_max - tol,
            "{span} {axles:?}: {m:?} < {grid_max}"
        );
    }
}
