//! Boundary regressions for moving, overhang, continuous, fixed and propped beams.
use ricemath_beams::fixed::FixedPartialUniform;
use ricemath_beams::{
    Beam, SimplePoint, moving_max_moment, overhang::OverhangBothPoint,
    propped::ProppedPartialUniform,
};

/// Route P (property check on f64): the bound is `|lhs - rhs| <= k_p * scale` with `k_p = K_P`, about
/// 4500 eps. Each use below states its `scale` (all values are of order 1 to 10).
const K_P: f64 = 1e-12;

// Largest moment over fronts and sections on a 1/64 grid, built from the plain
// influence ordinate of a simple span (axle at c, section s, unit load).
fn grid_best(span: f64, axles: &[f64], spacings: &[f64]) -> f64 {
    let step = 1.0 / 64.0;
    let offs: Vec<f64> = (0..axles.len())
        .map(|k| spacings.iter().take(k).sum())
        .collect();
    let total = span + offs[offs.len() - 1];
    let mut best = 0.0_f64;
    let mut f = 0.0;
    while f <= total {
        for &ok in &offs {
            let s = f - ok;
            if !(0.0..=span).contains(&s) {
                continue;
            }
            let mut m = 0.0;
            for (p, &oq) in axles.iter().zip(&offs) {
                let c = f - oq;
                if (0.0..=span).contains(&c) {
                    m += p * if c <= s {
                        c * (span - s) / span
                    } else {
                        s * (span - c) / span
                    };
                }
            }
            best = best.max(m);
        }
        f += step;
    }
    best
}

#[test]
fn moving_peak_matches_a_grid_search_for_many_trains() {
    // Given trains of 2 to 4 axles with spacings below, at and above the span,
    // when the maximum is searched, then it is never below the grid maximum and
    // never above it by more than the grid error.
    let spacing_sets: [&[f64]; 8] = [
        &[2.0],
        &[4.0, 4.0],
        &[8.0],
        &[3.0, 5.0],
        &[1.0, 2.0, 3.0],
        &[8.0, 1.0],
        &[1.0, 8.0],
        &[4.0, 6.0, 1.0],
    ];
    let weight_sets = [
        [1.0, 1.0, 1.0, 1.0],
        [3.0, 1.0, 2.0, 1.0],
        [1.0, 4.0, 1.0, 3.0],
    ];
    let mut checked = 0;
    for sp in spacing_sets {
        for w in weight_sets {
            for span in [6.0_f64, 8.0, 10.0] {
                let axles = &w[..=sp.len()];
                let m = moving_max_moment(span, axles, sp).unwrap();
                let g = grid_best(span, axles, sp);
                assert!(
                    m.value >= g - 1e-9,
                    "{sp:?} {w:?} {span}: {} < {g}",
                    m.value
                );
                assert!(
                    m.value <= g + 0.05,
                    "{sp:?} {w:?} {span}: {} > {g}",
                    m.value
                );
                checked += 1;
            }
        }
    }
    assert_eq!(checked, 72);
}

#[test]
fn fixed_partial_uniform_matches_superposition_at_the_load_ends() {
    // Given a partial load, when evaluated at 0, a1, a2 and the span end, then it
    // equals the full-span load minus the two outer partial loads.
    let (l, a1, a2, w) = (8.0_f64, 2.0, 5.0, 3.0);
    let mid = FixedPartialUniform::new(l, a1, a2, w).unwrap();
    let left = FixedPartialUniform::new(l, 0.0, a1, w).unwrap();
    let right = FixedPartialUniform::new(l, a2, l, w).unwrap();
    let all = FixedPartialUniform::new(l, 0.0, l, w).unwrap();
    for x in [0.0, 1.0, 2.0, 3.5, 5.0, 6.0, 8.0] {
        let a = mid.at(x, 1.0, 1.0).unwrap();
        let (b, c, d) = (
            left.at(x, 1.0, 1.0).unwrap(),
            right.at(x, 1.0, 1.0).unwrap(),
            all.at(x, 1.0, 1.0).unwrap(),
        );
        let pairs = [
            (a.shear, d.shear - b.shear - c.shear),
            (a.moment, d.moment - b.moment - c.moment),
            (a.slope, d.slope - b.slope - c.slope),
            (a.deflection, d.deflection - b.deflection - c.deflection),
        ];
        for (got, want) in pairs {
            assert!(
                (got - want).abs() <= K_P * (1.0 + want.abs()), // route P, k_p = K_P
                "x {x}: {got} {want}"
            );
        }
    }
    let r = mid.reactions().unwrap();
    assert!((r.force_a + r.force_b - 9.0).abs() < K_P * 9.0); // route P, k_p = K_P, scale = 9 kN
}

#[test]
fn overhang_both_point_load_at_every_support_and_end() {
    // Given a point load exactly at a free end, at a support, or beyond one, when
    // reactions and states are read, then equilibrium and the exact simple-span
    // values hold at the positions of the supports.
    let (left, span, right) = (2.0_f64, 6.0, 1.0);
    for a in [0.0, 1.0, 2.0, 5.0, 8.0, 9.0] {
        let b = OverhangBothPoint::new(left, span, right, a, 4.0).unwrap();
        let r = b.reactions().unwrap();
        // route P, k_p = K_P, scale = 4 kN and 4 kN * 6 m = 24 kN·m
        assert!((r.force_a + r.force_b - 4.0).abs() < K_P * 4.0);
        assert!((r.force_b * span - 4.0 * (a - left)).abs() < K_P * 24.0);
        let at_a = b.at(left, 1.0, 1.0).unwrap();
        let at_b = b.at(left + span, 1.0, 1.0).unwrap();
        assert_eq!(at_a.deflection, 0.0);
        assert_eq!(at_b.deflection, 0.0);
        let end = b.at(0.0, 1.0, 1.0).unwrap();
        // route P, k_p = K_P, scale = 24 kN·m (load 4 kN times span 6 m)
        assert!(end.moment.abs() < K_P * 24.0);
        let tip = b.at(9.0, 1.0, 1.0).unwrap();
        assert!(tip.moment.abs() < K_P * 24.0);
    }
    let inside = OverhangBothPoint::new(left, span, right, 5.0, 4.0).unwrap();
    let simple = SimplePoint::new(span, 3.0, 4.0).unwrap();
    for x in [2.0, 3.0, 5.0, 7.0, 8.0] {
        let y = inside.at(x, 2.0, 3.0).unwrap();
        let z = simple.at(x - left, 2.0, 3.0).unwrap();
        // route P, k_p = K_P, scale = 1 (values of order 1 to 10 in kN·m and m, E I = 6)
        assert!((y.moment - z.moment).abs() < K_P);
        assert!((y.deflection - z.deflection).abs() < K_P);
    }
}

#[test]
fn propped_partial_uniform_is_continuous_across_the_load_ends() {
    // Given a partial load, when evaluated at a1, a2 and one ulp either side, then
    // the state is continuous.
    let b = ProppedPartialUniform::new(8.0_f64, 2.0, 5.0, 3.0).unwrap();
    for x in [2.0_f64, 5.0] {
        let lo = b.at(f64::from_bits(x.to_bits() - 1), 1.0, 1.0).unwrap();
        let at = b.at(x, 1.0, 1.0).unwrap();
        let hi = b.at(f64::from_bits(x.to_bits() + 1), 1.0, 1.0).unwrap();
        for (p, q) in [
            (lo.moment, at.moment),
            (hi.moment, at.moment),
            (lo.deflection, at.deflection),
            (hi.deflection, at.deflection),
        ] {
            assert!((p - q).abs() < K_P); // route P, k_p = K_P, scale = 1 (values of order 1 to 10)
        }
    }
}
