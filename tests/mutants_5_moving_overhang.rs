//! Boundary regressions (mutation row 5) for the overhang, fixed and propped beams.
use ricemath_beams::fixed::FixedPartialUniform;
use ricemath_beams::{Beam, overhang::OverhangBothPoint};

#[test]
fn overhang_both_point_support_deflection_is_exactly_zero_when_end_minus_left_rounds() {
    // Given left = 0.1 and span = 0.2, so (left + span) - left != span in f64, when the
    // state is read exactly at each support, then the deflection is exactly zero
    // (a support does not move) for a load inside the span, at a support and on each overhang.
    let (left, span, right) = (0.1_f64, 0.2, 0.3);
    assert_ne!((left + span) - left, span);
    let end = left + span;
    for a in [0.0, 0.05, left, 0.2, end, 0.45, left + span + right] {
        let b = OverhangBothPoint::new(left, span, right, a, 3.0).unwrap();
        for x in [left, end] {
            let y = b.at(x, 2.0, 5.0).unwrap();
            assert_eq!(y.deflection, 0.0, "a = {a}, x = {x}");
        }
    }
}

#[test]
fn overhang_both_point_load_on_a_support_gives_no_reaction_at_the_other_support() {
    // Given a downward load exactly on one support, when reactions are read, then the
    // other support carries exactly +0 (by statics) and the loaded support carries p.
    let (left, span, right) = (1.0_f64, 2.0, 1.0);
    let p = 3.0;
    let on_b = OverhangBothPoint::new(left, span, right, left + span, p).unwrap();
    let r = on_b.reactions().unwrap();
    assert_eq!(r.force_a.to_bits(), 0.0_f64.to_bits());
    assert_eq!(r.force_b.to_bits(), p.to_bits());
    let on_a = OverhangBothPoint::new(left, span, right, left, p).unwrap();
    let r = on_a.reactions().unwrap();
    assert_eq!(r.force_a.to_bits(), p.to_bits());
    assert_eq!(r.force_b.to_bits(), 0.0_f64.to_bits());
    // Right overhang of zero length with the load at the right end (also support B).
    let tip = OverhangBothPoint::new(left, span, 0.0, left + span, p).unwrap();
    let r = tip.reactions().unwrap();
    assert_eq!(r.force_a.to_bits(), 0.0_f64.to_bits());
    assert_eq!(r.force_b.to_bits(), p.to_bits());
}

#[test]
fn overhang_both_point_interior_reactions_are_exact_for_dyadic_ratios() {
    // Given a load inside the span at dyadic fractions of the span, when reactions are
    // read, then force_a = p (L - a') / L and force_b = p a' / L hold exactly.
    let (left, span, right) = (1.0_f64, 4.0, 1.0);
    let p = 8.0;
    for (a, fa, fb) in [(2.0, 6.0, 2.0), (3.0, 4.0, 4.0), (4.0, 2.0, 6.0)] {
        let r = OverhangBothPoint::new(left, span, right, a, p)
            .unwrap()
            .reactions()
            .unwrap();
        assert_eq!((r.force_a, r.force_b), (fa, fb), "a = {a}");
    }
}

#[test]
fn overhang_both_point_interior_reactions_sum_to_the_load_for_thirds() {
    // Given a load at one third of the span from support A with left = 0, when reactions
    // are read, then force_b = p / 3 and force_a = 2 p / 3 to the nearest f64.
    let r = OverhangBothPoint::new(0.0_f64, 3.0, 1.0, 1.0, 3.0)
        .unwrap()
        .reactions()
        .unwrap();
    assert_eq!(r.force_b, 1.0);
    assert_eq!(r.force_a, 2.0);
    let r = OverhangBothPoint::new(0.0_f64, 3.0, 1.0, 2.0, 3.0)
        .unwrap()
        .reactions()
        .unwrap();
    assert_eq!(r.force_b, 2.0);
    assert_eq!(r.force_a, 1.0);
}

#[test]
fn fixed_partial_uniform_end_shear_equals_the_reaction_outside_the_load() {
    // Given a partial load with a width that is not a power of two, when the shear is read
    // left of a1 and right of a2, then it equals the end reaction (no load in between).
    for (span, a1, a2) in [(4.0_f64, 1.0, 2.0), (6.0, 1.0, 4.0), (10.0, 3.0, 8.0)] {
        let b = FixedPartialUniform::new(span, a1, a2, 3.0).unwrap();
        let r = b.reactions().unwrap();
        let left = b.at(a1 / 2.0, 2.0, 5.0).unwrap();
        let right = b.at(f64::midpoint(a2, span), 2.0, 5.0).unwrap();
        assert_eq!(left.shear, r.force_a, "span {span}");
        assert_eq!(right.shear, -r.force_b, "span {span}");
    }
}

#[test]
fn fixed_partial_uniform_full_load_keeps_the_signed_zero_at_each_clamped_end() {
    // Given a load over the whole span (a1 = 0, a2 = L), when the state is read exactly at
    // each clamped end, then slope and deflection are zero with the signs the user sees
    // today: -0 at x = 0 (left kernel only) and +0 at x = L (right kernel only).
    let b = FixedPartialUniform::new(4.0_f64, 0.0, 4.0, 3.0).unwrap();
    let a = b.at(0.0, 2.0, 5.0).unwrap();
    assert_eq!(a.slope.to_bits(), (-0.0_f64).to_bits());
    assert_eq!(a.deflection.to_bits(), (-0.0_f64).to_bits());
    let e = b.at(4.0, 2.0, 5.0).unwrap();
    assert_eq!(e.slope.to_bits(), 0.0_f64.to_bits());
    assert_eq!(e.deflection.to_bits(), 0.0_f64.to_bits());
}

#[test]
fn overhang_both_point_free_overhang_beyond_the_load_has_exactly_zero_moment() {
    // Given a load on an overhang at a position where the f64 offsets round, when the
    // moment is read between the load and the free end, then it is exactly zero (statics:
    // no load acts on that free part).
    let (left, span, right) = (0.1_f64, 0.2, 0.3);
    let total = left + span + right;
    for (a, xs) in [
        (0.45, [0.45, 0.5, total]),
        (total, [total, total, total]),
        (0.05, [0.0, 0.03, 0.05]),
        (0.0, [0.0, 0.0, 0.0]),
    ] {
        let b = OverhangBothPoint::new(left, span, right, a, 3.0).unwrap();
        for x in xs {
            assert_eq!(b.at(x, 2.0, 5.0).unwrap().moment, 0.0, "a = {a}, x = {x}");
        }
    }
}

#[test]
fn overhang_both_point_load_on_a_support_keeps_the_signed_zero_states() {
    // Given a load exactly on support B and p < 0, when the moment is read on the right
    // overhang, then it is the simple-span product p * a * 0 = -0 (no forced +0).
    let b = OverhangBothPoint::new(1.0_f64, 2.0, 1.0, 3.0, -3.0).unwrap();
    for x in [3.0, 3.5, 4.0] {
        let m = b.at(x, 2.0, 5.0).unwrap().moment;
        assert_eq!(m.to_bits(), (-0.0_f64).to_bits(), "x = {x}");
    }
    // Given a load exactly on support A, when the slope is read at midspan, then it is
    // +0 as for any load on a support read in the unreflected frame.
    let b = OverhangBothPoint::new(1.0_f64, 2.0, 1.0, 1.0, 3.0).unwrap();
    let s = b.at(2.0, 2.0, 5.0).unwrap().slope;
    assert_eq!(s.to_bits(), 0.0_f64.to_bits());
}
