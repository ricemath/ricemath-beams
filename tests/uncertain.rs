//! Exact uncertainty propagation, validation, and seam regression tests.
use ricemath_beams::influence::{influence_reaction_a_propagate, influence_reaction_a_u};
use ricemath_beams::uncertain::{Measured, UncertainError};

#[test]
fn measured_checks_standard_deviations() {
    for bad in [-1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(matches!(
            Measured::new(1.0, bad),
            Err(UncertainError::InvalidInput {
                name: "std_dev",
                ..
            })
        ));
    }
    assert_eq!(Measured::exact(3.0).std_dev, 0.0);
}

#[test]
fn reaction_gradient_and_bits() {
    let got = influence_reaction_a_propagate([4.0_f64, 1.0], [0.1, 0.2], None).unwrap();
    assert_eq!(got.gradient, [0.0625, -0.25]);
    assert_eq!(
        got.value.to_bits(),
        ricemath_beams::influence_reaction_a(4.0_f64, 1.0)
            .unwrap()
            .to_bits()
    );
    assert!((got.std_dev - libm::sqrt(0.00625_f64 * 0.00625 + 0.05 * 0.05)).abs() < 1e-15);
    let exact = influence_reaction_a_u(Measured::exact(4.0_f64), Measured::exact(1.0)).unwrap();
    assert_eq!(exact.std_dev, 0.0);
}

#[test]
fn replay_independent_fifty_digit_reference() {
    for row in include_str!("data/uncertain_reference.tsv")
        .lines()
        .filter(|row| !row.starts_with('#'))
    {
        let columns: Vec<_> = row.split('\t').collect();
        let numbers = |column: usize| {
            columns[column]
                .split(',')
                .map(|x| x.parse::<f64>().unwrap())
                .collect::<Vec<_>>()
        };
        let values = numbers(1);
        let deviations = numbers(2);
        let expected = numbers(4);
        let expected_std: f64 = columns[5].parse().unwrap();
        macro_rules! check {
            ($f:ident, $n:tt) => {{
                let values: [f64; $n] = values.try_into().unwrap();
                let deviations: [f64; $n] = deviations.try_into().unwrap();
                let correlation = if columns[3] == "none" {
                    None
                } else {
                    let flat = numbers(3);
                    Some(core::array::from_fn(|i| {
                        core::array::from_fn(|j| flat[i * $n + j])
                    }))
                };
                let result =
                    ricemath_beams::influence::$f(values, deviations, correlation).unwrap();
                for (actual, expected) in result.gradient.iter().zip(expected) {
                    assert!(
                        (actual - expected).abs() <= 1e-9 * expected.abs() + 1e-45,
                        "{}: {actual} != {expected}",
                        columns[0]
                    );
                }
                assert!(
                    (result.std_dev - expected_std).abs() <= 1e-9 * expected_std.abs() + 1e-45,
                    "{} std_dev",
                    columns[0]
                );
            }};
        }
        match columns[0] {
            "influence_reaction_a" => check!(influence_reaction_a_propagate, 2),
            "influence_reaction_b" => check!(influence_reaction_b_propagate, 2),
            "influence_shear" => check!(influence_shear_propagate, 3),
            "influence_moment" => check!(influence_moment_propagate, 3),
            "influence_deflection" => check!(influence_deflection_propagate, 5),
            "influence_slope" => check!(influence_slope_propagate, 5),
            other => panic!("unknown reference function {other}"),
        }
    }
}

#[test]
fn all_influence_nominals_and_exact_inputs_preserve_bits() {
    macro_rules! check {
        ($plain:ident, $propagate:ident, $values:expr, $n:tt) => {{
            let values = $values;
            let result = ricemath_beams::influence::$propagate(values, [0.0; $n], None).unwrap();
            let plain = ricemath_beams::influence::$plain;
            let expected = call_plain!(plain, values, $n);
            assert_eq!(result.value.to_bits(), expected.to_bits());
            assert_eq!(result.std_dev, 0.0);
            assert!(result.warning.is_none());
        }};
    }
    macro_rules! call_plain {
        ($f:ident, $v:ident, 2) => {{
            let [l, a] = $v;
            $f(l, a).unwrap()
        }};
        ($f:ident, $v:ident, 3) => {{
            let [l, x, a] = $v;
            $f(l, x, a).unwrap()
        }};
        ($f:ident, $v:ident, 5) => {{
            let [l, x, a, e, i] = $v;
            $f(l, x, a, e, i).unwrap()
        }};
    }
    macro_rules! all {
        ($t:ty) => {{
            for a in [0.0, 0.1, 2.0, 3.9, 4.0] {
                check!(
                    influence_reaction_a,
                    influence_reaction_a_propagate,
                    [<$t>::from(4.0_f32), a],
                    2
                );
                check!(
                    influence_reaction_b,
                    influence_reaction_b_propagate,
                    [<$t>::from(4.0_f32), a],
                    2
                );
                for x in [0.0, 1.0, 2.0, 3.0, 4.0] {
                    check!(
                        influence_shear,
                        influence_shear_propagate,
                        [<$t>::from(4.0_f32), x, a],
                        3
                    );
                    check!(
                        influence_moment,
                        influence_moment_propagate,
                        [<$t>::from(4.0_f32), x, a],
                        3
                    );
                    check!(
                        influence_deflection,
                        influence_deflection_propagate,
                        [<$t>::from(4.0_f32), x, a, 2.0, 3.0],
                        5
                    );
                    check!(
                        influence_slope,
                        influence_slope_propagate,
                        [<$t>::from(4.0_f32), x, a, 2.0, 3.0],
                        5
                    );
                }
            }
        }};
    }
    all!(f64);
    all!(f32);
}

#[test]
fn reject_bad_correlations_and_recheck_public_measured_fields() {
    for matrix in [
        [[1.0, 0.1], [0.2, 1.0]],
        [[0.9, 0.0], [0.0, 1.0]],
        [[1.0, 1.1], [1.1, 1.0]],
        [[1.0, f64::NAN], [f64::NAN, 1.0]],
    ] {
        assert!(matches!(
            influence_reaction_a_propagate([4.0_f64, 1.0], [0.1; 2], Some(matrix)),
            Err(UncertainError::Correlation { .. })
        ));
    }
    let indefinite = [[1.0, -0.9, -0.9], [-0.9, 1.0, -0.9], [-0.9, -0.9, 1.0]];
    assert!(matches!(
        ricemath_beams::influence::influence_moment_propagate(
            [4.0, 1.0, 2.0],
            [0.01; 3],
            Some(indefinite)
        ),
        Err(UncertainError::Correlation { .. })
    ));
    for bad in [-1.0, f64::INFINITY, f64::NAN] {
        assert!(matches!(
            influence_reaction_a_u(
                Measured {
                    value: 4.0,
                    std_dev: bad
                },
                Measured::exact(1.0)
            ),
            Err(UncertainError::InvalidInput {
                name: "std_dev",
                ..
            })
        ));
    }
    // Rank-one correlation is valid, including exact cancellation.
    let result =
        influence_reaction_a_propagate([4.0, 1.0], [0.4, 0.1], Some([[1.0; 2]; 2])).unwrap();
    assert_eq!(result.std_dev, 0.0);
}

#[test]
fn input_limits_name_each_input_and_display_warns() {
    use ricemath_beams::influence::influence_deflection_propagate;
    for (index, name) in [
        (0, "span"),
        (1, "section"),
        (2, "load_x"),
        (3, "e"),
        (4, "i"),
    ] {
        let mut deviations = [0.0; 5];
        deviations[index] = 3.0;
        let result =
            influence_deflection_propagate([4.0_f64, 1.0, 2.0, 2.0, 3.0], deviations, None)
                .unwrap();
        assert!(result.warning.unwrap().contains(name), "{name}");
        assert!(result.to_string().contains("near_limit"));
        assert!(result.to_string().contains(name));
    }
    for values in [
        [4.0, -0.1, 2.0, 2.0, 3.0],
        [4.0, 1.0, 4.1, 2.0, 3.0],
        [4.0, 1.0, 2.0, 0.0, 3.0],
    ] {
        assert!(matches!(
            influence_deflection_propagate(values, [0.1; 5], None),
            Err(UncertainError::Nominal(_))
        ));
    }
    let upper = influence_deflection_propagate(
        [4.0, 3.99, 2.0, 2.0, 3.0],
        [0.0, 0.01, 0.0, 0.0, 0.0],
        None,
    )
    .unwrap();
    assert!(upper.warning.unwrap().contains("section"));
    let upper = influence_deflection_propagate(
        [4.0, 1.0, 3.99, 2.0, 3.0],
        [0.0, 0.0, 0.01, 0.0, 0.0],
        None,
    )
    .unwrap();
    assert!(upper.warning.unwrap().contains("load_x"));
}

#[test]
fn seam_uses_uncertainty_of_difference_and_complete_side_gradients() {
    use ricemath_beams::influence::{influence_moment_propagate, influence_shear_propagate};
    for a in [1.999, 2.001] {
        for deviations in [[0.0, 0.0, 0.01], [0.001, 0.002, 0.01]] {
            assert!(matches!(
                influence_shear_propagate([4.0, 2.0, a], deviations, None),
                Err(UncertainError::Jump { .. })
            ));
            let result = influence_moment_propagate([4.0, 2.0, a], deviations, None).unwrap();
            assert!(result.warning.unwrap().contains("load_x - section"));
            let variance: f64 = result
                .gradient
                .iter()
                .zip(deviations)
                .map(|(g, u)| (g * u) * (g * u))
                .sum();
            assert!((result.std_dev - libm::sqrt(variance)).abs() < 1e-15);
        }
    }
    let linked = [[1.0, 0.0, 0.0], [0.0, 1.0, 1.0], [0.0, 1.0, 1.0]];
    let stable =
        influence_shear_propagate([4.0, 2.0, 2.001], [0.0, 0.01, 0.01], Some(linked)).unwrap();
    assert!(stable.warning.is_none());
    let linked = [[1.0, 0.7, 0.2], [0.7, 1.0, 0.6], [0.2, 0.6, 1.0]];
    for a in [1.999, 2.001] {
        let result =
            influence_moment_propagate([4.0, 2.0, a], [0.004, 0.01, 0.02], Some(linked)).unwrap();
        assert!(result.warning.unwrap().contains("load_x - section"));
        let variance: f64 = result
            .gradient
            .iter()
            .enumerate()
            .flat_map(|(i, g)| {
                result.gradient.iter().enumerate().map(move |(j, h)| {
                    g * h * [0.004, 0.01, 0.02][i] * [0.004, 0.01, 0.02][j] * linked[i][j]
                })
            })
            .sum();
        assert!((result.std_dev - libm::sqrt(variance)).abs() < 1e-15);
    }
}
