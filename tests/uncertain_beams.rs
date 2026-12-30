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

fn compare_components<T: ricemath_beams::Float, const N: usize>(
    expected: [T; 4],
    actual: [Result<ricemath_beams::uncertain::Uncertain<T, N>, ricemath_beams::uncertain::Unavailable>;
        4],
) {
    for (expected, actual) in expected.into_iter().zip(actual) {
        let actual = actual.unwrap();
        assert_eq!(expected.to_f64().to_bits(), actual.value.to_f64().to_bits());
        assert_eq!(actual.std_dev, T::ZERO);
        assert!(actual.warning.is_none());
    }
}

fn nominal_simple_uniform<T: ricemath_beams::Float>() {
    use ricemath_beams::{Beam, ClosedFormExtremes, SimpleUniform};
    let [l, a, p, e, i] = [4.0, 1.7, 8.0, 21.0, 3.0].map(T::from_f64);
    let _ = a;
    let b = SimpleUniform::new(l, p).unwrap();
    let plain = b.reactions().unwrap();
    let r = SimpleUniform::reactions_propagate([l, p], [T::ZERO; 2], None).unwrap();
    compare_components(
        [plain.force_a, plain.force_b, plain.moment_a, plain.moment_b],
        [r.force_a, r.force_b, r.moment_a, r.moment_b],
    );
    for x in [0.0, 1.0, 1.7, 3.0, 4.0].map(T::from_f64) {
        let plain = b.at(x, e, i).unwrap();
        let r = SimpleUniform::at_propagate([l, p, x, e, i], [T::ZERO; 5], None).unwrap();
        compare_components(
            [plain.shear, plain.moment, plain.slope, plain.deflection],
            [r.shear, r.moment, r.slope, r.deflection],
        );
    }
    let plain = b.extremes(e, i).unwrap();
    let r = SimpleUniform::extremes_propagate([l, p, e, i], [T::ZERO; 4], None).unwrap();
    compare_components(
        [
            plain.moment.value,
            plain.moment.x,
            plain.deflection.value,
            plain.deflection.x,
        ],
        [
            r.moment.value,
            r.moment.x,
            r.deflection.value,
            r.deflection.x,
        ],
    );
}
#[test]
fn simple_uniform_nominal_bits_f32_and_f64() {
    nominal_simple_uniform::<f32>();
    nominal_simple_uniform::<f64>();
}

fn nominal_simple_triangular<T: ricemath_beams::Float>() {
    use ricemath_beams::{Beam, ClosedFormExtremes, SimpleTriangular};
    let [l, a, p, e, i] = [4.0, 1.7, 8.0, 21.0, 3.0].map(T::from_f64);
    let _ = a;
    let b = SimpleTriangular::new(l, p).unwrap();
    let plain = b.reactions().unwrap();
    let r = SimpleTriangular::reactions_propagate([l, p], [T::ZERO; 2], None).unwrap();
    compare_components(
        [plain.force_a, plain.force_b, plain.moment_a, plain.moment_b],
        [r.force_a, r.force_b, r.moment_a, r.moment_b],
    );
    for x in [0.0, 1.0, 1.7, 3.0, 4.0].map(T::from_f64) {
        let plain = b.at(x, e, i).unwrap();
        let r = SimpleTriangular::at_propagate([l, p, x, e, i], [T::ZERO; 5], None).unwrap();
        compare_components(
            [plain.shear, plain.moment, plain.slope, plain.deflection],
            [r.shear, r.moment, r.slope, r.deflection],
        );
    }
    let plain = b.extremes(e, i).unwrap();
    let r = SimpleTriangular::extremes_propagate([l, p, e, i], [T::ZERO; 4], None).unwrap();
    compare_components(
        [
            plain.moment.value,
            plain.moment.x,
            plain.deflection.value,
            plain.deflection.x,
        ],
        [
            r.moment.value,
            r.moment.x,
            r.deflection.value,
            r.deflection.x,
        ],
    );
}
#[test]
fn simple_triangular_nominal_bits_f32_and_f64() {
    nominal_simple_triangular::<f32>();
    nominal_simple_triangular::<f64>();
}

fn nominal_cantilever_uniform<T: ricemath_beams::Float>() {
    use ricemath_beams::{Beam, CantileverUniform, ClosedFormExtremes};
    let [l, a, p, e, i] = [4.0, 1.7, 8.0, 21.0, 3.0].map(T::from_f64);
    let _ = a;
    let b = CantileverUniform::new(l, p).unwrap();
    let plain = b.reactions().unwrap();
    let r = CantileverUniform::reactions_propagate([l, p], [T::ZERO; 2], None).unwrap();
    compare_components(
        [plain.force_a, plain.force_b, plain.moment_a, plain.moment_b],
        [r.force_a, r.force_b, r.moment_a, r.moment_b],
    );
    for x in [0.0, 1.0, 1.7, 3.0, 4.0].map(T::from_f64) {
        let plain = b.at(x, e, i).unwrap();
        let r = CantileverUniform::at_propagate([l, p, x, e, i], [T::ZERO; 5], None).unwrap();
        compare_components(
            [plain.shear, plain.moment, plain.slope, plain.deflection],
            [r.shear, r.moment, r.slope, r.deflection],
        );
    }
    let plain = b.extremes(e, i).unwrap();
    let r = CantileverUniform::extremes_propagate([l, p, e, i], [T::ZERO; 4], None).unwrap();
    compare_components(
        [
            plain.moment.value,
            plain.moment.x,
            plain.deflection.value,
            plain.deflection.x,
        ],
        [
            r.moment.value,
            r.moment.x,
            r.deflection.value,
            r.deflection.x,
        ],
    );
}
#[test]
fn cantilever_uniform_nominal_bits_f32_and_f64() {
    nominal_cantilever_uniform::<f32>();
    nominal_cantilever_uniform::<f64>();
}

fn nominal_cantilever_triangular<T: ricemath_beams::Float>() {
    use ricemath_beams::{Beam, CantileverTriangular, ClosedFormExtremes};
    let [l, a, p, e, i] = [4.0, 1.7, 8.0, 21.0, 3.0].map(T::from_f64);
    let _ = a;
    let b = CantileverTriangular::new(l, p).unwrap();
    let plain = b.reactions().unwrap();
    let r = CantileverTriangular::reactions_propagate([l, p], [T::ZERO; 2], None).unwrap();
    compare_components(
        [plain.force_a, plain.force_b, plain.moment_a, plain.moment_b],
        [r.force_a, r.force_b, r.moment_a, r.moment_b],
    );
    for x in [0.0, 1.0, 1.7, 3.0, 4.0].map(T::from_f64) {
        let plain = b.at(x, e, i).unwrap();
        let r = CantileverTriangular::at_propagate([l, p, x, e, i], [T::ZERO; 5], None).unwrap();
        compare_components(
            [plain.shear, plain.moment, plain.slope, plain.deflection],
            [r.shear, r.moment, r.slope, r.deflection],
        );
    }
    let plain = b.extremes(e, i).unwrap();
    let r = CantileverTriangular::extremes_propagate([l, p, e, i], [T::ZERO; 4], None).unwrap();
    compare_components(
        [
            plain.moment.value,
            plain.moment.x,
            plain.deflection.value,
            plain.deflection.x,
        ],
        [
            r.moment.value,
            r.moment.x,
            r.deflection.value,
            r.deflection.x,
        ],
    );
}
#[test]
fn cantilever_triangular_nominal_bits_f32_and_f64() {
    nominal_cantilever_triangular::<f32>();
    nominal_cantilever_triangular::<f64>();
}

fn nominal_cantilever_end_couple<T: ricemath_beams::Float>() {
    use ricemath_beams::{Beam, CantileverEndCouple, ClosedFormExtremes};
    let [l, a, p, e, i] = [4.0, 1.7, 8.0, 21.0, 3.0].map(T::from_f64);
    let _ = a;
    let b = CantileverEndCouple::new(l, p).unwrap();
    let plain = b.reactions().unwrap();
    let r = CantileverEndCouple::reactions_propagate([l, p], [T::ZERO; 2], None).unwrap();
    compare_components(
        [plain.force_a, plain.force_b, plain.moment_a, plain.moment_b],
        [r.force_a, r.force_b, r.moment_a, r.moment_b],
    );
    for x in [0.0, 1.0, 1.7, 3.0, 4.0].map(T::from_f64) {
        let plain = b.at(x, e, i).unwrap();
        let r = CantileverEndCouple::at_propagate([l, p, x, e, i], [T::ZERO; 5], None).unwrap();
        compare_components(
            [plain.shear, plain.moment, plain.slope, plain.deflection],
            [r.shear, r.moment, r.slope, r.deflection],
        );
    }
    let plain = b.extremes(e, i).unwrap();
    let r = CantileverEndCouple::extremes_propagate([l, p, e, i], [T::ZERO; 4], None).unwrap();
    compare_components(
        [
            plain.moment.value,
            plain.moment.x,
            plain.deflection.value,
            plain.deflection.x,
        ],
        [
            r.moment.value,
            r.moment.x,
            r.deflection.value,
            r.deflection.x,
        ],
    );
}
#[test]
fn cantilever_end_couple_nominal_bits_f32_and_f64() {
    nominal_cantilever_end_couple::<f32>();
    nominal_cantilever_end_couple::<f64>();
}

fn nominal_fixed_uniform<T: ricemath_beams::Float>() {
    use ricemath_beams::{Beam, ClosedFormExtremes, FixedUniform};
    let [l, a, p, e, i] = [4.0, 1.7, 8.0, 21.0, 3.0].map(T::from_f64);
    let _ = a;
    let b = FixedUniform::new(l, p).unwrap();
    let plain = b.reactions().unwrap();
    let r = FixedUniform::reactions_propagate([l, p], [T::ZERO; 2], None).unwrap();
    compare_components(
        [plain.force_a, plain.force_b, plain.moment_a, plain.moment_b],
        [r.force_a, r.force_b, r.moment_a, r.moment_b],
    );
    for x in [0.0, 1.0, 1.7, 3.0, 4.0].map(T::from_f64) {
        let plain = b.at(x, e, i).unwrap();
        let r = FixedUniform::at_propagate([l, p, x, e, i], [T::ZERO; 5], None).unwrap();
        compare_components(
            [plain.shear, plain.moment, plain.slope, plain.deflection],
            [r.shear, r.moment, r.slope, r.deflection],
        );
    }
    let plain = b.extremes(e, i).unwrap();
    let r = FixedUniform::extremes_propagate([l, p, e, i], [T::ZERO; 4], None).unwrap();
    compare_components(
        [
            plain.moment.value,
            plain.moment.x,
            plain.deflection.value,
            plain.deflection.x,
        ],
        [
            r.moment.value,
            r.moment.x,
            r.deflection.value,
            r.deflection.x,
        ],
    );
}
#[test]
fn fixed_uniform_nominal_bits_f32_and_f64() {
    nominal_fixed_uniform::<f32>();
    nominal_fixed_uniform::<f64>();
}

fn nominal_propped_uniform<T: ricemath_beams::Float>() {
    use ricemath_beams::{Beam, ClosedFormExtremes, ProppedUniform};
    let [l, a, p, e, i] = [4.0, 1.7, 8.0, 21.0, 3.0].map(T::from_f64);
    let _ = a;
    let b = ProppedUniform::new(l, p).unwrap();
    let plain = b.reactions().unwrap();
    let r = ProppedUniform::reactions_propagate([l, p], [T::ZERO; 2], None).unwrap();
    compare_components(
        [plain.force_a, plain.force_b, plain.moment_a, plain.moment_b],
        [r.force_a, r.force_b, r.moment_a, r.moment_b],
    );
    for x in [0.0, 1.0, 1.7, 3.0, 4.0].map(T::from_f64) {
        let plain = b.at(x, e, i).unwrap();
        let r = ProppedUniform::at_propagate([l, p, x, e, i], [T::ZERO; 5], None).unwrap();
        compare_components(
            [plain.shear, plain.moment, plain.slope, plain.deflection],
            [r.shear, r.moment, r.slope, r.deflection],
        );
    }
    let plain = b.extremes(e, i).unwrap();
    let r = ProppedUniform::extremes_propagate([l, p, e, i], [T::ZERO; 4], None).unwrap();
    compare_components(
        [
            plain.moment.value,
            plain.moment.x,
            plain.deflection.value,
            plain.deflection.x,
        ],
        [
            r.moment.value,
            r.moment.x,
            r.deflection.value,
            r.deflection.x,
        ],
    );
}
#[test]
fn propped_uniform_nominal_bits_f32_and_f64() {
    nominal_propped_uniform::<f32>();
    nominal_propped_uniform::<f64>();
}

fn nominal_simple_point<T: ricemath_beams::Float>() {
    use ricemath_beams::{Beam, ClosedFormExtremes, SimplePoint};
    let [l, a, p, e, i] = [4.0, 1.7, 8.0, 21.0, 3.0].map(T::from_f64);
    let _ = a;
    let b = SimplePoint::new(l, a, p).unwrap();
    let plain = b.reactions().unwrap();
    let r = SimplePoint::reactions_propagate([l, a, p], [T::ZERO; 3], None).unwrap();
    compare_components(
        [plain.force_a, plain.force_b, plain.moment_a, plain.moment_b],
        [r.force_a, r.force_b, r.moment_a, r.moment_b],
    );
    for x in [0.0, 1.0, 1.7, 3.0, 4.0].map(T::from_f64) {
        let plain = b.at(x, e, i).unwrap();
        let r = SimplePoint::at_propagate([l, a, p, x, e, i], [T::ZERO; 6], None).unwrap();
        compare_components(
            [plain.shear, plain.moment, plain.slope, plain.deflection],
            [r.shear, r.moment, r.slope, r.deflection],
        );
    }
    let plain = b.extremes(e, i).unwrap();
    let r = SimplePoint::extremes_propagate([l, a, p, e, i], [T::ZERO; 5], None).unwrap();
    compare_components(
        [
            plain.moment.value,
            plain.moment.x,
            plain.deflection.value,
            plain.deflection.x,
        ],
        [
            r.moment.value,
            r.moment.x,
            r.deflection.value,
            r.deflection.x,
        ],
    );
}
#[test]
fn simple_point_nominal_bits_f32_and_f64() {
    nominal_simple_point::<f32>();
    nominal_simple_point::<f64>();
}

fn nominal_cantilever_point<T: ricemath_beams::Float>() {
    use ricemath_beams::{Beam, CantileverPoint, ClosedFormExtremes};
    let [l, a, p, e, i] = [4.0, 1.7, 8.0, 21.0, 3.0].map(T::from_f64);
    let _ = a;
    let b = CantileverPoint::new(l, a, p).unwrap();
    let plain = b.reactions().unwrap();
    let r = CantileverPoint::reactions_propagate([l, a, p], [T::ZERO; 3], None).unwrap();
    compare_components(
        [plain.force_a, plain.force_b, plain.moment_a, plain.moment_b],
        [r.force_a, r.force_b, r.moment_a, r.moment_b],
    );
    for x in [0.0, 1.0, 1.7, 3.0, 4.0].map(T::from_f64) {
        let plain = b.at(x, e, i).unwrap();
        let r = CantileverPoint::at_propagate([l, a, p, x, e, i], [T::ZERO; 6], None).unwrap();
        compare_components(
            [plain.shear, plain.moment, plain.slope, plain.deflection],
            [r.shear, r.moment, r.slope, r.deflection],
        );
    }
    let plain = b.extremes(e, i).unwrap();
    let r = CantileverPoint::extremes_propagate([l, a, p, e, i], [T::ZERO; 5], None).unwrap();
    compare_components(
        [
            plain.moment.value,
            plain.moment.x,
            plain.deflection.value,
            plain.deflection.x,
        ],
        [
            r.moment.value,
            r.moment.x,
            r.deflection.value,
            r.deflection.x,
        ],
    );
}
#[test]
fn cantilever_point_nominal_bits_f32_and_f64() {
    nominal_cantilever_point::<f32>();
    nominal_cantilever_point::<f64>();
}

#[test]
fn simple_end_moments_bits_and_gradient() {
    use ricemath_beams::{Beam, SimpleEndMoments, uncertain::Measured};
    let plain = SimpleEndMoments::new(8.0_f64, -4.0, 12.0).unwrap();
    let b = SimpleEndMoments::new_u(
        Measured::new(8.0, 0.1).unwrap(),
        Measured::new(-4.0, 0.2).unwrap(),
        Measured::exact(12.0),
    )
    .unwrap();
    let r: ricemath_beams::uncertain::Uncertain<f64, 3> = b.reactions_u().unwrap().force_a.unwrap();
    assert_eq!(
        r.value.to_bits(),
        plain.reactions().unwrap().force_a.to_bits()
    );
    // force_a = (mb - ma)/span: d/dma = -1/8, d/dspan = -(mb-ma)/span^2 = -0.25
    let expected = ((0.2_f64 / 8.0).powi(2) + (0.1_f64 * 0.25).powi(2)).sqrt();
    assert!((r.std_dev - expected).abs() < 1e-12);
    let at = b
        .at_u(
            Measured::exact(2.0),
            Measured::exact(2.0),
            Measured::exact(3.0),
        )
        .unwrap();
    let p = plain.at(2.0, 2.0, 3.0).unwrap();
    assert_eq!(at.moment.unwrap().value.to_bits(), p.moment.to_bits());
    assert_eq!(
        at.deflection.unwrap().value.to_bits(),
        p.deflection.to_bits()
    );
}
