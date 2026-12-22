//! Measured beam constructors, reactions, responses, and extrema.
use ricemath_beams::uncertain::Measured;

macro_rules! check {
    ($beam:ident) => {{
        let beam = ricemath_beams::$beam::new_u(
            Measured::new(4.0_f64, 0.01).unwrap(),
            Measured::new(2.0, 0.02).unwrap(),
        )
        .unwrap();
        nonnegative(beam.reactions_u().unwrap().force_a.unwrap().std_dev);
        assert!(
            beam.at_u(
                Measured::exact(1.0),
                Measured::exact(2.0),
                Measured::exact(3.0)
            )
            .unwrap()
            .deflection
            .unwrap()
            .std_dev
                > 0.0
        );
        assert!(
            beam.extremes_u(Measured::exact(2.0), Measured::exact(3.0))
                .unwrap()
                .deflection
                .value
                .unwrap()
                .std_dev
                > 0.0
        );
    }};
}
fn nonnegative(value: f64) {
    assert!(value >= 0.0);
}
macro_rules! beam_test {
    ($test:ident,$beam:ident) => {
        #[test]
        fn $test() {
            check!($beam);
        }
    };
}
beam_test!(simple_uniform, SimpleUniform);
beam_test!(simple_triangular, SimpleTriangular);
beam_test!(cantilever_uniform, CantileverUniform);
beam_test!(cantilever_triangular, CantileverTriangular);
beam_test!(cantilever_end_couple, CantileverEndCouple);
beam_test!(fixed_uniform, FixedUniform);
beam_test!(propped_uniform, ProppedUniform);
