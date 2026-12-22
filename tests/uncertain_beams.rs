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

fn reference_inputs<const N: usize>(columns: &[&str]) -> ([f64; N], [f64; N]) {
    let parse = |j: usize| {
        columns[j]
            .split(',')
            .map(|x| x.parse::<f64>().unwrap())
            .collect::<Vec<_>>()
            .try_into()
            .unwrap()
    };
    (parse(1), parse(2))
}

fn assert_reference<const N: usize>(
    actual: ricemath_beams::uncertain::Uncertain<f64, N>,
    columns: &[&str],
) {
    let roundoff =
        64.0 * f64::EPSILON * actual.gradient.iter().fold(0.0_f64, |a, b| a.max(b.abs()));
    for (actual, expected) in actual
        .gradient
        .iter()
        .zip(columns[4].split(',').map(|x| x.parse::<f64>().unwrap()))
    {
        assert!(
            (actual - expected).abs() <= 1e-9 * expected.abs() + roundoff,
            "{}: {actual} != {expected}",
            columns[0]
        );
    }
    let expected = columns[5].parse::<f64>().unwrap();
    assert!(
        (actual.std_dev - expected).abs() <= 1e-9 * expected.abs() + 1e-45,
        "{} std_dev",
        columns[0]
    );
}

macro_rules! reference_beam {
    ($helper:ident,$beam:ident,$rn:literal,$an:literal,$en:literal) => {
        fn $helper(columns: &[&str], operation: &str, field: &str) {
            use ricemath_beams::$beam;
            let value = match operation {
                "reactions" => {
                    let (values, deviations) = reference_inputs::<$rn>(columns);
                    let r = $beam::reactions_propagate(values, deviations, None).unwrap();
                    match field {
                        "force_a" => r.force_a,
                        "force_b" => r.force_b,
                        "moment_a" => r.moment_a,
                        _ => r.moment_b,
                    }
                    .unwrap()
                    .gradient
                    .to_vec()
                }
                "at" => {
                    let (values, deviations) = reference_inputs::<$an>(columns);
                    let r = $beam::at_propagate(values, deviations, None).unwrap();
                    let r = match field {
                        "shear" => r.shear,
                        "moment" => r.moment,
                        "slope" => r.slope,
                        _ => r.deflection,
                    }
                    .unwrap();
                    assert_reference(r, columns);
                    return;
                }
                _ => {
                    let (values, deviations) = reference_inputs::<$en>(columns);
                    let r = $beam::extremes_propagate(values, deviations, None).unwrap();
                    let r = match field {
                        "moment" => r.moment.value,
                        "moment_x" => r.moment.x,
                        "deflection" => r.deflection.value,
                        _ => r.deflection.x,
                    }
                    .unwrap();
                    assert_reference(r, columns);
                    return;
                }
            };
            let (values, deviations) = reference_inputs(columns);
            let r = $beam::reactions_propagate(values, deviations, None).unwrap();
            let r = match field {
                "force_a" => r.force_a,
                "force_b" => r.force_b,
                "moment_a" => r.moment_a,
                _ => r.moment_b,
            }
            .unwrap();
            assert_eq!(value, r.gradient.to_vec());
            assert_reference(r, columns);
        }
    };
}
reference_beam!(reference_simple_uniform, SimpleUniform, 2, 5, 4);
reference_beam!(reference_simple_triangular, SimpleTriangular, 2, 5, 4);
reference_beam!(reference_cantilever_uniform, CantileverUniform, 2, 5, 4);
reference_beam!(
    reference_cantilever_triangular,
    CantileverTriangular,
    2,
    5,
    4
);
reference_beam!(
    reference_cantilever_end_couple,
    CantileverEndCouple,
    2,
    5,
    4
);
reference_beam!(reference_fixed_uniform, FixedUniform, 2, 5, 4);
reference_beam!(reference_propped_uniform, ProppedUniform, 2, 5, 4);

#[test]
fn replay_beam_fifty_digit_reference() {
    let mut count = 0;
    for row in include_str!("data/uncertain_reference.tsv")
        .lines()
        .filter(|row| !row.starts_with('#') && !row.starts_with("influence_"))
    {
        let columns: Vec<_> = row.split('\t').collect();
        let names: Vec<_> = columns[0].split(':').collect();
        let helper = match names[0] {
            "simple_point" => reference_simple_point,
            "cantilever_point" => reference_cantilever_point,
            "simple_uniform" => reference_simple_uniform,
            "simple_triangular" => reference_simple_triangular,
            "cantilever_uniform" => reference_cantilever_uniform,
            "cantilever_triangular" => reference_cantilever_triangular,
            "cantilever_end_couple" => reference_cantilever_end_couple,
            "fixed_uniform" => reference_fixed_uniform,
            "propped_uniform" => reference_propped_uniform,
            other => panic!("unknown reference beam {other}"),
        };
        helper(&columns, names[1], names[2]);
        count += 1;
    }
    assert_eq!(count, 300);
}

#[test]
fn point_beams_keep_continuous_outputs_at_load_seam() {
    use ricemath_beams::{CantileverPoint, SimplePoint};
    let b = SimplePoint::new_u(
        Measured::exact(4.0_f64),
        Measured::new(2.0, 0.01).unwrap(),
        Measured::exact(8.0),
    )
    .unwrap();
    let r = b
        .at_u(
            Measured::exact(2.001),
            Measured::exact(2.0),
            Measured::exact(3.0),
        )
        .unwrap();
    assert!(r.shear.is_err());
    assert!(r.moment.unwrap().warning.is_some());
    assert!(r.slope.is_ok());
    assert!(r.deflection.is_ok());
    assert!(
        b.extremes_u(Measured::exact(2.0), Measured::exact(3.0))
            .is_ok()
    );
    let b = CantileverPoint::new_u(
        Measured::exact(4.0_f64),
        Measured::new(2.0, 0.01).unwrap(),
        Measured::exact(8.0),
    )
    .unwrap();
    let r = b
        .at_u(
            Measured::exact(1.999),
            Measured::exact(2.0),
            Measured::exact(3.0),
        )
        .unwrap();
    assert!(r.shear.is_err());
    assert!(r.moment.unwrap().warning.is_some());
    assert!(r.slope.is_ok());
    assert!(r.deflection.is_ok());
}

reference_beam!(reference_simple_point, SimplePoint, 3, 6, 5);
reference_beam!(reference_cantilever_point, CantileverPoint, 3, 6, 5);
