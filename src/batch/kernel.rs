//! The lane kernels of the batch functions. Each lane calls the scalar function, so the bits
//! and the errors are the same as the scalar result. The kernel works in chunks of at most
//! [`LANES`] lanes on the stack.

use crate::float::Float;
use crate::input::Error;

/// The most lanes in one chunk.
pub(super) const LANES: usize = 64;

/// The name of the lane kernel in use.
pub(super) const fn name() -> &'static str {
    "scalar"
}

fn filler<T: Float>() -> Result<T, Error> {
    Err(Error::NoValue { reason: "unset" })
}

/// Runs `f` on each lane of two input slices. The slices have the same length.
pub(super) fn lanes2<T: Float>(
    a: &[T],
    b: &[T],
    out: &mut [Result<T, Error>],
    f: fn(T, T) -> Result<T, Error>,
) {
    let chunks = a
        .chunks(LANES)
        .zip(b.chunks(LANES))
        .zip(out.chunks_mut(LANES));
    for ((ca, cb), co) in chunks {
        let mut buf = [filler::<T>(); LANES];
        for (slot, (x, y)) in buf.iter_mut().zip(ca.iter().zip(cb)) {
            *slot = f(*x, *y);
        }
        for (dst, src) in co.iter_mut().zip(buf) {
            *dst = src;
        }
    }
}

/// Runs `f` on each lane of three input slices. The slices have the same length.
pub(super) fn lanes3<T: Float>(
    a: &[T],
    b: &[T],
    c: &[T],
    out: &mut [Result<T, Error>],
    f: fn(T, T, T) -> Result<T, Error>,
) {
    let chunks = a
        .chunks(LANES)
        .zip(b.chunks(LANES))
        .zip(c.chunks(LANES))
        .zip(out.chunks_mut(LANES));
    for (((ca, cb), cc), co) in chunks {
        let mut buf = [filler::<T>(); LANES];
        for (slot, ((x, y), z)) in buf.iter_mut().zip(ca.iter().zip(cb).zip(cc)) {
            *slot = f(*x, *y, *z);
        }
        for (dst, src) in co.iter_mut().zip(buf) {
            *dst = src;
        }
    }
}
