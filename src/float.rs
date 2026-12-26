//! The float trait of the crate: the operations that the formulas need, for `f32` and `f64`.
//!
//! Design point B1 (`PLAN.md`): the trait is sealed, so only `f32` and `f64` implement it.
//! The square root goes through the crate `libm`, so a function gives the same bits on every
//! platform. The formulas of the crate need no other function of a math library.

use core::fmt::{Debug, Display};
use core::ops::{Add, Div, Mul, Neg, Sub};

pub(crate) mod private {
    pub trait Sealed {}
    impl Sealed for f32 {}
    impl Sealed for f64 {}
}

/// A binary floating-point type that the functions accept: `f32` or `f64`.
///
/// The trait is sealed: other crates cannot implement it.
pub trait Float:
    Copy
    + Debug
    + Display
    + PartialOrd
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Neg<Output = Self>
    + private::Sealed
    + num_core::measured::MeasuredFloat
{
    /// 0.
    const ZERO: Self;
    /// 1.
    const ONE: Self;
    /// The machine epsilon (the distance from 1 to the next larger value).
    const EPSILON: Self;
    /// The largest finite value.
    const MAX: Self;
    /// The number of significand bits, the hidden bit included (24 or 53).
    const MANTISSA_DIGITS: u32;

    /// The value nearest to `v`.
    fn from_f64(v: f64) -> Self;
    /// The value as `f64` (exact).
    fn to_f64(self) -> f64;
    /// The absolute value.
    #[must_use]
    fn abs(self) -> Self;
    /// The square root (libm).
    #[must_use]
    fn sqrt(self) -> Self;
    /// True for NaN.
    fn is_nan(self) -> bool;
    /// True when the value is neither infinite nor NaN.
    fn is_finite(self) -> bool;
}

macro_rules! impl_float {
    ($t:ty, $bits:ty, $sqrt:path, $from:item, $this:ident, $to:expr) => {
        impl Float for $t {
            const ZERO: Self = 0.0;
            const ONE: Self = 1.0;
            const EPSILON: Self = <$t>::EPSILON;
            const MAX: Self = <$t>::MAX;
            const MANTISSA_DIGITS: u32 = <$t>::MANTISSA_DIGITS;

            $from
            #[inline]
            fn to_f64($this) -> f64 {
                $to
            }
            #[inline]
            fn abs(self) -> Self {
                <$t>::from_bits(self.to_bits() & !(1 << (<$bits>::BITS - 1)))
            }
            #[inline]
            fn sqrt(self) -> Self {
                $sqrt(self)
            }
            #[inline]
            fn is_nan(self) -> bool {
                <$t>::is_nan(self)
            }
            #[inline]
            fn is_finite(self) -> bool {
                <$t>::is_finite(self)
            }
        }
    };
}

impl_float!(
    f32,
    u32,
    libm::sqrtf,
    #[inline]
    #[expect(
        clippy::cast_possible_truncation,
        reason = "Float::from_f64 requires native f64-to-f32 rounding; precision loss is intentional"
    )]
    fn from_f64(v: f64) -> Self {
        v as f32
    },
    self,
    f64::from(self)
);
impl_float!(
    f64,
    u64,
    libm::sqrt,
    #[inline]
    fn from_f64(v: f64) -> Self {
        v
    },
    self,
    self
);

#[cfg(test)]
mod tests {
    use super::Float;

    #[test]
    fn libm_functions_are_used() {
        assert_eq!(Float::sqrt(4.0_f64), 2.0);
        assert_eq!(Float::sqrt(9.0_f32), 3.0);
        assert_eq!(Float::abs(-0.0_f64).to_bits(), 0);
        assert_eq!(Float::abs(-2.5_f32), 2.5);
    }

    #[test]
    fn conversions_and_flags() {
        assert_eq!(<f32 as Float>::from_f64(0.1).to_bits(), 0.1_f32.to_bits());
        assert_eq!(Float::to_f64(0.5_f32).to_bits(), 0.5_f64.to_bits());
        assert!(Float::is_nan(f64::NAN));
        assert!(!Float::is_finite(f32::INFINITY));
        assert_eq!(<f64 as Float>::MANTISSA_DIGITS, 53);
        assert_eq!(<f32 as Float>::MAX.to_bits(), f32::MAX.to_bits());
        assert_eq!(
            (<f64 as Float>::ZERO + <f64 as Float>::ONE).to_bits(),
            1.0_f64.to_bits()
        );
        assert_eq!(<f32 as Float>::EPSILON.to_bits(), f32::EPSILON.to_bits());
    }
}
