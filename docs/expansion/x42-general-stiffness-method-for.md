# x42: general stiffness method for continuous beams

## Status

| Function or type | Status |
|---|---|
| Three-moment equation: `continuous_span_ends`, `continuous_at`, `continuous::continuous_extremes` | already present |
| General stiffness method: `stiffness::stiffness_solve`, `stiffness::stiffness_at` | built |

Before this task, a name search of `src/` found no stiffness method. `PLAN.md` puts it in release 0.2.
No recorded decision or licence forbids it.

## New public items (module `ricemath_beams::stiffness`, not re-exported at the root)

```rust
pub enum NodeSupport { Free, Pinned, Fixed }

pub struct StiffnessSpan<'a, T> { pub length: T, pub e: T, pub i: T, pub loads: &'a [Load<T>] }

pub struct SpanSolution<T> {
    pub ends: Reactions<T>,
    pub deflection_a: T, pub slope_a: T,
    pub deflection_b: T, pub slope_b: T,
}

pub fn stiffness_solve<T: Float, const N: usize>(
    spans: &[StiffnessSpan<'_, T>; N],
    supports: &[NodeSupport],          // N + 1 entries
) -> Result<[SpanSolution<T>; N], Error>

pub fn stiffness_at<T: Float, const N: usize>(
    spans: &[StiffnessSpan<'_, T>; N],
    supports: &[NodeSupport],
    span: usize,
    x: T,                              // from the left node of the span
) -> Result<Response<T>, Error>
```

Units, valid range, errors, citation and an example are in the rustdoc of each item. The signs are S1 to S7
of `PLAN.md`. A port must keep the order of the checks: spans, support count, mechanism, `span`, `x`.

The Excel Office.js add-in (`STIFFNESS_SOLVE`, `STIFFNESS_AT` in `excel/src/functions.ts`; ranges: spans N-by-3 length, e, i; supports N+1 codes 0 free, 1 pinned, 2 fixed; loads rows of span index, kind, then the load values) also has both.

The C library (`rm_beams_stiffness_*`) and the JavaScript/TypeScript wrapper (`beams.stiffness`) have both
functions for 1 to 16 spans; MATLAB/Octave (`ricemath.beams.stiffness_solve`, `stiffness_at`) has both as well.

The Python package (`pyrmathbeams.stiffness_solve`, `stiffness_at`, `_f32`; ctypes and pyo3) also has both.

The Ada crate (`Ricemath_Beams.Stiffness`, native code, `Stiffness_Solve` and `Stiffness_At`) and the Perl
module (`stiffness_solve`, `stiffness_at`, `_f32`; FFI over the C library, 1 to 16 spans) also have both.

The Go module (`go/stiffness.go`: `StiffnessSolve`, `StiffnessAt`, `NodeSupport`, `StiffnessSpan`, `SpanSolution`) also has both, on slices instead of const-generic arrays. `go/stiffness_test.go` replays `tests/data/stiffness.tsv` in `float64` and `float32`.

## Method

The direct stiffness method with the cubic element of an Euler-Bernoulli span. Only one method is built: the
force method and the stiffness method give the same exact result for this beam model. The loads enter through
the fixed-end values of `LoadedBeam` (`Supports::FixedFixed`). No data table is used.

## Reference values

`tools/oracle/gen_stiffness.py` (mpmath, 80 digits) writes `tests/data/stiffness.tsv`: 6 cases, 75 positions.
It does not use the stiffness method: it solves the four integration constants of every span from the node
conditions, and it integrates the loads numerically. `tests/stiffness.rs` replays the file in `f64` and `f32`,
checks the two-equal-span table values and compares with the three-moment equation.

## Left out

| Item | Reason |
|---|---|
| Elastic supports and support settlements | `PLAN.md` lists them as later work; not named by this task |
| Stiffness that changes inside one span | later work in `PLAN.md`; split the span at a free node for steps |
| Frames, trusses, axial force, shear deformation (Timoshenko) | outside a continuous Euler-Bernoulli beam |
| Couple or force given at a node | give it as a load at the end of one adjacent span |
| Extreme values | not named by this task |
| `spec/*.yaml` for the new items | `tools/check_specs.py` accepts specs only for its fixed module list; that tool is not in the scope of this task |
| Fixtures in `tests/fixtures/` | that folder belongs to `gen_fixtures.py`; the values are in `tests/data/` |
| Excel XLL (`excel-xll/`) | not built; later task |
| Ports other than C, wasm, MATLAB/Octave, Excel Office.js, Python, Ada, Perl and Go | later tasks |
