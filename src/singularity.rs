//! The singularity (Macaulay) function `<x - a>^n`, the helper of the superposition engine.
//!
//! Design point B7 and sign rule S4 (`PLAN.md`): `<x - a>^n` is 0 for `x < a` and
//! `(x - a)^n` for `x >= a`; for `n = 0` it is 1 for `x >= a`. So a quantity at the position
<<<<<<< HEAD
//! of a force or a couple takes the value on the right side. The superposition engine
//! uses this crate-internal helper.
=======
//! of a force or a couple takes the value on the right side. The helper is crate-internal.
>>>>>>> origin/dev-001

use crate::float::Float;

/// `<x - a>^n`: 0 for `x < a` (and for a NaN), else `(x - a)^n` (1 for `n = 0`).
pub(crate) fn bracket<T: Float>(x: T, a: T, n: u32) -> T {
    if x >= a {
        let u = x - a;
        let mut r = T::ONE;
        for _ in 0..n {
            r = r * u;
        }
        r
    } else {
        T::ZERO
    }
}

#[cfg(test)]
mod tests {
    use super::bracket;

    #[test]
    fn values() {
        assert_eq!(bracket(1.0_f64, 2.0, 0), 0.0);
        assert_eq!(bracket(1.0_f64, 2.0, 3), 0.0);
        // The value at the load position is the value on the right side.
        assert_eq!(bracket(2.0_f64, 2.0, 0), 1.0);
        assert_eq!(bracket(2.0_f64, 2.0, 1), 0.0);
        assert_eq!(bracket(3.5_f64, 2.0, 0), 1.0);
        assert_eq!(bracket(3.5_f64, 2.0, 1), 1.5);
        assert_eq!(bracket(4.0_f32, 2.0, 3), 8.0);
        assert_eq!(bracket(f64::NAN, 2.0, 2), 0.0);
    }
}
