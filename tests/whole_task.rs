//! `beam_check` against the worked examples of its task and against the direct calls.
use ricemath_beams::whole_task::{BeamCase, beam_check};
use ricemath_beams::{
    Beam, CantileverPoint, CantileverUniform, ClosedFormExtremes, Error, FixedPoint, FixedUniform,
    ProppedPoint, ProppedUniform, SimplePoint, SimpleUniform, search_extremes,
};

fn close(got: f64, want: f64) {
    assert!(
        (got - want).abs() <= 1e-9 * want.abs(),
        "got {got}, want {want}"
    );
}

#[test]
fn simple_uniform_example() {
    let c = beam_check(
        6.0,
        BeamCase::SimpleUniform { w: 10000.0 },
        210e9,
        8.356e-5,
        0.15,
    )
    .unwrap();
    close(c.reactions.force_a, 30000.0);
    close(c.reactions.force_b, 30000.0);
    close(c.largest_shear, 30000.0);
    close(c.extremes.moment.value, 45000.0);
    close(c.extremes.moment.x, 3.0);
    close(c.extremes.deflection.value, -0.009_616_699_719_62);
    close(c.extremes.deflection.x, 3.0);
    close(c.stress, 80_780_277.644_8);
    close(c.span_ratio.unwrap(), 623.914_666_667);
}

#[test]
fn cantilever_point_example() {
    let i = 0.1 * 0.2_f64.powi(3) / 12.0;
    let c = beam_check(
        2.0,
        BeamCase::CantileverPoint { a: 2.0, p: 5000.0 },
        11e9,
        i,
        0.1,
    )
    .unwrap();
    close(c.reactions.force_a, 5000.0);
    close(c.reactions.moment_a, -10000.0);
    close(c.largest_shear, 5000.0);
    close(c.extremes.moment.value, -10000.0);
    assert_eq!(c.extremes.moment.x, 0.0);
    close(c.extremes.deflection.value, -0.018_181_818_181_8);
    close(c.extremes.deflection.x, 2.0);
    close(c.stress, 15_000_000.0);
    close(c.span_ratio.unwrap(), 110.0);
}

const L: f64 = 4.0;
const E: f64 = 200e9;
const I: f64 = 1e-4;
const F: f64 = 0.1;

fn same(c: &ricemath_beams::whole_task::BeamCheck<f64>, r: ricemath_beams::Reactions<f64>) {
    assert_eq!(c.reactions, r);
}

fn closed_ref<B: ClosedFormExtremes<f64>>(case: BeamCase<f64>, b: &B, shear: f64) {
    let c = beam_check(L, case, E, I, F).unwrap();
    same(&c, b.reactions().unwrap());
    let x = b.extremes(E, I).unwrap();
    assert_eq!(c.extremes, x);
    assert_eq!(c.stress.to_bits(), (x.moment.value.abs() * F / I).to_bits());
    assert_eq!(
        c.span_ratio.unwrap().to_bits(),
        (L / x.deflection.value.abs()).to_bits()
    );
    assert_eq!(c.largest_shear.to_bits(), shear.to_bits());
}

#[test]
fn eight_cases_match_direct_calls() {
    let (a, p, w) = (1.5, 3000.0, 2000.0);
    let sp = SimplePoint::new(L, a, p).unwrap();
    let r = sp.reactions().unwrap();
    closed_ref(
        BeamCase::SimplePoint { a, p },
        &sp,
        r.force_a.abs().max((r.force_a - p).abs()),
    );
    let su = SimpleUniform::new(L, w).unwrap();
    closed_ref(BeamCase::SimpleUniform { w }, &su, w * L / 2.0);
    let cp = CantileverPoint::new(L, a, p).unwrap();
    closed_ref(BeamCase::CantileverPoint { a, p }, &cp, p);
    let cu = CantileverUniform::new(L, w).unwrap();
    closed_ref(BeamCase::CantileverUniform { w }, &cu, w * L);
    let fp = FixedPoint::new(L, a, p).unwrap();
    let r = fp.reactions().unwrap();
    closed_ref(
        BeamCase::FixedPoint { a, p },
        &fp,
        r.force_a.abs().max((r.force_a - p).abs()),
    );
    let fu = FixedUniform::new(L, w).unwrap();
    closed_ref(BeamCase::FixedUniform { w }, &fu, w * L / 2.0);
    let pu = ProppedUniform::new(L, w).unwrap();
    let r = pu.reactions().unwrap();
    closed_ref(
        BeamCase::ProppedUniform { w },
        &pu,
        r.force_a.abs().max((r.force_a - w * L).abs()),
    );
    // Propped point force: no closed form, so the search.
    let pp = ProppedPoint::new(L, a, p).unwrap();
    let c = beam_check(L, BeamCase::ProppedPoint { a, p }, E, I, F).unwrap();
    assert_eq!(c.reactions, pp.reactions().unwrap());
    assert_eq!(c.extremes, search_extremes(&pp, E, I, &[]).unwrap());
    let r = c.reactions;
    assert_eq!(
        c.largest_shear.to_bits(),
        r.force_a.abs().max((r.force_a - p).abs()).to_bits()
    );
}

#[test]
fn zero_load_has_no_span_ratio() {
    let c = beam_check(L, BeamCase::SimpleUniform { w: 0.0 }, E, I, F).unwrap();
    assert_eq!(c.span_ratio, None);
    assert_eq!(c.stress, 0.0);
}

fn name(r: Result<impl core::fmt::Debug, Error>) -> &'static str {
    match r {
        Err(Error::InvalidInput { name, .. }) => name,
        other => panic!("not InvalidInput: {other:?}"),
    }
}

#[test]
fn bad_inputs_name_the_argument() {
    let bad = [f64::NAN, f64::INFINITY, f64::NEG_INFINITY];
    let ok = BeamCase::SimplePoint { a: 1.0, p: 10.0 };
    for v in bad.into_iter().chain([0.0, -1.0]) {
        assert_eq!(name(beam_check(v, ok, E, I, F)), "length");
        assert_eq!(name(beam_check(L, ok, v, I, F)), "e");
        assert_eq!(name(beam_check(L, ok, E, v, F)), "i");
        assert_eq!(name(beam_check(L, ok, E, I, v)), "extreme_fibre");
    }
    for v in bad.into_iter().chain([-0.5, 5.0]) {
        assert_eq!(
            name(beam_check(
                L,
                BeamCase::SimplePoint { a: v, p: 1.0 },
                E,
                I,
                F
            )),
            "a"
        );
    }
    for v in bad {
        assert_eq!(
            name(beam_check(
                L,
                BeamCase::CantileverPoint { a: 1.0, p: v },
                E,
                I,
                F
            )),
            "p"
        );
        assert_eq!(
            name(beam_check(L, BeamCase::ProppedUniform { w: v }, E, I, F)),
            "w"
        );
        assert_eq!(
            name(beam_check(L, BeamCase::FixedUniform { w: v }, E, I, F)),
            "w"
        );
    }
}

#[test]
fn overflow_is_no_value() {
    let r = beam_check(1e30, BeamCase::SimpleUniform { w: 1e300 }, E, I, F);
    assert!(matches!(r, Err(Error::NoValue { .. })), "{r:?}");
}

#[test]
fn f32_works() {
    let c = beam_check(4.0_f32, BeamCase::SimpleUniform { w: 2.0 }, 1e6, 1.0, 0.5).unwrap();
    assert_eq!(c.reactions.force_a, 4.0);
}
