//! Dispatch and scalar tails for the influence batch kernels.
use crate::float::Float;
use crate::influence::{
    influence_moment, influence_reaction_a, influence_reaction_b, influence_shear,
};
use crate::input::Error;
#[derive(Clone, Copy)]
pub(crate) enum Op {
    A,
    B,
    Shear,
    Moment,
}
pub(super) fn name() -> &'static str {
    #[cfg(all(feature = "simd", feature = "std", target_arch = "x86_64"))]
    if option_env!("RICEMATH_BEAMS_FORCE_SCALAR").is_none() && std::is_x86_feature_detected!("avx2")
    {
        return "avx2";
    }
    "scalar"
}
pub(super) fn lanes<T: Float>(
    op: Op,
    a: &[T],
    b: &[T],
    c: Option<&[T]>,
    out: &mut [Result<T, Error>],
) {
    #[cfg(not(all(feature = "simd", target_arch = "x86_64")))]
    let done = 0;
    #[cfg(all(feature = "simd", target_arch = "x86_64"))]
    let mut done = 0;
    #[cfg(all(feature = "simd", target_arch = "x86_64"))]
    if name() == "avx2" {
        done = crate::x86_64::lanes(op, a, b, c, out);
    }
    for (k, ((x, y), slot)) in a.iter().zip(b).zip(out).enumerate().skip(done) {
        let section = c.and_then(|s| s.get(k)).copied().unwrap_or(T::ZERO);
        *slot = match op {
            Op::A => influence_reaction_a(*x, *y),
            Op::B => influence_reaction_b(*x, *y),
            Op::Shear => influence_shear(*x, section, *y),
            Op::Moment => influence_moment(*x, section, *y),
        };
    }
}
