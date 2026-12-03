# PLAN: ricemath-beams

Status 2026-12-01: all rows of release 0.1 are done. Version 0.1.0 is ready for the owner, who performs
the first publish using `docs/release-checklist-0.1.md`.
Nothing is published. Plan source: the owner's `ricemathplan` directory
(domains/struct-structural-architectural.md row STRUCT-2, 08-owner-decisions.md,
14-citations-and-validation.md).

## Scope of release 0.1

Closed-form analysis of Euler-Bernoulli beams with a constant stiffness `E I`, for `f32` and `f64` through a
sealed `Float` trait. The crate has no units: the caller gives lengths, forces, `e` and `i` in one consistent
unit system.

- Results: shear `V`, bending moment `M`, slope and deflection at a position `x` (`Response`); the support
  reactions (`Reactions`); the largest moment and the largest deflection, each with its position (`Extremes`).
- Simply supported span: point force at any position and full uniform load (seed); partial uniform load,
  triangular load, applied couple, end moments.
- Cantilever: point force at any position, full uniform load, couple at the free end, partial uniform load,
  triangular load.
- Span fixed at each end: point force at any position, full uniform load.
- Propped cantilever (fixed at the left end, simple support at the right end): point force, full uniform load.
- Span with one overhang: point force at the free end, uniform load on the full length.
- Superposition engine `LoadedBeam`: a caller slice of loads (point force, couple, distributed load with a
  straight line between two positions) on one span with a named support pair (simple-simple, fixed-free,
  fixed-fixed, fixed-simple), evaluated with singularity functions. The closed-form types are its test
  partners.
- Influence lines of a simply supported span: the two reactions, the shear at a section, the moment at a
  section.
- Moving loads: a caller slice of axle loads and a slice of spacings; the largest moment at a given section
  and the absolute largest moment of the span.
- Continuous beam of N spans by the three-moment equation, with a const generic span count: a uniform load and
  one point force in each span.
- Extreme values: a closed form where one exists (trait `ClosedFormExtremes`); for the other types a bounded
  search (`search_extremes`).

Owner rules: licence `MIT OR Apache-2.0`, copyright holder Kevin J. Rice; all math that is not exact in IEEE
754 arithmetic through `libm` (this crate needs only the square root); `no_std` with the default feature
`std`; no allocation; no unsafe code; `publish = false` until the owner publishes; no dependency on another
ricemath crate. The caller gives `e` and `i` as numbers: the section properties are the work of
`ricemath-sections` (plan row STRUCT-1), and this crate does not use that crate.

Adjustments to the recommended scope, after a read of the plan:

- The plan row STRUCT-2 names "continuous beams by stiffness method". Release 0.1 has the three-moment
  equation (simple supports, uniform load and one point force in each span). The general stiffness method is
  release 0.2.
- Release 0.1 has 14 function rows (11 of them with no dependency), not 6 to 9: one module for each row, with
  two beam types at most, keeps each row below the limit of 400 lines (the test file of a row counts).
- There is no independent package route: no other beam library was read or run (the plan row forbids the
  source of `pycba`). Route S is an independent calculation inside the generator (design point B12).
- A trait `Beam` is added, so that one test helper and the search work for every beam type.
- `search_extremes` gets the positions of the applied couples from the caller (a slice), because the moment
  has a jump there.
- The extreme values of a continuous beam are not in 0.1.
- The overhang types have one overhang, at the right end. An axle load is at least 0.

## Sign rules

The rules are the same in every function. `README.md` and the crate doc repeat them.

| # | Rule |
|---|---|
| S1 | `x` is measured from the left end of the beam, `0 <= x <= length`. |
| S2 | A positive point force `p` and a positive distributed load `w` act downward. A positive applied couple `m` acts clockwise. |
| S3 | A support force (`force_a`, `force_b`) is positive upward. |
| S4 | The shear force `V` at a section is the sum of the upward forces on the left of the section, so `dM/dx = V` and `dV/dx = -w`. A force at the section counts: at a point force, `V` is the value on the right side. The support force at the right end of the beam does not count: `V` at the right end is the value just left of that support. An applied force at the right end counts. |
| S5 | A positive bending moment `M` is a sagging moment (tension at the bottom). A couple at the section counts: at a couple, `M` is the value on the right side. Two types define the moment at the right end directly: `SimpleEndMoments` (`M = mb`) and `CantileverEndCouple` (`M = -m`). `moment_a` and `moment_b` of `Reactions` are the bending moment of the beam at a fixed support (a downward load gives a negative value); they are 0 at a simple support and at a free end. |
| S6 | A positive deflection is upward, and `E I * deflection'' = M`. A downward load on a simple span gives a negative deflection. |
| S7 | The slope is the derivative of the deflection (radians, small angles; positive counterclockwise). |

## Design points

| # | Point |
|---|---|
| B1 | A sealed trait `Float`, for `f32` and `f64` only: the four operations, `abs`, `sqrt` (through `libm`), conversions, `EPSILON`, `MAX`. The formulas need no other function. |
| B2 | One small checked type for each load case (`SimplePoint`, `SimpleUniform`, ...). The constructor `new` checks the inputs, so a value of the type is always valid. The trait `Beam<T>` has `length`, `reactions` and `at(x, e, i)`. The trait `ClosedFormExtremes<T>` has `extremes(e, i)`; only a type with a closed form for its extreme values implements it. |
| B3 | `Error` (`#[non_exhaustive]`, `Display`, `core::error::Error`): `InvalidInput { name, reason }`, `LengthMismatch { name, expected, found }`, `NoValue { reason }`. |
| B4 | Results: `Response { shear, moment, slope, deflection }`; `Reactions { force_a, force_b, moment_a, moment_b }` (A is the support at `x = 0`, B is the second support; a field that the beam does not have is 0); `Extremes { moment, deflection }` with `Extreme { value, x }`. Every field of a result is finite, or the function returns `NoValue`. |
| B5 | The f32 rule. No closed-form type forms `L^3`, `L^4` or `E * I`. A formula computes ratios (`x / L`, `a / L`, `(L - a) / L`) and one shape value for each quantity, and multiplies the shape value by a factor: force `F` (a point force, or `w * L`), moment `F * L`, slope `((F * L) / e) * (L / i)`, deflection `slope factor * L`; from a couple `m`: force `m / L`, moment `m`, slope `(m / e) * (L / i)`. So a span of 1e10 does not overflow `f32` when the result is finite; when a result is not finite, the function returns `NoValue`. Where a product form exists, a formula has no difference of large terms: the textbook form with `L^2 - b^2 - x^2` loses all digits for a force near a support, and the generator checks that this form fails rows of the fixture. |
| B6 | Extreme values: the value with the largest absolute value; it keeps its sign; a tie gives the smaller `x`; the value on each side of an applied couple counts. |
| B7 | Superposition engine `LoadedBeam`. Each load gives four terms at `x`, with the singularity function `<x - a>^n` (0 for `x < a`, 1 for `n = 0` and `x >= a`). Point force `p` at `a`: `p <x-a>^0`, `p <x-a>^1`, `p <x-a>^2 / 2`, `p <x-a>^3 / 6`. Couple `m` at `a`: `0`, `-m <x-a>^0`, `-m <x-a>^1`, `-m <x-a>^2 / 2`. Distributed load from `a1` to `a2`: the integrals of the load line from `a1` to `min(x, a2)`, continued right of `a2` as a force and a moment at `a2`. With the sums `LV, LM, LT, LD` of the terms: `V = RA - LV`, `M = MA + RA x - LM`, `E I slope = T0 + MA x + RA x^2 / 2 - LT`, `E I deflection = T0 x + MA x^2 / 2 + RA x^3 / 6 - LD`. `RA`, `MA` and `T0` come from the sums at `x = L`: simple-simple `RA = LM / L`, `MA = 0`, `T0 = (LD - RA L^3 / 6) / L`; fixed-free `RA = LV`, `MA = LM - LV L`, `T0 = 0`; fixed-fixed `RA = (6 LT L - 12 LD) / L^3`, `MA = LT / L - RA L / 2`, `T0 = 0`; fixed-simple `RA = 3 (LM L^2 / 2 - LD) / L^3`, `MA = LM - RA L`, `T0 = 0`. The engine divides by `e` and then by `i`. It works with the plain terms (it forms `x^3` and `L^3`), so it reaches the limit of `f32` before a closed-form type does, and then returns `NoValue`. |
| B8 | Bounded search `search_extremes(beam, e, i, couples)`, for a type with no closed form. The beam has 64 equal panels; the 65 panel ends are candidates. In each panel where the shear changes its sign (or is 0 at one end only), a bisection of 200 steps at most finds the two neighbour positions of the change; both are candidates of the moment. The slope does the same for the deflection. Each couple position `c` and `c * (1 - EPSILON)` are candidates of the moment. The stated tolerance is the fixture bound of the rows `extremes` (B11); the generator checks that this search in numpy floats reaches every such row. Limit: two sign changes in one panel are not found. |
| B9 | Continuous beam: N spans on N + 1 simple supports; the two end supports carry no moment. The three-moment equation for each inner support `q`: `M[q-1] L[q-1] + 2 M[q] (L[q-1] + L[q]) + M[q+1] L[q] = -(tr[q-1] + tl[q])`, with `tl = w L^3 / 4 + p a b (L + b) / L` and `tr = w L^3 / 4 + p a b (L + a) / L` for each span (`b = L - a`). The Thomas algorithm solves it in arrays of the const generic length N. `continuous_at` is the sum of three results on the simple span (uniform load, point force, end moments). |
| B10 | Influence lines are the reaction, shear and moment of a simple span for a unit force at `load_x`. Moving loads: axle 0 is the front axle at the position `front`; axle `k` is at `front` minus the sum of the first `k` spacings; an axle outside the span carries no load. The largest moment at a section occurs with one axle at the section. The absolute largest moment occurs under an axle, when the middle of the span is half way between that axle and the resultant of the axles on the span. A tie gives the smaller front. |
| B11 | Fixtures: `tests/fixtures/beams.tsv` (f64) and `beams_f32.tsv` (f32, inputs rounded to f32), columns `function what case args o scale k`. The check of route O is `abs(y - o) <= k * eps * scale` for each element. `scale` of a closed-form type is the condition scale: `abs(o)` plus the sum over the float inputs of `abs(input * d o / d input)`; for the engine and `continuous_at` it is the sum of the absolute values of the terms. So a row near a cancellation has the tolerance that a stable evaluation can reach. `k` is a power of two, at least 4 times the largest error of the numpy float evaluation of the checked form, at least 16 (it is 16 for every function of the seed fixtures). Hard cases: a force at 1e-9 and 1e-12 of the span from a support and at a support; a partial load that is 1e-6 long; spans from 1e-10 to 1e10 and stiffness values from 1e-12 to 1e15; positions at a load point, one float before and after it, and at the supports; two forces at 1.0 and 1.0000001; overflow of the type (`err:NoValue`). Rows near overflow or underflow are left out (counted in the header). |
| B12 | Routes: O = the closed form in mpmath at 80 digits; S = an independent calculation that does not use the closed form (exact piecewise integration of the load with sympy rationals, constants from the support conditions; exact statics for the moving loads), and the generator stops when O and S differ; X = a coarse check in numpy float64 (finite differences of the deflection give back the moment and the shear); P = the property of each spec, checked in its test file. There is no independent package route: no other beam library was read or run. |
| B13 | One public module for each row, declared in the seed. A stub holds only its doc (row, signatures, spec names). Only `SimplePoint` and `SimpleUniform` are re-exported at the crate root now; the report row adds the other re-exports, so no function row edits `src/lib.rs`. `src/input.rs`, `src/singularity.rs` and `Factors::from_moment` in `src/types.rs` allow dead code until their users exist; the report row removes those three lines. |
| B14 | No dev-dependency. `tests/common/mod.rs` switches off `dead_code` for itself only. |

## Input rules

| # | Rule | Error |
|---|---|---|
| I1 | A load is finite: a force `p`, a distributed load `w`, a couple `m`, an end moment. | `InvalidInput` with the input name |
| I2 | A length is finite and greater than 0: `span`, `length`, `overhang`. | `InvalidInput` |
| I3 | A position is finite and inside the beam: `0 <= a <= length` (also `section`, `load_x`, a couple position). A partial load needs `a2 > a1` (the error names `a2`). | `InvalidInput` |
| I4 | The call inputs of `at`: `x` is finite and `0 <= x <= length`; `e` and `i` are finite and greater than 0. The order of the checks is `x`, `e`, `i`. | `InvalidInput` |
| I5 | A train has one axle at least; an axle load is finite and at least 0; a spacing is finite and greater than 0. | `InvalidInput` (`axles`, `spacings`) |
| I6 | `spacings.len() = axles.len() - 1`. | `LengthMismatch` |
| I7 | A result field that is not finite (an overflow of the type). | `NoValue` |

A function checks its inputs in the order of its arguments, and the first failed check gives the error. A bad
element of a slice gives `InvalidInput` with the name of the slice (`loads`, `spans`, `axles`, `spacings`,
`couples`).

## Rows

| Row (key tail) | Content | Depends on |
|---|---|---|
| seed | Shared API, `simple` (SimplePoint, SimpleUniform), oracle, fixtures, stubs, specs, gate | - |
| SIMPLE-PARTIAL-UNIFORM-AND-TRIANGULAR | `simple_distributed`: SimplePartialUniform, SimpleTriangular | - |
| SIMPLE-COUPLE-AND-END-MOMENTS | `simple_moments`: SimpleCouple, SimpleEndMoments | - |
| CANTILEVER-POINT-AND-UNIFORM | `cantilever`: CantileverPoint, CantileverUniform | - |
| CANTILEVER-END-COUPLE | `cantilever_couple`: CantileverEndCouple | - |
| CANTILEVER-PARTIAL-UNIFORM-AND-TRIANGULAR | `cantilever_distributed`: CantileverPartialUniform, CantileverTriangular | - |
| FIXED-FIXED-POINT-AND-UNIFORM | `fixed`: FixedPoint, FixedUniform | - |
| PROPPED-POINT-AND-UNIFORM | `propped`: ProppedPoint, ProppedUniform | - |
| OVERHANG-POINT-AND-UNIFORM | `overhang`: OverhangPoint, OverhangUniform | - |
| SUPERPOSITION-ENGINE-SIMPLE-SPAN | `superposition`: LoadedBeam with `simple` | - |
| INFLUENCE-LINES | `influence`: four functions | - |
| EXTREME-VALUES-SEARCH | `search`: search_extremes | - |
| SUPERPOSITION-OTHER-SUPPORT-PAIRS | `superposition`: LoadedBeam `new` with `Supports` | engine row |
| MOVING-LOADS | `moving`: moving_max_moment_at, moving_max_moment | influence row |
| CONTINUOUS-BEAM-THREE-MOMENT | `continuous`: continuous_span_ends, continuous_at | couple and end moments row |
| ROOT-RE-EXPORTS-AND-VALIDATION-REPORT | Root re-exports, the three dead-code lines, `examples/validation_report.rs`, `docs/validation-report.json`, gate step | the fourteen rows above |
| RELEASE-0-1-DRY-RUN | README item table, CHANGELOG, PLAN status, version 0.1.0, `docs/release-checklist-0.1.md` (the owner publishes) | report row |
| C-LIBRARY-1 to -6 | C library `capi/`: C functions for every public item in f64 and f32, header, C test, fixture replay through C, thread test, docs/c-api.md | RELEASE-0-1-DRY-RUN |
| BEAMS-PYTHON-1 to -3 | Python package `python/` (ctypes over the C library), fixture replay with equal bits, thread test, example, docs/python.md | C-LIBRARY-1 to -6 |
| WASM-1 to -5 | WebAssembly module `wasm/` with a plain C ABI, JavaScript wrapper `wasm/js/` with `.d.ts`, types check, fixture replay under Node with equal bits, docs/wasm.md | C-LIBRARY-1 to -6 |

Each function row edits only its own module file and spec files and creates its own test file, so the eleven
rows with no dependency run in parallel without conflicts. A row may not change a fixture: see `AGENTS.md`
section 2 item 3 for the line that the commit message holds when a tolerance cannot be reached.

## Later, not in 0.1

Timoshenko shear deformation; a stiffness `E I` that changes along the span; elastic supports and support
settlements; frames and trusses (plan rows STRUCT-3 and after); the general stiffness method (release 0.2,
with continuous beams on other supports and loads); the extreme values of a continuous beam; an overhang at
the left end or at both ends; design code checks (plan row STRUCT-7, owner decision D13); units; the Python
package; calculator pages; other languages; the platform matrix of the owner decision of 2026-11-28
(a row of its own after 0.1).

## Not measured or not done in the seed

- The no_std build for `thumbv7em-none-eabihf` is a SKIPPED line in the gate when the target is not installed.
  `cargo test --no-default-features` runs the no_std mode on the host.
- The MSRV (1.85) is declared and kept by clippy's `incompatible_msrv` lint; no 1.85 toolchain build.
- No CI workflow file: adding one is an owner step.
- Route X is coarse and only in float64, on the first six input sets of each beam type.
- The f32 file leaves out 99 rows near overflow or underflow. Each file leaves out 11 extreme value rows where
  two candidates of opposite sign agree within 1e-9 (the header counts them).
- The search (B8) is checked by the generator in numpy floats on every `extremes` row. The Rust search is
  written and tested by its row and by the report row.
- The route P tolerances of the planned items are stated in their specs; the rows check them in their test
  files.
