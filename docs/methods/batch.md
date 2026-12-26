# Methods: batch functions (src/batch.rs)

The `influence_*_batch` functions are bulk forms of the plain influence functions and have a `same-as`
entry. Only `batch_kernel` has its own section.

## batch_kernel

### Definition

Returns the name of the kernel that the batch functions use: `"avx2"` (feature `simd` and `std`, x86_64,
the CPU reports AVX2, and `RICEMATH_BEAMS_FORCE_SCALAR` was not set at build time), `"neon"` (feature `simd`,
aarch64, the same variable not set) or `"scalar"` in every other case. It does no calculation and has no
error. The choice is made in `src/batch/kernel.rs`, function `name`.
