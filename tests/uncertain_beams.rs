//! Measured beam constructors, reactions, responses, and extrema.
use ricemath_beams::uncertain::Measured;

#[test]
fn smooth_beam_entry_points_are_available() {
    macro_rules! check {
        ($beam:ident) => {{
            let beam = ricemath_beams::$beam::new_u(
                Measured::new(4.0_f64, 0.01).unwrap(),
                Measured::new(2.0, 0.02).unwrap(),
            )
            .unwrap();
            assert!(beam.reactions_u().unwrap().force_a.unwrap().std_dev >= 0.0);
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
    check!(SimpleUniform);
    check!(SimpleTriangular);
    check!(CantileverUniform);
    check!(CantileverTriangular);
    check!(CantileverEndCouple);
    check!(FixedUniform);
    check!(ProppedUniform);
}
