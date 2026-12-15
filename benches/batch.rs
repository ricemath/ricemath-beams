//! Benchmark of the batch functions. No harness and no dependency.
//!
//! For each function and each size it prints one line:
//! `function n kernel loop_ns batch_ns` (nanoseconds for each element, best of five runs).
//! Build with `RICEMATH_BEAMS_FORCE_SCALAR=1` for the scalar kernel.
use core::hint::black_box;
use ricemath_beams::{
    batch_kernel, influence_moment, influence_moment_batch, influence_reaction_a,
    influence_reaction_a_batch, influence_reaction_b, influence_reaction_b_batch, influence_shear,
    influence_shear_batch,
};
use std::io::Write;
use std::time::Instant;

const SIZES: [usize; 3] = [64, 1_000, 100_000];
const TOTAL: usize = 4_000_000;

fn best_ns(n: usize, mut run: impl FnMut()) -> f64 {
    let reps = (TOTAL / n).max(1);
    let mut best = f64::MAX;
    for _ in 0..5 {
        let start = Instant::now();
        for _ in 0..reps {
            run();
        }
        let ns = start.elapsed().as_secs_f64() * 1e9;
        let each = ns / f64::from(u32::try_from(reps * n).unwrap_or(u32::MAX));
        best = best.min(each);
    }
    best
}

fn main() -> std::io::Result<()> {
    let mut out = std::io::stdout().lock();
    let kernel = batch_kernel();
    for n in SIZES {
        let span = vec![10.0_f64; n];
        let load: Vec<f64> = (0..n)
            .map(|k| 0.5 + f64::from(u32::try_from(k % 19).unwrap_or(0)) * 0.5)
            .collect();
        let section = vec![4.0_f64; n];
        let mut res = vec![Ok(0.0_f64); n];
        let rows = [
            (
                "influence_reaction_a",
                best_ns(n, || {
                    for ((s, x), r) in span.iter().zip(&load).zip(res.iter_mut()) {
                        *r = influence_reaction_a(black_box(*s), black_box(*x));
                    }
                    black_box(&res);
                }),
                best_ns(n, || {
                    let _ = influence_reaction_a_batch(black_box(&span), &load, &mut res);
                    black_box(&res);
                }),
            ),
            (
                "influence_reaction_b",
                best_ns(n, || {
                    for ((s, x), r) in span.iter().zip(&load).zip(res.iter_mut()) {
                        *r = influence_reaction_b(black_box(*s), black_box(*x));
                    }
                    black_box(&res);
                }),
                best_ns(n, || {
                    let _ = influence_reaction_b_batch(black_box(&span), &load, &mut res);
                    black_box(&res);
                }),
            ),
            (
                "influence_shear",
                best_ns(n, || {
                    for (((s, c), x), r) in span.iter().zip(&section).zip(&load).zip(res.iter_mut())
                    {
                        *r = influence_shear(black_box(*s), black_box(*c), black_box(*x));
                    }
                    black_box(&res);
                }),
                best_ns(n, || {
                    let _ = influence_shear_batch(black_box(&span), &section, &load, &mut res);
                    black_box(&res);
                }),
            ),
            (
                "influence_moment",
                best_ns(n, || {
                    for (((s, c), x), r) in span.iter().zip(&section).zip(&load).zip(res.iter_mut())
                    {
                        *r = influence_moment(black_box(*s), black_box(*c), black_box(*x));
                    }
                    black_box(&res);
                }),
                best_ns(n, || {
                    let _ = influence_moment_batch(black_box(&span), &section, &load, &mut res);
                    black_box(&res);
                }),
            ),
        ];
        for (name, scalar_loop, batch) in rows {
            writeln!(out, "{name} {n} {kernel} {scalar_loop:.2} {batch:.2}")?;
        }
    }
    Ok(())
}
