//! The measured-value type is the one of `ricemath-core`: it goes into a `_u` function with no
//! conversion, and the error of `Measured::new` becomes the error of this library with `?`.
use num_core::Fraction;
use ricemath_beams::influence::influence_reaction_a_u;
use ricemath_beams::uncertain::{self, UncertainError};

fn make(value: f64, std_dev: f64) -> Result<f64, UncertainError> {
    let m = num_core::measured::Measured::new(value, std_dev)?;
    Ok(m.value())
}

#[test]
fn shared_value_goes_into_a_u_function() {
    let span = num_core::measured::Measured::new(4.0_f64, 0.1).unwrap();
    let load_x = num_core::measured::Measured::exact(1.0_f64);
    let got = influence_reaction_a_u(span, load_x).unwrap();
    assert!(got.std_dev > 0.0);
}

#[test]
fn local_path_is_the_shared_type() {
    let m: num_core::measured::Measured<f64> = uncertain::Measured::exact(2.0);
    assert_eq!(m.value(), 2.0);
}

#[test]
fn from_fraction_has_no_uncertainty() {
    let third = Fraction::new(1, 3).unwrap();
    let m = uncertain::Measured::<f64>::from_fraction(third).unwrap();
    assert_eq!(m.std_dev(), 0.0);
    let got = influence_reaction_a_u(uncertain::Measured::exact(4.0_f64), m).unwrap();
    assert_eq!(got.std_dev, 0.0);
}

#[test]
fn bad_std_dev_keeps_the_present_error_text() {
    let e = make(1.0, -1.0).unwrap_err();
    assert_eq!(
        e,
        UncertainError::InvalidInput {
            name: "std_dev",
            reason: "must be finite and nonnegative"
        }
    );
    assert_eq!(
        e.to_string(),
        "invalid input std_dev: must be finite and nonnegative"
    );
}

#[test]
fn value_that_is_not_finite_is_refused_by_the_function() {
    let m = num_core::measured::Measured::new(f64::NAN, 0.1).unwrap();
    let e = influence_reaction_a_u(m, uncertain::Measured::exact(1.0)).unwrap_err();
    assert_eq!(e.to_string(), "invalid input value: must be finite");
}
