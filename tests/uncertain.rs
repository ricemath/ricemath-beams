//! Exact uncertainty propagation, validation, and seam regression tests.
use ricemath_beams::influence::{influence_reaction_a_propagate, influence_reaction_a_u};
use ricemath_beams::uncertain::{Measured, UncertainError};

#[test]
fn measured_checks_standard_deviations() {
    for bad in [-1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(matches!(
            Measured::new(1.0, bad).map_err(UncertainError::from),
            Err(UncertainError::InvalidInput {
                name: "std_dev",
                ..
            })
        ));
    }
    assert_eq!(Measured::exact(3.0).std_dev(), 0.0);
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

fn reference_inputs<const N: usize>(
    columns: &[&str],
) -> ([f64; N], [f64; N], Option<[[f64; N]; N]>) {
    let numbers = |column: usize| {
        columns[column]
            .split(',')
            .map(|x| x.parse::<f64>().unwrap())
            .collect::<Vec<_>>()
    };
    let correlation = if columns[3] == "none" {
        None
    } else {
        let flat = numbers(3);
        Some(core::array::from_fn(|i| {
            core::array::from_fn(|j| flat[i * N + j])
        }))
    };
    (
        numbers(1).try_into().unwrap(),
        numbers(2).try_into().unwrap(),
        correlation,
    )
}

fn assert_reference<const N: usize>(
    result: ricemath_beams::uncertain::Uncertain<f64, N>,
    columns: &[&str],
) {
    let expected = columns[4].split(',').map(|x| x.parse::<f64>().unwrap());
    for (actual, expected) in result.gradient.iter().zip(expected) {
        assert!(
            (actual - expected).abs() <= 1e-9 * expected.abs() + 1e-45,
            "{}: {actual} != {expected}",
            columns[0]
        );
    }
    let expected_std: f64 = columns[5].parse().unwrap();
    assert!(
        (result.std_dev - expected_std).abs() <= 1e-9 * expected_std.abs() + 1e-45,
        "{} std_dev",
        columns[0]
    );
}

#[test]
fn replay_independent_fifty_digit_reference() {
    for row in include_str!("data/uncertain_reference.tsv")
        .lines()
        .filter(|row| row.starts_with("influence_"))
    {
        let columns: Vec<_> = row.split('\t').collect();
        macro_rules! check {
            ($f:ident) => {{
                let (values, deviations, correlation) = reference_inputs(&columns);
                let result =
                    ricemath_beams::influence::$f(values, deviations, correlation).unwrap();
                assert_reference(result, &columns);
            }};
        }
        match columns[0] {
            "influence_reaction_a" => check!(influence_reaction_a_propagate),
            "influence_reaction_b" => check!(influence_reaction_b_propagate),
            "influence_shear" => check!(influence_shear_propagate),
            "influence_moment" => check!(influence_moment_propagate),
            "influence_deflection" => check!(influence_deflection_propagate),
            "influence_slope" => check!(influence_slope_propagate),
            other => panic!("unknown reference function {other}"),
        }
    }
}

fn assert_nominal<T: ricemath_beams::Float, const N: usize>(
    plain: T,
    uncertain: ricemath_beams::uncertain::Uncertain<T, N>,
) {
    assert_eq!(uncertain.value.to_f64().to_bits(), plain.to_f64().to_bits());
    assert_eq!(uncertain.std_dev, T::ZERO);
    assert!(uncertain.warning.is_none());
}

fn influence_nominals<T: ricemath_beams::Float>() {
    use ricemath_beams::influence::*;
    let l = T::from_f64(4.0);
    let e = T::from_f64(2.0);
    let i = T::from_f64(3.0);
    for a in [0.0, 0.1, 2.0, 3.9, 4.0].map(T::from_f64) {
        assert_nominal(
            influence_reaction_a(l, a).unwrap(),
            influence_reaction_a_propagate([l, a], [T::ZERO; 2], None).unwrap(),
        );
        assert_nominal(
            influence_reaction_b(l, a).unwrap(),
            influence_reaction_b_propagate([l, a], [T::ZERO; 2], None).unwrap(),
        );
        for x in [0.0, 1.0, 2.0, 3.0, 4.0].map(T::from_f64) {
            assert_nominal(
                influence_shear(l, x, a).unwrap(),
                influence_shear_propagate([l, x, a], [T::ZERO; 3], None).unwrap(),
            );
            assert_nominal(
                influence_moment(l, x, a).unwrap(),
                influence_moment_propagate([l, x, a], [T::ZERO; 3], None).unwrap(),
            );
            assert_nominal(
                influence_deflection(l, x, a, e, i).unwrap(),
                influence_deflection_propagate([l, x, a, e, i], [T::ZERO; 5], None).unwrap(),
            );
            assert_nominal(
                influence_slope(l, x, a, e, i).unwrap(),
                influence_slope_propagate([l, x, a, e, i], [T::ZERO; 5], None).unwrap(),
            );
        }
    }
}

#[test]
fn all_influence_nominals_and_exact_inputs_preserve_bits() {
    influence_nominals::<f32>();
    influence_nominals::<f64>();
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
    // The shared type cannot hold a bad standard deviation, so `new` refuses it. A value that is
    // not finite goes through `new`; the `_u` function refuses it with the present error.
    for bad in [-1.0, f64::INFINITY, f64::NAN] {
        assert!(matches!(
            Measured::new(4.0, bad).map_err(UncertainError::from),
            Err(UncertainError::InvalidInput {
                name: "std_dev",
                ..
            })
        ));
    }
    for bad in [f64::INFINITY, f64::NAN, f64::NEG_INFINITY] {
        assert!(matches!(
            influence_reaction_a_u(Measured::new(bad, 0.1).unwrap(), Measured::exact(1.0)),
            Err(UncertainError::InvalidInput { name: "value", .. })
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

fn normal(state: &mut u64) -> f64 {
    let mut uniform = || {
        *state ^= *state << 13;
        *state ^= *state >> 7;
        *state ^= *state << 17;
        (f64::from(u32::try_from(*state >> 32).unwrap()) + 0.5) / 4_294_967_296.0
    };
    libm::sqrt(-2.0 * libm::log(uniform())) * libm::cos(2.0 * core::f64::consts::PI * uniform())
}

fn monte_carlo_std(mut sample: impl FnMut(&mut u64) -> f64) -> f64 {
    let mut state = 0x4d59_5df4_d0f3_3173_u64;
    let mut mean = 0.0;
    let mut sum = 0.0;
    for n in 1..=20_000 {
        let value = sample(&mut state);
        let delta = value - mean;
        mean += delta / f64::from(n);
        sum += delta * (value - mean);
    }
    libm::sqrt(sum / 19_999.0)
}

#[test]
fn fixed_seed_monte_carlo_five_functions_including_correlated_inputs() {
    use ricemath_beams::influence::*;
    let reaction =
        influence_reaction_a_propagate([4.0, 1.0], [0.001, 0.002], Some([[1.0, 0.5], [0.5, 1.0]]))
            .unwrap();
    let observed = monte_carlo_std(|state| {
        let a = normal(state);
        let b = normal(state);
        influence_reaction_a(
            4.0 + 0.001 * a,
            1.0 + 0.002 * (0.5 * a + libm::sqrt(0.75) * b),
        )
        .unwrap()
    });
    assert!((reaction.std_dev / observed - 1.0).abs() < 0.03);
    for kind in [0, 1, 2, 3] {
        let predicted = match kind {
            0 => {
                influence_shear_propagate([4.0, 1.0, 2.0], [0.001; 3], None)
                    .unwrap()
                    .std_dev
            }
            1 => {
                influence_moment_propagate([4.0, 1.0, 2.0], [0.001; 3], None)
                    .unwrap()
                    .std_dev
            }
            2 => {
                influence_deflection_propagate([4.0, 1.0, 2.0, 2.0, 3.0], [0.001; 5], None)
                    .unwrap()
                    .std_dev
            }
            _ => {
                influence_slope_propagate([4.0, 1.0, 2.0, 2.0, 3.0], [0.001; 5], None)
                    .unwrap()
                    .std_dev
            }
        };
        let observed = monte_carlo_std(|state| {
            let [l, x, a, e, i] = [4.0, 1.0, 2.0, 2.0, 3.0].map(|v| v + 0.001 * normal(state));
            match kind {
                0 => influence_shear(l, x, a).unwrap(),
                1 => influence_moment(l, x, a).unwrap(),
                2 => influence_deflection(l, x, a, e, i).unwrap(),
                _ => influence_slope(l, x, a, e, i).unwrap(),
            }
        });
        assert!((predicted / observed - 1.0).abs() < 0.03);
    }
}

#[test]
fn moment_corner_is_conservative_against_monte_carlo_from_both_sides() {
    use ricemath_beams::influence::{influence_moment, influence_moment_propagate};
    for a in [1.999, 2.001] {
        for deviations in [[0.0, 0.0, 0.01], [0.001, 0.002, 0.01]] {
            let predicted = influence_moment_propagate([4.0, 2.0, a], deviations, None).unwrap();
            let observed = monte_carlo_std(|state| {
                let l = 4.0 + deviations[0] * normal(state);
                let x = 2.0 + deviations[1] * normal(state);
                let a = a + deviations[2] * normal(state);
                influence_moment(l, x, a).unwrap()
            });
            assert!(predicted.std_dev >= 0.99 * observed);
        }
        let matrix = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.8], [0.0, 0.8, 1.0]];
        let predicted =
            influence_moment_propagate([4.0, 2.0, a], [0.001, 0.002, 0.01], Some(matrix)).unwrap();
        let observed = monte_carlo_std(|state| {
            let l = 4.0 + 0.001 * normal(state);
            let z = normal(state);
            let x = 2.0 + 0.002 * z;
            let a = a + 0.01 * (0.8 * z + 0.6 * normal(state));
            influence_moment(l, x, a).unwrap()
        });
        assert!(predicted.std_dev >= 0.99 * observed);
    }
}
