//! The replay helper rejects wrong results: each test gives it a broken function and expects
//! the panic with the list of failed rows.
mod common;

use ricemath_beams::{Beam, ClosedFormExtremes, Error, SimplePoint, SimpleUniform};

fn at_vec(b: &SimplePoint<f64>, a: &[f64]) -> Result<Vec<f64>, Error> {
    let r = b.at(a[0], a[1], a[2])?;
    Ok(vec![r.shear, r.moment, r.slope, r.deflection])
}

#[test]
#[should_panic(expected = "failed rows")]
fn a_value_off_by_a_small_factor_fails() {
    common::replay::<f64, _>("simple_point", "at", |c, a| {
        let mut v = at_vec(&SimplePoint::new(c[0], c[1], c[2])?, a)?;
        // Not a tolerance: a deliberate relative error of 1e-12 (about 4500 eps) that the route O replay
        // bound `k * eps * scale` (k <= 16) must reject, so this test must fail.
        v[3] *= 1.0 + 1e-12;
        Ok(v)
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn a_value_off_in_f32_fails() {
    common::replay::<f32, _>("simple_uniform", "at", |c, a| {
        let r = SimpleUniform::new(c[0], c[1])?.at(a[0], a[1], a[2])?;
        Ok(vec![
            r.shear,
            r.moment * (1.0 + 1e-4),
            r.slope,
            r.deflection,
        ])
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn the_naive_form_fails() {
    // The textbook form with L^2 - b^2 - x^2, <x - a>^3 and E * I cancels for a force near the
    // left support.
    common::replay::<f64, _>("simple_point", "at", |c, call| {
        let (l, a, p) = (c[0], c[1], c[2]);
        let (x, e, i) = (call[0], call[1], call[2]);
        SimplePoint::new(l, a, p)?.at(x, e, i)?;
        let (b, ei) = (l - a, e * i);
        let d = -p * b * x * (l * l - b * b - x * x) / (6.0 * l * ei);
        let t = -p * b * (l * l - b * b - 3.0 * x * x) / (6.0 * l * ei);
        if x < a {
            return Ok(vec![p * b / l, p * b * x / l, t, d]);
        }
        let u = x - a;
        Ok(vec![
            -p * a / l,
            p * a * (l - x) / l,
            t + p * u * u / (2.0 * ei),
            d + p * u * u * u / (6.0 * ei),
        ])
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn the_shear_of_the_left_side_at_the_force_fails() {
    // Sign rule S4: at the force the shear is the value on the right side.
    common::replay::<f64, _>("simple_point", "at", |c, a| {
        let b = SimplePoint::new(c[0], c[1], c[2])?;
        let mut v = at_vec(&b, a)?;
        if a[0].to_bits() == c[1].to_bits() {
            v[0] += c[2];
        }
        Ok(v)
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn a_missing_input_check_fails() {
    common::replay::<f64, _>("simple_point", "new", |c, _| {
        if c[1] > c[0] {
            return Ok(Vec::new());
        }
        SimplePoint::new(c[0], c[1], c[2]).map(|_| Vec::new())
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn a_wrong_error_kind_fails() {
    common::replay::<f64, _>("simple_point", "at", |c, a| {
        at_vec(&SimplePoint::new(c[0], c[1], c[2])?, a)
            .map_err(|_| Error::NoValue { reason: "guard" })
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn an_extreme_position_off_fails() {
    common::replay_extremes::<f64, _, _, _>(
        "simple_point",
        |c| SimplePoint::new(c[0], c[1], c[2]),
        |b, e, i| {
            let mut r = b.extremes(e, i)?;
            r.deflection.x *= 1.0 + 1e-9;
            Ok(r)
        },
    );
}

#[test]
#[should_panic(expected = "no rows for")]
fn a_function_without_rows_fails() {
    common::replay::<f64, _>("no_such_function", "at", |_, _| Ok(Vec::new()));
}

// Given malformed loads data, when decoded, then the fixture helper rejects it.
#[test]
fn fixture_loads_rejects_malformed_input() {
    assert!(std::panic::catch_unwind(|| common::loads(&[1.0_f64])).is_err());
}

// Given malformed supports data, when decoded, then the fixture helper rejects it.
#[test]
fn fixture_supports_rejects_malformed_input() {
    assert!(std::panic::catch_unwind(|| common::supports(4.0)).is_err());
}

// Given malformed train data, when decoded, then the fixture helper rejects it.
#[test]
fn fixture_train_rejects_malformed_input() {
    assert!(std::panic::catch_unwind(|| common::train(&[1.0_f64, 0.0])).is_err());
}

// Given malformed spans data, when decoded, then the fixture helper rejects it.
#[test]
fn fixture_spans_rejects_malformed_input() {
    assert!(std::panic::catch_unwind(|| common::spans(&[1.0_f64])).is_err());
}

// Given valid point fixtures, when replayed as a beam, then counts and oracle errors agree.
#[test]
fn fixture_beam_report_accepts_valid_point_rows() {
    let r =
        common::replay_beam::<f64, _, _>("simple_point", |c| SimplePoint::new(c[0], c[1], c[2]));
    assert_eq!(r.counts(), [(9, 9), (23, 0), (318, 9)]);
    assert!(r.max_o_err().is_finite());
}
