//! Property tests with a fixed seed: laws, symmetry and round trips. A failure gives the seed case.

use ricemath_beams::continuous::continuous_extremes;
use ricemath_beams::influence::influence_deflection;
use ricemath_beams::stiffness::{NodeSupport, StiffnessSpan, stiffness_solve};
use ricemath_beams::*;

const CASES: u32 = 2000;

/// The xorshift64 generator. Each test has its own fixed seed.
struct Random(u64);

impl Random {
    /// A number in `low..high`.
    fn number(&mut self, low: f64, high: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let top = u32::try_from(self.0 >> 32).unwrap();
        low + (high - low) * f64::from(top) / 4_294_967_296.0
    }
}

/// Runs a law with `N` random numbers in the given limits.
fn law<const N: usize>(seed: u64, limits: [(f64, f64); N], check: impl Fn([f64; N])) {
    let mut random = Random(seed);
    for _ in 0..CASES {
        check(limits.map(|(low, high)| random.number(low, high)));
    }
}

/// The two numbers agree to `tolerance` of the scale `scale` (the larger size in the law).
fn near(what: &str, got: f64, want: f64, scale: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance * scale,
        "{what}: {got:e}, not {want:e} (scale {scale:e})"
    );
}

// The tolerance of an exact closed form: a few rounding errors of f64 (2.2e-16 each).
const TIGHT: f64 = 1.0e-12;

#[test]
fn simple_uniform_load_is_shared_and_symmetric() {
    law(1, [(1.0, 50.0), (0.1, 100.0)], |[l, w]| {
        let beam = SimpleUniform::new(l, w).unwrap();
        let r = beam.reactions().unwrap();
        near(
            "sum of reactions",
            r.force_a + r.force_b,
            w * l,
            w * l,
            TIGHT,
        );
        near(
            "symmetry of the reactions",
            r.force_a,
            r.force_b,
            w * l,
            TIGHT,
        );
        let (e, i) = (2.1e5, 3.0);
        let left = beam.at(0.25 * l, e, i).unwrap();
        let right = beam.at(0.75 * l, e, i).unwrap();
        near(
            "moment symmetry",
            left.moment,
            right.moment,
            w * l * l,
            TIGHT,
        );
        near(
            "deflection symmetry",
            left.deflection,
            right.deflection,
            left.deflection.abs(),
            1e-9,
        );
    });
}

#[test]
fn simple_point_is_linear_in_the_load() {
    law(
        2,
        [(1.0, 50.0), (0.05, 0.95), (0.5, 100.0), (0.1, 10.0)],
        |[l, f, p, k]| {
            let one = SimplePoint::new(l, f * l, p).unwrap().reactions().unwrap();
            let many = SimplePoint::new(l, f * l, k * p)
                .unwrap()
                .reactions()
                .unwrap();
            near(
                "scale law of force_a",
                many.force_a,
                k * one.force_a,
                k * p,
                TIGHT,
            );
            near(
                "scale law of force_b",
                many.force_b,
                k * one.force_b,
                k * p,
                TIGHT,
            );
            near("equilibrium", one.force_a + one.force_b, p, p, TIGHT);
        },
    );
}

#[test]
fn simple_point_mirror_swaps_the_reactions() {
    law(3, [(1.0, 50.0), (0.05, 0.95), (0.5, 100.0)], |[l, f, p]| {
        let a = SimplePoint::new(l, f * l, p).unwrap().reactions().unwrap();
        let b = SimplePoint::new(l, (1.0 - f) * l, p)
            .unwrap()
            .reactions()
            .unwrap();
        near("mirror", a.force_a, b.force_b, p, TIGHT);
    });
}

#[test]
fn simple_couple_and_end_moments_are_in_equilibrium() {
    law(
        4,
        [(1.0, 50.0), (-100.0, 100.0), (-100.0, 100.0)],
        |[l, ma, mb]| {
            let r = SimpleEndMoments::new(l, ma, mb)
                .unwrap()
                .reactions()
                .unwrap();
            near(
                "no net force",
                r.force_a + r.force_b,
                0.0,
                (ma.abs() + mb.abs()) / l,
                TIGHT,
            );
        },
    );
    law(
        5,
        [(1.0, 50.0), (0.05, 0.95), (-100.0, 100.0)],
        |[l, f, m]| {
            let r = SimpleCouple::new(l, f * l, m).unwrap().reactions().unwrap();
            near(
                "couple gives a pair of forces",
                r.force_a + r.force_b,
                0.0,
                m.abs() / l,
                TIGHT,
            );
            near("couple arm", r.force_b * l, m, m.abs(), TIGHT);
        },
    );
}

#[test]
fn cantilever_carries_the_whole_load_in_the_support() {
    law(6, [(1.0, 50.0), (0.05, 1.0), (0.5, 100.0)], |[l, f, p]| {
        let r = CantileverPoint::new(l, f * l, p)
            .unwrap()
            .reactions()
            .unwrap();
        near("force", r.force_a, p, p, TIGHT);
        near("moment", r.moment_a.abs(), p * f * l, p * l, TIGHT);
    });
    law(7, [(1.0, 50.0), (0.1, 100.0)], |[l, w]| {
        let r = CantileverUniform::new(l, w).unwrap().reactions().unwrap();
        near("force", r.force_a, w * l, w * l, TIGHT);
        near(
            "moment",
            r.moment_a.abs(),
            w * l * l / 2.0,
            w * l * l,
            TIGHT,
        );
    });
}

#[test]
fn fixed_and_propped_beams_are_in_equilibrium() {
    law(8, [(1.0, 50.0), (0.1, 100.0)], |[l, w]| {
        let f = FixedUniform::new(l, w).unwrap().reactions().unwrap();
        near("fixed sum", f.force_a + f.force_b, w * l, w * l, TIGHT);
        near("fixed symmetry", f.force_a, f.force_b, w * l, TIGHT);
        near(
            "fixed end moments",
            f.moment_a.abs(),
            w * l * l / 12.0,
            w * l * l,
            TIGHT,
        );
        let p = ProppedUniform::new(l, w).unwrap().reactions().unwrap();
        near("propped sum", p.force_a + p.force_b, w * l, w * l, TIGHT);
    });
}

#[test]
fn overhang_is_in_equilibrium() {
    law(9, [(2.0, 50.0), (0.1, 0.9), (0.5, 100.0)], |[l, f, p]| {
        let r = OverhangPoint::new(l, f * l, p)
            .unwrap()
            .reactions()
            .unwrap();
        near("sum", r.force_a + r.force_b, p, p, TIGHT);
    });
}

#[test]
fn influence_lines_have_known_laws() {
    law(10, [(1.0, 50.0), (0.0, 1.0), (0.0, 1.0)], |[l, s, f]| {
        let (x, section) = (f * l, s * l);
        let a = influence_reaction_a(l, x).unwrap();
        let b = influence_reaction_b(l, x).unwrap();
        near("reactions of a unit force add to 1", a + b, 1.0, 1.0, TIGHT);
        let v0 = influence_shear(l, section, x).unwrap();
        let m = influence_moment(l, section, x).unwrap();
        assert!(v0.abs() <= 1.0 + TIGHT, "shear of a unit force: {v0}");
        assert!(
            m.abs() <= l / 4.0 * (1.0 + TIGHT),
            "moment of a unit force: {m}"
        );
        near(
            "Maxwell reciprocity of the moment",
            m,
            influence_moment(l, x, section).unwrap(),
            l,
            TIGHT,
        );
        let (e, i) = (2.1e5, 3.0);
        let d1 = influence_deflection(l, section, x, e, i).unwrap();
        let d2 = influence_deflection(l, x, section, e, i).unwrap();
        near(
            "Maxwell reciprocity of the deflection",
            d1,
            d2,
            d1.abs().max(d2.abs()),
            1e-9,
        );
    });
}

#[test]
fn the_batch_gives_the_bits_of_the_plain_call() {
    law(11, [(1.0, 50.0), (0.0, 1.0), (0.0, 1.0)], |[l, s, f]| {
        let mut out = [Ok(0.0)];
        influence_moment_batch(&[l], &[s * l], &[f * l], &mut out).unwrap();
        let plain = influence_moment(l, s * l, f * l);
        assert_eq!(out[0].map(f64::to_bits), plain.map(f64::to_bits));
    });
}

#[test]
fn a_single_axle_has_its_largest_moment_at_midspan() {
    law(12, [(1.0, 50.0), (0.5, 100.0)], |[l, p]| {
        let m = moving_max_moment(l, &[p], &[]).unwrap();
        near("P L / 4", m.value, p * l / 4.0, p * l, TIGHT);
        let at = moving_max_moment_at(l, 0.3 * l, &[p], &[]).unwrap();
        assert!(
            at.value <= m.value * (1.0 + TIGHT),
            "the absolute largest is not the largest"
        );
    });
}

#[test]
fn the_search_agrees_with_the_closed_form() {
    law(13, [(1.0, 50.0), (0.1, 100.0)], |[l, w]| {
        let beam = SimpleUniform::new(l, w).unwrap();
        let (e, i) = (2.1e5, 3.0);
        let closed = ClosedFormExtremes::extremes(&beam, e, i).unwrap();
        let found = search_extremes(&beam, e, i, &[]).unwrap();
        near(
            "moment",
            found.moment.value,
            closed.moment.value,
            closed.moment.value.abs(),
            1e-9,
        );
    });
}

#[test]
fn a_loaded_beam_is_the_sum_of_its_loads() {
    law(
        14,
        [
            (2.0, 50.0),
            (0.1, 0.9),
            (0.1, 0.9),
            (0.5, 100.0),
            (0.5, 100.0),
        ],
        |[l, f, g, p, q]| {
            let loads = [Load::Point { a: f * l, p }, Load::Point { a: g * l, p: q }];
            let both = LoadedBeam::simple(l, &loads).unwrap().reactions().unwrap();
            let first = LoadedBeam::simple(l, &loads[..1])
                .unwrap()
                .reactions()
                .unwrap();
            let second = LoadedBeam::simple(l, &loads[1..])
                .unwrap()
                .reactions()
                .unwrap();
            near(
                "superposition",
                both.force_a,
                first.force_a + second.force_a,
                p + q,
                TIGHT,
            );
            let single = SimplePoint::new(l, f * l, p).unwrap().reactions().unwrap();
            near(
                "same as the simple point",
                first.force_a,
                single.force_a,
                p,
                TIGHT,
            );
        },
    );
}

#[test]
fn continuous_and_stiffness_methods_agree_for_equal_spans() {
    law(15, [(2.0, 20.0), (0.5, 50.0)], |[l, w]| {
        let spans = [SpanLoad {
            length: l,
            w,
            p: 0.0,
            a: 0.0,
        }; 2];
        let ends = continuous_span_ends(&spans).unwrap();
        near(
            "symmetry of the end moments",
            ends[0].moment_right,
            ends[1].moment_left,
            w * l * l,
            1e-9,
        );
        let found = continuous_extremes(&spans, 2.1e5, 3.0).unwrap();
        near(
            "symmetry of the spans",
            found[0].moment.value,
            found[1].moment.value,
            w * l * l,
            1e-9,
        );
        let loads = [Load::Distributed {
            a1: 0.0,
            a2: l,
            w1: w,
            w2: w,
        }];
        let stiff = [StiffnessSpan {
            length: l,
            e: 2.1e5,
            i: 3.0,
            loads: &loads,
        }; 2];
        let solved = stiffness_solve(&stiff, &[NodeSupport::Pinned; 3]).unwrap();
        near(
            "total force",
            solved[0].ends.force_a
                + solved[0].ends.force_b
                + solved[1].ends.force_a
                + solved[1].ends.force_b,
            2.0 * w * l,
            2.0 * w * l,
            1e-9,
        );
    });
}

#[test]
fn measured_input_keeps_the_bits_of_the_plain_value() {
    law(
        16,
        [(1.0, 50.0), (-100.0, 100.0), (-100.0, 100.0)],
        |[l, ma, mb]| {
            let plain = SimpleEndMoments::new(l, ma, mb)
                .unwrap()
                .reactions()
                .unwrap();
            let u = SimpleEndMoments::reactions_propagate([l, ma, mb], [0.0; 3], None).unwrap();
            assert_eq!(u.force_a.unwrap().value.to_bits(), plain.force_a.to_bits());
        },
    );
}

#[test]
fn whole_task_has_the_reactions_of_the_beam() {
    law(17, [(1.0, 50.0), (0.1, 100.0)], |[l, w]| {
        let check = whole_task::beam_check(
            l,
            whole_task::BeamCase::SimpleUniform { w },
            2.1e5,
            3.0,
            0.1,
        )
        .unwrap();
        near(
            "reaction",
            check.reactions.force_a,
            w * l / 2.0,
            w * l,
            TIGHT,
        );
        near(
            "moment",
            check.extremes.moment.value,
            w * l * l / 8.0,
            w * l * l,
            TIGHT,
        );
    });
}
