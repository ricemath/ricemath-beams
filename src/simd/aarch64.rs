//! NEON influence kernels. Each vector follows the scalar arithmetic order.
use crate::batch::kernel::Op;
use crate::float::Float;
use crate::input::{Error, check_position, check_positive, value};
use core::arch::aarch64::{
    vbslq_f32, vbslq_f64, vcleq_f32, vcleq_f64, vdivq_f32, vdivq_f64, vld1q_f32, vld1q_f64,
    vmulq_f32, vmulq_f64, vnegq_f32, vnegq_f64, vst1q_f32, vst1q_f64, vsubq_f32, vsubq_f64,
};

pub(crate) fn lanes<T: Float>(
    op: Op,
    a: &[T],
    b: &[T],
    c: Option<&[T]>,
    out: &mut [Result<T, Error>],
) -> usize {
    if T::MANTISSA_DIGITS == 24 {
        packed32(op, a, b, c, out)
    } else {
        packed64(op, a, b, c, out)
    }
}
macro_rules! packed {
    ($pack:ident, $calc:ident, $t:ty, $n:literal, $load:ident, $store:ident,
     $sub:ident, $div:ident, $mul:ident, $cmp:ident, $blend:ident, $neg:ident) => {
        fn $pack<T: Float>(
            op: Op,
            a: &[T],
            b: &[T],
            c: Option<&[T]>,
            out: &mut [Result<T, Error>],
        ) -> usize {
            let n = a.len() / $n * $n;
            for (index, (spans, slots)) in
                a.chunks_exact($n).zip(out.chunks_exact_mut($n)).enumerate()
            {
                let base = index * $n;
                let mut av = [1.0; $n];
                let mut bv = [0.0; $n];
                let mut cv = [0.0; $n];
                for (j, (span, slot)) in spans.iter().zip(slots.iter_mut()).enumerate() {
                    let load = b.get(base + j).copied().unwrap_or(T::ZERO);
                    let section = c.and_then(|s| s.get(base + j)).copied().unwrap_or(T::ZERO);
                    *slot = check_positive("span", *span).and_then(|()| {
                        if c.is_some() {
                            check_position("section", section, *span)?;
                        }
                        check_position("load_x", load, *span)?;
                        Ok(T::ZERO)
                    });
                    if slot.is_ok() {
                        if let (Some(x), Some(y), Some(z)) =
                            (av.get_mut(j), bv.get_mut(j), cv.get_mut(j))
                        {
                            *x = <$t as Float>::from_f64(span.to_f64());
                            *y = <$t as Float>::from_f64(load.to_f64());
                            *z = <$t as Float>::from_f64(section.to_f64());
                        }
                    }
                }
                // SAFETY: NEON is available on ARM64. All arrays have a full vector.
                let values = unsafe { $calc(op, &av, &bv, &cv) };
                for (slot, v) in slots.iter_mut().zip(values) {
                    if slot.is_ok() {
                        *slot = value(T::from_f64(f64::from(v)));
                    }
                }
            }
            n
        }
        #[target_feature(enable = "neon")]
        unsafe fn $calc(op: Op, a: &[$t; $n], b: &[$t; $n], c: &[$t; $n]) -> [$t; $n] {
            // SAFETY: The arrays hold a full vector; unaligned loads permit any alignment.
            let x = unsafe { $load(a.as_ptr()) };
            // SAFETY: The array holds a full vector.
            let y = unsafe { $load(b.as_ptr()) };
            // SAFETY: The array holds a full vector.
            let z = unsafe { $load(c.as_ptr()) };
            let v = match op {
                Op::A => $div($sub(x, y), x),
                Op::B => $div(y, x),
                Op::Shear => {
                    let left = $neg($div(y, x));
                    let right = $div($sub(x, y), x);
                    $blend($cmp(y, z), left, right)
                }
                Op::Moment => {
                    let left = $mul(y, $div($sub(x, z), x));
                    let right = $mul(z, $div($sub(x, y), x));
                    $blend($cmp(y, z), left, right)
                }
            };
            let mut result = [0.0; $n];
            // SAFETY: The output array has room for a full vector and does not alias inputs.
            unsafe { $store(result.as_mut_ptr(), v) };
            result
        }
    };
}
packed!(
    packed32, calc32, f32, 4, vld1q_f32, vst1q_f32, vsubq_f32, vdivq_f32, vmulq_f32, vcleq_f32,
    vbslq_f32, vnegq_f32
);
packed!(
    packed64, calc64, f64, 2, vld1q_f64, vst1q_f64, vsubq_f64, vdivq_f64, vmulq_f64, vcleq_f64,
    vbslq_f64, vnegq_f64
);
