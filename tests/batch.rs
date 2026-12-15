//! Batch influence functions: fixture values, exact lane counts, and isolated errors.
mod common;
use core::cell::RefCell;
use ricemath_beams::{
    BatchError, Error, Float, batch_kernel, influence_moment, influence_moment_batch,
    influence_reaction_a, influence_reaction_a_batch, influence_reaction_b,
    influence_reaction_b_batch, influence_shear, influence_shear_batch,
};
type Out<T> = Result<T, Error>;
type Batch<T> = fn(&[Vec<T>], &mut [Out<T>]) -> Result<(), BatchError>;
fn same<T: Float>(a: &Out<T>, b: &Out<T>) -> bool {
    match (a, b) {
        (Ok(x), Ok(y)) => x.to_f64().to_bits() == y.to_f64().to_bits(),
        (Err(x), Err(y)) => x == y,
        _ => false,
    }
}
fn check<T: Float>(
    name: &str,
    names: &[&'static str],
    scalar: fn(&[T]) -> Out<T>,
    batch: Batch<T>,
) {
    let rows = RefCell::new(Vec::new());
    common::replay::<T, _>(name, "value", |c, _| {
        rows.borrow_mut().push(c.to_vec());
        scalar(c).map(|v| vec![v])
    });
    let rows = rows.into_inner();
    for n in [rows.len(), 0, 1, 63, 64, 65, 200] {
        let cols: Vec<Vec<T>> = (0..names.len())
            .map(|j| (0..n).map(|k| rows[k % rows.len()][j]).collect())
            .collect();
        let mut out = vec![Ok(T::ZERO); n];
        batch(&cols, &mut out).unwrap();
        for (k, value) in out.iter().enumerate() {
            assert!(
                same(value, &scalar(&rows[k % rows.len()])),
                "{name} lane {k}"
            );
        }
    }
    // Change one argument in one lane; adjacent lanes must retain their scalar result.
    let valid = vec![T::from_f64(4.0); names.len()];
    for j in 0..names.len() {
        for bad in [f64::NAN, f64::INFINITY, -1.0] {
            let mut cols = vec![vec![T::from_f64(4.0); 65]; names.len()];
            cols[j][63] = T::from_f64(bad);
            let mut invalid = valid.clone();
            invalid[j] = T::from_f64(bad);
            let mut out = vec![Ok(T::ZERO); 65];
            batch(&cols, &mut out).unwrap();
            assert!(out[63].is_err());
            for (k, value) in out.iter().enumerate() {
                assert!(same(
                    value,
                    &scalar(if k == 63 { &invalid } else { &valid })
                ));
            }
        }
    }
    // Each secondary input and the output can be shorter or longer than span.
    for j in 1..=names.len() {
        for found in [0, 2, 4] {
            let mut cols = vec![vec![T::from_f64(4.0); 3]; names.len()];
            let output = j == names.len();
            if !output {
                cols[j].resize(found, T::ONE);
            }
            let mut out = vec![Ok(T::ONE); if output { found } else { 3 }];
            let before = out.clone();
            assert_eq!(
                batch(&cols, &mut out),
                Err(BatchError::LengthMismatch {
                    name: if output { "out" } else { names[j] },
                    expected: 3,
                    found,
                })
            );
            assert_eq!(out, before);
        }
    }
}
macro_rules! batch_test {
    ($test:ident, $name:literal, [$($arg:literal),+], $scalar:expr, $batch:expr) => {
        #[test]
        fn $test() {
            check::<f64>($name, &[$($arg),+], $scalar, $batch);
            check::<f32>($name, &[$($arg),+], $scalar, $batch);
        }
    };
}
batch_test!(
    reaction_a_batch,
    "influence_reaction_a",
    ["span", "load_x"],
    |c| influence_reaction_a(c[0], c[1]),
    |c, out| influence_reaction_a_batch(&c[0], &c[1], out)
);
batch_test!(
    reaction_b_batch,
    "influence_reaction_b",
    ["span", "load_x"],
    |c| influence_reaction_b(c[0], c[1]),
    |c, out| influence_reaction_b_batch(&c[0], &c[1], out)
);
batch_test!(
    shear_batch,
    "influence_shear",
    ["span", "section", "load_x"],
    |c| influence_shear(c[0], c[1], c[2]),
    |c, out| influence_shear_batch(&c[0], &c[1], &c[2], out)
);
batch_test!(
    moment_batch,
    "influence_moment",
    ["span", "section", "load_x"],
    |c| influence_moment(c[0], c[1], c[2]),
    |c, out| influence_moment_batch(&c[0], &c[1], &c[2], out)
);
#[test]
fn kernel_matches_processor() {
    let mut expected = "scalar";
    if cfg!(all(
        feature = "simd",
        feature = "std",
        target_arch = "x86_64"
    )) && option_env!("RICEMATH_BEAMS_FORCE_SCALAR").is_none()
    {
        #[cfg(target_arch = "x86_64")]
        if std::is_x86_feature_detected!("avx2") {
            expected = "avx2";
        }
    }
    assert_eq!(batch_kernel(), expected);
}
#[test]
fn length_error_text() {
    let e = BatchError::LengthMismatch {
        name: "out",
        expected: 3,
        found: 2,
    };
    assert_eq!(e.to_string(), "slice out has length 2, needed is 3");
}

// Given malformed fixture records, when decoded, then each shared decoder rejects them.
#[test]
fn malformed_fixture_records() {
    assert!(std::panic::catch_unwind(|| common::loads(&[1.0_f64])).is_err());
    assert!(std::panic::catch_unwind(|| common::supports(4.0)).is_err());
    assert!(std::panic::catch_unwind(|| common::train(&[1.0_f64, 0.0])).is_err());
    assert!(std::panic::catch_unwind(|| common::spans(&[1.0_f64])).is_err());
}
// Given scalar beam fixtures, when replayed, then their report covers values and errors.
#[test]
fn scalar_fixture_reports() {
    let make = |c: &[f64]| ricemath_beams::SimplePoint::new(c[0], c[1], c[2]);
    let report = common::replay_beam("simple_point", make);
    assert!(
        report
            .counts()
            .iter()
            .all(|(rows, errors)| rows >= errors && *rows > 0)
    );
    assert!(report.max_o_err().is_finite());
    let extremes = common::replay_extremes(
        "simple_point",
        make,
        ricemath_beams::ClosedFormExtremes::extremes,
    );
    assert!(extremes.rows > extremes.errors);
}
