//! Batch influence functions against the scalar functions: same bits, same errors (f64, f32).

#[expect(
    dead_code,
    reason = "batch tests use only scalar fixture replay helpers"
)]
mod common;

use core::cell::RefCell;

use ricemath_beams::{
    BatchError, Error, Float, batch_kernel, influence_moment, influence_moment_batch,
    influence_reaction_a, influence_reaction_a_batch, influence_reaction_b,
    influence_reaction_b_batch, influence_shear, influence_shear_batch,
};

type Out<T> = Result<T, Error>;
type Batch2<T> = fn(&[T], &[T], &mut [Out<T>]) -> Result<(), BatchError>;
type Batch3<T> = fn(&[T], &[T], &[T], &mut [Out<T>]) -> Result<(), BatchError>;

fn same<T: Float>(a: &Out<T>, b: &Out<T>) -> bool {
    match (a, b) {
        (Ok(x), Ok(y)) => x.to_f64().to_bits() == y.to_f64().to_bits(),
        (Err(x), Err(y)) => x == y,
        _ => false,
    }
}

/// Columns of inputs for `name`: the fixture rows, then `extra` copies of the first row. The
/// fixture rows are read through `common::replay`, which also checks them against the scalar
/// function.
fn columns<T: Float>(
    name: &str,
    arity: usize,
    extra: usize,
    scalar: impl Fn(&[T]) -> Out<T>,
) -> Vec<Vec<T>> {
    let cols = RefCell::new(vec![Vec::new(); arity]);
    common::replay::<T, _>(name, "value", |c, _| {
        for (col, v) in cols.borrow_mut().iter_mut().zip(c) {
            col.push(*v);
        }
        scalar(c).map(|v| vec![v])
    });
    let mut cols = cols.into_inner();
    for c in &mut cols {
        let first = c[0];
        c.extend(core::iter::repeat_n(first, extra));
    }
    cols
}

fn check2<T: Float>(name: &str, scalar: fn(T, T) -> Out<T>, batch: Batch2<T>) {
    for extra in [0, 1, 63, 64, 65, 200] {
        let c = columns::<T>(name, 2, extra, |c| scalar(c[0], c[1]));
        let mut out = vec![Err(Error::NoValue { reason: "x" }); c[0].len()];
        batch(&c[0], &c[1], &mut out).unwrap();
        for (k, o) in out.iter().enumerate() {
            assert!(same(o, &scalar(c[0][k], c[1][k])), "{name} lane {k}");
        }
    }
    // Empty input and a bad lane among good lanes.
    let mut none: [Out<T>; 0] = [];
    batch(&[], &[], &mut none).unwrap();
    let nan = T::from_f64(f64::NAN);
    let inf = T::from_f64(f64::INFINITY);
    let span = [T::from_f64(4.0); 3];
    let x = [T::from_f64(1.0), nan, inf];
    let mut out = vec![Ok(T::ZERO); 3];
    batch(&span, &x, &mut out).unwrap();
    assert!(out[0].is_ok() && out[1].is_err() && out[2].is_err());
    for k in 0..3 {
        assert!(same(&out[k], &scalar(span[k], x[k])));
    }
    // Length errors write nothing.
    let mut out = vec![Ok(T::ONE); 3];
    let before = out.clone();
    assert_eq!(
        batch(&span, &x[..2], &mut out),
        Err(BatchError::LengthMismatch {
            name: "load_x",
            expected: 3,
            found: 2
        })
    );
    assert_eq!(
        batch(&span, &x, &mut out[..2]),
        Err(BatchError::LengthMismatch {
            name: "out",
            expected: 3,
            found: 2
        })
    );
    assert_eq!(out, before);
}

fn check3<T: Float>(name: &str, scalar: fn(T, T, T) -> Out<T>, batch: Batch3<T>) {
    for extra in [0, 1, 63, 64, 65, 200] {
        let c = columns::<T>(name, 3, extra, |c| scalar(c[0], c[1], c[2]));
        let mut out = vec![Err(Error::NoValue { reason: "x" }); c[0].len()];
        batch(&c[0], &c[1], &c[2], &mut out).unwrap();
        for (k, o) in out.iter().enumerate() {
            assert!(
                same(o, &scalar(c[0][k], c[1][k], c[2][k])),
                "{name} lane {k}"
            );
        }
    }
    let nan = T::from_f64(f64::NAN);
    let inf = T::from_f64(f64::INFINITY);
    let span = [T::from_f64(4.0); 3];
    let sec = [T::from_f64(1.0); 3];
    let x = [T::from_f64(2.0), nan, inf];
    let mut out = vec![Ok(T::ZERO); 3];
    batch(&span, &sec, &x, &mut out).unwrap();
    assert!(out[0].is_ok() && out[1].is_err() && out[2].is_err());
    for k in 0..3 {
        assert!(same(&out[k], &scalar(span[k], sec[k], x[k])));
    }
    let mut out = vec![Ok(T::ONE); 3];
    let before = out.clone();
    assert_eq!(
        batch(&span, &sec[..1], &x, &mut out),
        Err(BatchError::LengthMismatch {
            name: "section",
            expected: 3,
            found: 1
        })
    );
    assert_eq!(
        batch(&span, &sec, &x[..2], &mut out),
        Err(BatchError::LengthMismatch {
            name: "load_x",
            expected: 3,
            found: 2
        })
    );
    assert_eq!(
        batch(&span, &sec, &x, &mut out[..2]),
        Err(BatchError::LengthMismatch {
            name: "out",
            expected: 3,
            found: 2
        })
    );
    assert_eq!(out, before);
}

#[test]
fn kernel_is_scalar() {
    assert_eq!(batch_kernel(), "scalar");
}

#[test]
fn reaction_a_batch() {
    check2::<f64>(
        "influence_reaction_a",
        influence_reaction_a,
        influence_reaction_a_batch,
    );
    check2::<f32>(
        "influence_reaction_a",
        influence_reaction_a,
        influence_reaction_a_batch,
    );
}

#[test]
fn reaction_b_batch() {
    check2::<f64>(
        "influence_reaction_b",
        influence_reaction_b,
        influence_reaction_b_batch,
    );
    check2::<f32>(
        "influence_reaction_b",
        influence_reaction_b,
        influence_reaction_b_batch,
    );
}

#[test]
fn shear_batch() {
    check3::<f64>("influence_shear", influence_shear, influence_shear_batch);
    check3::<f32>("influence_shear", influence_shear, influence_shear_batch);
}

#[test]
fn moment_batch() {
    check3::<f64>("influence_moment", influence_moment, influence_moment_batch);
    check3::<f32>("influence_moment", influence_moment, influence_moment_batch);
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
