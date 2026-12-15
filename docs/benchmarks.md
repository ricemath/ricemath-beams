# Benchmarks of the batch functions

This document gives the time of each batch function with `f64`.
Each cell is nanoseconds for each element. A smaller number is faster.

- Loop: a loop over the scalar function.
- Scalar kernel: the batch function, built with `RICEMATH_BEAMS_FORCE_SCALAR=1`.
- SIMD kernel: the batch function, built with the feature `simd` (kernel `avx2` here).

| function | elements | loop | scalar kernel | simd kernel |
|---|---|---|---|---|
| influence_reaction_a | 64 | 12.13 | 17.97 | 21.45 |
| influence_reaction_b | 64 | 10.63 | 12.80 | 16.61 |
| influence_shear | 64 | 20.25 | 19.56 | 23.77 |
| influence_moment | 64 | 18.53 | 18.19 | 25.46 |
| influence_reaction_a | 1000 | 12.63 | 14.21 | 17.31 |
| influence_reaction_b | 1000 | 13.68 | 11.85 | 17.60 |
| influence_shear | 1000 | 19.05 | 15.71 | 19.86 |
| influence_moment | 1000 | 16.43 | 19.18 | 21.36 |
| influence_reaction_a | 100000 | 10.11 | 12.59 | 16.74 |
| influence_reaction_b | 100000 | 9.53 | 11.35 | 16.28 |
| influence_shear | 100000 | 16.07 | 15.92 | 21.07 |
| influence_moment | 100000 | 17.18 | 15.60 | 25.79 |

## Set-up

- Processor family: Intel Xeon E5 v4 (Broadwell), x86-64 with AVX2.
- Compiler: rustc 1.100.1 (20ddd0171 2026-11-25), `bench` profile.
- Each value is the best of five runs. Other work ran on the machine, so small differences are noise.
- The NEON kernel is not measured here. No ARM64 processor was in use.

## Result

The SIMD kernel is not faster than the scalar code here.
In this run it is slower than the loop for every function and size.
The gain that we expected did not appear.
The results have the same bits in all three forms. Speed is the only difference.
The cause is not yet known. Part of the cost is the copy of each lane into a result.

## Command to repeat

```sh
cargo bench --features simd --bench batch
RICEMATH_BEAMS_FORCE_SCALAR=1 cargo bench --features simd --bench batch
```

Each line of output is: function, elements, kernel, loop, batch.
Use the first command for the loop and SIMD columns. Use the second for the scalar kernel column.
