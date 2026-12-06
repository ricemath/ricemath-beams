SVERIF definitions of done, written from the inputs only, 2026-12-06, base 8803f32

## Input limits

Read: PLAN.md ("Scope of release 0.1", sign rules, design points B1-B14, input rules I1-I7, "Later, not in 0.1"),
PROVENANCE.md, the fields `name`, `status`, `signature`, `rules`, `extremes`, `k_min` of the 35 files of spec/,
the `pub use` lines of src/lib.rs, `capi/include/ricemath_beams.h`, and the public names of wasm/, go/ and
python/. Not read: function bodies, tests/, capi/tests/, go/*_test.go, python tests, tools/oracle/. No test was run.

- SKIPPED: upstream source. The only upstream is textbook mechanics (PROVENANCE.md), and no textbook copy is on
  the machine. No other beam library may be read (AGENTS.md). "Upstream function" in D2 means the textbook formula
  named by the spec, evaluated by route O (mpmath, 80 digits) or route S (exact sympy), drawn by SVERIF-2.
  Route X is only the coarse numpy check of B12.
- SKIPPED: network download. None tried; the oracle packages are named in PROVENANCE.md (mpmath 1.3.0, sympy
  1.14.0, numpy 2.3.5).
- The spec fields `range_note`, `case`, `args`, `fixture`, `formula` were not read in this pass. The tolerance used
  here is the one of B11: `abs(y - o) <= k * eps * scale`, with `k` at least `k_min` (16 for all specs seen).
- Plan-versus-spec conflicts found while reading (for SVERIF-2 to settle, listed in D1.8 to D1.10): PLAN.md says
  "an overhang at the left end or at both ends" and "the extreme values of a continuous beam" are later, but
  spec/ has `overhang_both_point`, `overhang_both_uniform` and `continuous_extremes` with `status: implemented`;
  `fixed_partial_uniform` and `propped_partial_uniform` are in spec/ but not in the scope list.

Check codes: CMD = a command, ORC = a fresh oracle point (not in tests/fixtures/), PRP = a property on random
inputs, RD = a read of the named text.

## D1 Scope complete

| Id | Statement | Input | Check |
|---|---|---|---|
| D1.1 | Each of the 6 simple-span types (SimplePoint, SimpleUniform, SimplePartialUniform, SimpleTriangular, SimpleCouple, SimpleEndMoments) exists with a `new` that has the spec signature, for f32 and f64. | PLAN.md 15-17; spec/simple_*.yaml `signature` | CMD: compile one doc-test line per type with `f32` and `f64`; RD of `pub use` |
| D1.2 | Each of the 5 cantilever types (CantileverPoint, CantileverUniform, CantileverEndCouple, CantileverPartialUniform, CantileverTriangular) exists as D1.1. | PLAN.md 18-19; spec/cantilever_*.yaml | CMD as D1.1 |
| D1.3 | FixedPoint, FixedUniform, ProppedPoint, ProppedUniform, OverhangPoint, OverhangUniform exist as D1.1. | PLAN.md 20-23; spec/fixed_*, propped_*, overhang_point, overhang_uniform | CMD as D1.1 |
| D1.4 | `LoadedBeam`, `Load` (point, couple, distributed), `Supports` (simple-simple, fixed-free, fixed-fixed, fixed-simple) exist; `new` and `simple` have the spec signature. | PLAN.md 24-27, B7; spec/loaded_beam*.yaml | CMD: compile; RD |
| D1.5 | `influence_reaction_a`, `influence_reaction_b`, `influence_shear`, `influence_moment` exist for f32 and f64 with the spec signatures. | PLAN.md 28-29; spec/influence_*.yaml | CMD: compile; RD of signatures |
| D1.6 | `moving_max_moment` and `moving_max_moment_at` exist and return `MovingMoment` (`value`, `section`, `front`). | PLAN.md 30-31, B10; spec/moving_*.yaml | CMD: compile; RD |
| D1.7 | `continuous_span_ends` and `continuous_at` exist with a const generic span count N, with `SpanLoad` and `SpanEnds`. | PLAN.md 32-33, B9; spec/continuous_*.yaml | CMD: compile with N = 1, 2, 5 |
| D1.8 | `influence_deflection`, `influence_slope` (spec status implemented) are public and reachable from the crate root or a public module; PLAN.md names neither, so the plan lacks them (doc finding). | spec/influence_deflection.yaml, influence_slope.yaml; PLAN.md 28-29 | CMD: call them from an external crate; RD of `pub use` |
| D1.9 | `continuous_extremes`, `OverhangBothPoint`, `OverhangBothUniform` are public. PLAN.md 55 and 140-141 call them later while the specs say implemented: the file that is wrong is named in the finding. | spec/continuous_extremes.yaml, overhang_both_*.yaml; PLAN.md 55, 140 | CMD: external-crate call; RD |
| D1.10 | `FixedPartialUniform` and `ProppedPartialUniform` are public although the scope list names only point and uniform loads for them. | spec/fixed_partial_uniform.yaml, propped_partial_uniform.yaml; PLAN.md 20-22 | CMD: external-crate call; RD |
| D1.11 | The trait `Float` is sealed and implemented for f32 and f64 only; `Beam` has `length`, `reactions`, `at`; `ClosedFormExtremes` has `extremes`. | PLAN.md B1, B2 | CMD: an external-crate impl of `Float` must fail to compile; RD |
| D1.12 | `Error` is `#[non_exhaustive]` and has exactly `InvalidInput { name, reason }`, `LengthMismatch { name, expected, found }`, `NoValue { reason }`, with `Display` and `core::error::Error`. | PLAN.md B3 | CMD: compile a match with a wildcard arm; RD |
| D1.13 | `Response`, `Reactions`, `Extreme`, `Extremes` have the fields of B4 and nothing else. | PLAN.md B4 | RD of the `pub use` types |
| D1.14 | `search_extremes(beam, e, i, couples)` exists for any `Beam`. | PLAN.md 53, B8; spec/search_extremes.yaml | CMD: compile |
| D1.15 | Each type that the specs mark "closed form (trait ClosedFormExtremes)" implements the trait; each type marked "search_extremes; no ClosedFormExtremes implementation" does not (FixedPartialUniform, OverhangBoth*, and `overhang_uniform` per its spec). | spec `extremes:` fields | CMD: a compile test with a trait bound for each type, and a compile-fail test for the others |
| D1.16 | No `todo!`, `unimplemented!`, `unreachable!` on a reachable path, or stub error text remains in src/, capi/src, wasm/src. | PLAN.md B13 | CMD: `grep -rn 'todo!\|unimplemented!' src capi/src wasm/src` is empty; RD of each `unreachable!` |
| D1.17 | All 35 spec files have `status: implemented`; none has `status: planned`. | spec/*.yaml `status` | CMD: `grep -L 'status: implemented' spec/*.yaml` is empty |
| D1.18 | Each of the 35 spec names has a matching public item (no spec without code, no public function without a spec or PLAN.md entry). | spec/ names; `pub use` lines | RD: list both sets and diff them |
| D1.19 | The crate is `no_std` with the default feature `std`, has no allocation, no `unsafe`, no dependency on another ricemath crate, and `publish = false`. | PLAN.md 37-40, B14 | CMD: `cargo test --no-default-features`; `grep -rn unsafe src`; RD of Cargo.toml |
| D1.20 | Items of "Later, not in 0.1" (Timoshenko, variable `E I`, elastic supports, frames, general stiffness method, units) are absent from the public surface. | PLAN.md 138-143 | RD of the public names |

## D2 Formula correct

Tolerance for all D2 rows: B11, `abs(y - o) <= k * eps * scale`, `k` at least the spec `k_min`; SVERIF-2 draws at least 20 new points for each type and states the seed.

| Id | Statement | Input | Check |
|---|---|---|---|
| D2.1 | For each of the 21 closed-form and search types, `at(x, e, i)` agrees with route O in all four fields (`shear`, `moment`, `slope`, `deflection`) at new points. | spec formulas; B11 | ORC: oracle at 80 digits, f64 |
| D2.2 | The same points rounded to f32 agree with route O within the f32 tolerance (inputs rounded first, then the oracle on the rounded values). | B11, D45 | ORC: f32 |
| D2.3 | `reactions()` of each type agrees with route O for `force_a`, `force_b`, `moment_a`, `moment_b`. | B4, S3, S5 | ORC |
| D2.4 | `extremes()` of each closed-form type agrees with route O in value and position; for the types without closed form, `search_extremes` agrees within the fixture bound of the `extremes` rows. | B6, B8 | ORC |
| D2.5 | `LoadedBeam` agrees with route S (exact piecewise integration) for each of the 4 support pairs with random load slices of 1 to 6 loads. | B7, B12 | ORC: route S |
| D2.6 | Each `LoadedBeam` with a single load equals the matching closed-form type (simple point, simple uniform, simple couple, cantilever point, cantilever uniform, fixed point, fixed uniform, propped point, propped uniform) at 20 positions. | PLAN.md 26-27 "test partners" | PRP: compare the two types |
| D2.7 | The influence functions agree with route O for 20 new (span, section, load_x) points; the two reaction influences agree with unit-force statics. | B10 | ORC |
| D2.8 | `influence_deflection` and `influence_slope` agree with route O, and with the deflection and slope of `SimplePoint` for the same geometry (Maxwell-Betti). | spec/influence_deflection.yaml, influence_slope.yaml | ORC + PRP |
| D2.9 | `moving_max_moment_at` and `moving_max_moment` agree with exact statics (route S) for trains of 1 to 6 axles, including `front` and `section` fields. | B10, B12 | ORC: route S |
| D2.10 | `continuous_span_ends` and `continuous_at` agree with route O for N = 1, 2, 3, 5 with new spans and loads. | B9 | ORC |
| D2.11 | `continuous_extremes` agrees with route O within the bound of the `extremes` rows for N = 2, 3. | spec/continuous_extremes.yaml | ORC |
| D2.12 | The sign rules S1 to S7 hold on one new point for each type: downward load gives a negative simple-span deflection; `V` at a point force is the right-side value; `M` at a couple is the right-side value; `moment_a` at a fixed support is negative for a downward load. | PLAN.md S1-S7 | ORC |
| D2.13 | The f32 results use the form of B5: for spans 1e10 and `e*i` product beyond f32 range, a finite true result is returned and not `NoValue`. | PLAN.md B5 | ORC: span 1e10, stiffness 1e-12 and 1e15 |
| D2.14 | A point force at 1e-9 and 1e-12 of the span from a support does not lose digits: the result is within tolerance of route O. | B5, B11 hard cases | ORC |
| D2.15 | A partial uniform load of length 1e-6 is within tolerance of route O for the three types that take one. | B11 hard cases | ORC |

## D3 Edges

| Id | Statement | Input | Check |
|---|---|---|---|
| D3.1 | Each `new` of the 21 types returns `InvalidInput` for NaN, +inf and -inf in each float input, and the error `name` is the argument name of the spec signature. | I1-I3; spec `rules` | CMD: loop over types and arguments |
| D3.2 | Each length input (`span`, `length`, `overhang`, `left` when positive-only) returns `InvalidInput` for 0 and for any negative value; `left` and `right` of the OverhangBoth types accept 0 and reject negative. | I2; spec/overhang_both_*.yaml | CMD |
| D3.3 | A position `a` (and `section`, `load_x`, couple position) accepts exactly `0 <= a <= length`: 0 and `length` pass; `-0.0` passes; the next float below 0 and above `length` fail. | I3 | CMD: `next_up`/`next_down` points |
| D3.4 | A partial load with `a2 <= a1` returns `InvalidInput` naming `a2`, including `a2 == a1`; with `a2 = a1 + 1 ulp` it succeeds. | I3; spec/*_partial_uniform.yaml | CMD |
| D3.5 | `at`, `extremes` check in the order `x`, `e`, `i`: an input with two bad values returns the error of the first. | I4 | CMD: all 6 pair orders |
| D3.6 | `at` returns `InvalidInput` for `x` NaN, infinity, below 0, above `length`; `e` and `i` for 0, negative, NaN, infinity. | I4 | CMD |
| D3.7 | A load that is subnormal or the largest finite value is accepted in `new` (I1) and the result is finite or `NoValue`, never NaN or inf in a field. | I1, I7, B4 | CMD: for each type, f32 and f64 |
| D3.8 | Every public result function returns `Ok` with all fields finite, or `NoValue`; no result field is NaN or inf. | B4, I7 | PRP: random inputs including 1e-30 and 1e30 scales |
| D3.9 | f32 overflow: a case where f64 is finite and the f32 result is larger than `f32::MAX` returns `NoValue`; the same case in f64 returns `Ok`. | I7, B5 | CMD: one case for each function family |
| D3.10 | Each of the three `Error` variants is reachable from a public call: `InvalidInput` from `new`, `LengthMismatch` from `moving_max_moment` (spacings length), `NoValue` from an overflow. | B3, I6, I7 | CMD: one call each |
| D3.11 | `LengthMismatch` carries `name = spacings`, `expected = axles.len() - 1`, `found = spacings.len()`, for lengths 0 to 4. | I6; spec/moving_*.yaml | CMD |
| D3.12 | Train rules: empty axles, a negative or non-finite axle, a spacing of 0, negative or non-finite give `InvalidInput` named `axles` or `spacings`; an axle load of 0 is accepted. | I5 | CMD |
| D3.13 | A bad slice element gives `InvalidInput` named `loads`, `spans`, `axles`, `spacings` or `couples`; a bad element of `spans` in `continuous_*` also does. | PLAN.md 103-105 | CMD |
| D3.14 | `continuous_at` returns `InvalidInput` named `span` for `span >= N`, after the `spans` check, before the `x` check. | spec/continuous_at.yaml `rules` | CMD |
| D3.15 | Check order of each function follows its spec `rules` string, one two-error input per function. | spec `rules` | CMD |
| D3.16 | Positions of branch change give the stated side values: `x = a` of a point force (V right side), `x = a` of a couple (M right side), `x = length` of a simple span (V just left of the support), `x = a1`, `x = a2` of a partial load. | S4, S5 | ORC |
| D3.17 | One float before and after each load point and at both supports agree with route O. | B11 hard cases | ORC |
| D3.18 | Two forces at 1.0 and 1.0000001 in `LoadedBeam` agree with route S. | B11 | ORC |
| D3.19 | `moving_max_moment` tie rule: with two equal best fronts the smaller front is returned. | B10 | CMD: symmetric two-axle train |
| D3.20 | An axle outside the span carries no load: a train with the front axle at `front < 0` or past `span` gives the same value as the train without that axle. | B10 | PRP |
| D3.21 | Absolute largest moment: for one axle the value is `P * span / 4` at the middle; for the resultant rule, the position is under an axle. | B10 | ORC |
| D3.22 | `search_extremes` tie rule and sign: the value keeps its sign; a tie gives the smaller `x`; both sides of an applied couple count. | B6 | CMD: couple at 0.5 of the span |
| D3.23 | `search_extremes` with `couples` slice of 0 elements, 1 element, and a bad element (NaN, outside the span) behaves as I3 and names `couples`. | PLAN.md 53; spec/search_extremes.yaml | CMD |
| D3.24 | `search_extremes` known limit: two sign changes in one panel are not found; the doc says so. | B8 | RD of docs of `search_extremes` |
| D3.25 | N = 1 continuous beam equals a simple span with the same loads (end moments 0). | B9 | PRP |
| D3.26 | Zero loads: every type with `p = 0`, `w = 0`, `m = 0` gives all-zero `Response`, `Reactions` and `Extremes` (value 0, `x` the smallest tied position). | B6 | CMD |
| D3.27 | `-0.0` inputs for loads and positions give no NaN and no error. | I1, I3 | CMD |
| D3.28 | The extreme cases of the stiffness: `e` and `i` of 1e-12 and 1e15, `e` of `f64::MIN_POSITIVE` give `Ok` or `NoValue`, never a panic. | B11 | PRP |

## D4 Properties

| Id | Statement | Input | Check |
|---|---|---|---|
| D4.1 | Equilibrium: `force_a + force_b` equals the total downward load for every type that has two supports (simple, fixed, propped, overhang, `LoadedBeam`), within `k * eps * scale`. | S3; statics | PRP: 100 random inputs each |
| D4.2 | Moment equilibrium about A: `moment_a + moment_b` and `force_b * span` balance the load moment; checked for every type with `moment_*`. | S5 | PRP |
| D4.3 | Cantilever: `force_a` equals the total load and `moment_a` equals minus the load moment about the fixed end. | S3, S5 | PRP |
| D4.4 | Differential relations: `(M(x+h) - M(x-h)) / 2h` is `V(x)` and `(V(x+h) - V(x-h)) / 2h` is `-w(x)` away from load points (route X). | S4; B12 | PRP: finite differences on f64 |
| D4.5 | `slope` is the derivative of `deflection`, and `E I * deflection''` is `M` (S6, S7), away from load points. | S6, S7 | PRP |
| D4.6 | Boundary conditions hold at both ends: deflection 0 at each support; slope 0 and deflection 0 at a fixed end; `M = 0` at a simple support and at a free end; `V = 0` at a free end. | spec types; S5 | PRP |
| D4.7 | Linearity: results scale with the load (`2p` gives twice the result) and with `1/e`, `1/i` for slope and deflection; `shear`, `moment` do not depend on `e`, `i`. | beam theory | PRP |
| D4.8 | Superposition: `LoadedBeam` with loads L1 + L2 equals the sum of the results for L1 and for L2, for each support pair. | B7 | PRP |
| D4.9 | Maxwell-Betti: deflection at x of a unit force at a equals deflection at a of a unit force at x on a simple span (`influence_deflection` symmetry). | spec/influence_deflection.yaml | PRP |
| D4.10 | Mirror: a simple span with a point force at `a` mirrored to `span - a` gives mirrored `reactions` and `shear` of opposite sign, equal `moment` at the mirror position. | S1, S4 | PRP |
| D4.11 | Influence lines: `influence_reaction_a + influence_reaction_b = 1`; `influence_shear` jumps by 1 at `load_x = section`; `influence_moment` is continuous, 0 at `load_x = 0` and `load_x = span`. | B10 | PRP |
| D4.12 | Influence-line integral: the area of `influence_reaction_a` over `load_x` is `span / 2`; `influence_moment` area at the middle is `span^2 / 8`. | beam theory | PRP: numeric integration |
| D4.13 | Moving loads: `moving_max_moment_at` for one unit axle equals `influence_moment` maximum over `load_x`; `moving_max_moment` is at least `moving_max_moment_at` for every section. | B10 | PRP |
| D4.14 | Moving loads: the result grows (never falls) when one axle load grows or when a new axle is added. | B10 | PRP |
| D4.15 | Moving loads: a train of equal axles with growing spacing has a non-increasing absolute maximum once all axles fit on the span only after the spacing change (monotone in the spacing limit case 1 axle). | B10 | PRP: stated as a limit check for one axle |
| D4.16 | Known textbook values: simple span uniform load mid-span `M = w L^2 / 8`, deflection `5 w L^4 / (384 E I)`; cantilever end deflection `P L^3 / (3 E I)` and `w L^4 / (8 E I)`; fixed-fixed uniform end moment `w L^2 / 12`; propped uniform `R = 3wL/8`, `5wL/8`. | PLAN.md B5 | ORC: oracle at new `w`, `L`, `e`, `i`, not typed constants |
| D4.17 | Continuous beam: moment at an end support is 0; the three-moment equation residual at each inner support is within `k * eps * scale`; the sum of vertical reactions equals the total load. | B9 | PRP |
| D4.18 | Continuous beam: `continuous_at` at the left end of span `q + 1` equals `continuous_at` at the right end of span `q` for `moment` and `deflection`. | B9 | PRP |
| D4.19 | f32 and f64 agree: for the same exactly representable inputs, the f32 result differs from the f64 result by at most `k * f32::EPSILON * scale`. | B5, B11 | PRP |
| D4.20 | Extremes: `extremes().moment.value` is at least `abs(moment)` at 200 random positions; the same for the deflection. | B6 | PRP |
| D4.21 | Extremes position `x` is in `[0, length]` (or `[0, total length]` for overhang types) and `at(x)` returns the stated value. | B4, B6 | PRP |
| D4.22 | Triangular load: the total force is `w L / 2`; the partial uniform load total is `w (a2 - a1)`; reactions and the moment about A match. | spec/*_triangular.yaml | PRP |
| D4.23 | Limit: a partial uniform load with `a1 = 0`, `a2 = length` equals the full uniform type, for the simple, cantilever, fixed and propped families. | spec/*_partial_uniform.yaml | PRP |
| D4.24 | Limit: an overhang of tiny length (1e-9 of the span) gives the simple-span result within the tolerance. | spec/overhang_*.yaml | PRP |

## D5 Bindings agree

Surfaces present on the base: C (`capi/include/ricemath_beams.h`), wasm (`wasm/src/lib.rs`, `wasm/js/beams.js`,
`beams.d.ts`), Go pure (`go/*.go`), Go cgo (`go/cgo/beamscgo.go`), Python ctypes (`python/ricemath_beams/`). A surface
or function absent from the base is not a finding.

| Id | Statement | Input | Check |
|---|---|---|---|
| D5.1 | C exports the 17 beam kinds (`RM_BEAMS_SIMPLE_POINT` 0 to `RM_BEAMS_OVERHANG_UNIFORM` 16) and the functions `rm_beams_reactions`, `_at`, `_extremes`, `_search_extremes`, each also with `_f32`. | header lines 78-146 | CMD: `nm -D` or `grep` of the header against the shared library |
| D5.2 | C exports `rm_beams_loaded_reactions`, `_loaded_at`, `_loaded_extremes` (f64 and f32) with `Load` kinds (point 0, couple 1, distributed 2) and supports 0 to 3. | header 113-154 | CMD |
| D5.3 | C exports `rm_beams_influence_reaction_a`, `_reaction_b`, `_shear`, `_moment`, `_deflection`, `_slope` in f64 and f32. | header 157-184 | CMD |
| D5.4 | C exports `rm_beams_moving_max_moment`, `_moving_max_moment_at`, `rm_beams_continuous_span_ends`, `_continuous_at`, `_continuous_extremes` in f64 and f32. | header 167-184 | CMD |
| D5.5 | C maps the three variants of `Error` to codes `RM_BEAMS_INVALID_INPUT` 1, `RM_BEAMS_LENGTH_MISMATCH` 2, `RM_BEAMS_NO_VALUE` 3, and has the codes NULL_POINTER 4, PANIC 5, UNKNOWN_ERROR 6; `rm_beams_error_kind` returns the kind name; the detail record carries `field`, `reason`, `expected`, `found`, `index`. | header 47-72, 187 | CMD: one call each; a null pointer call returns 4 |
| D5.6 | C: a Rust panic never crosses the boundary; a null `out` or null `beam` returns `RM_BEAMS_NULL_POINTER` and writes nothing. | header 52 | CMD |
| D5.7 | wasm exposes the same functions as C: `reactions`, `at`, `extremes`, `loadedReactions`, `loadedAt`, `loadedExtremes`, the six influence functions, `searchExtremes`, `continuousExtremes`, `movingMaxMoment`, `movingMaxMomentAt`, `continuousSpanEnds`, `continuousAt`. | `wasm/js/beams.d.ts` 82-101 | CMD: Node script compares the names with the C list |
| D5.8 | wasm maps the errors into `BeamsError` with `STATUS` codes for the 3 variants and the same reason text; wasm has f64 only unless the d.ts says more (a doc finding if f32 is missing). | `beams.d.ts` 3-30 | CMD: Node script |
| D5.9 | Go pure has generic functions `ContinuousSpanEnds`, `ContinuousAt`, `ContinuousExtremes`, the six `Influence*`, `MovingMaxMoment`, `MovingMaxMomentAt`, `SearchExtremes`, `NewLoadedBeam`, `LoadedBeamSimple`, and constructors for the 21 types, with `[T Float]` for f32 and f64. | `go/*.go` | CMD: `go vet`; list `grep -n '^func [A-Z]'` against the spec names |
| D5.10 | Go maps errors: `ErrInvalidInput`, `ErrLengthMismatch`, `ErrNoValue`, and `errors.Is` works with `*InvalidInputError`, `*LengthMismatchError`, `*NoValueError`, carrying name, reason, expected and found. | `go/errors.go` 10-44 | CMD: one `errors.Is` and `errors.As` call each |
| D5.11 | Go cgo exposes the 17 constructors `NewSimplePoint`, ..., `NewOverhangUniform` and the same functions as C, for f64, and the f32 forms where the header has them. | `go/cgo/beamscgo.go` | CMD: `go vet` with cgo; list against header |
| D5.12 | Python ctypes exports `BeamKind`, the six result types, `continuous_*`, `influence_*`, `moving_max_moment*`, `search_extremes`, each with an `_f32` form, and the error classes `InvalidInputError`, `LengthMismatchError`, `NoValueError`, `NullPointerError`, `PanicError`, `UnknownError`, `LibraryNotFoundError`. | `python/ricemath_beams/__init__.py` 19-36 | CMD: `python -I -c 'import ...; print(__all__)'` against the C list |
| D5.13 | Python `__all__` has `influence_deflection`, `influence_slope`, `continuous_extremes` and the loaded-beam functions, or the doc says why not (a finding if neither). | header 179-184; `__init__.py` | RD + CMD |
| D5.14 | Each binding replays tests/fixtures/beams.tsv (f64) within `k * eps * scale` of route O, and beams_f32.tsv (f32) within its `k`. | B11 | CMD: the replay test of each binding; count of rows replayed equals the file row count |
| D5.15 | Each binding gives the same result as Rust for 50 fresh oracle points of each function family (same bits for f64 where no float op differs; else within 1 ulp). | D2 | ORC: the same points through all five surfaces |
| D5.16 | Each binding returns the same error kind and field name as Rust for the 20 error inputs of D3.1 to D3.14. | D3 | CMD: table of expected (kind, name) |
| D5.17 | Each binding returns `NoValue` for the f32 overflow case of D3.9 and `Ok` for the f64 case. | D3.9 | CMD |
| D5.18 | Each binding rejects a slice length mismatch for `moving_max_moment` with `LengthMismatch` and the right `expected` and `found`. | I6 | CMD |
| D5.19 | The README or doc of each binding (docs/c-api.md, wasm.md, go.md, python.md) names the same sign rules and units rule as PLAN.md. | docs/ | RD |

## D6 Docs

| Id | Statement | Input | Check |
|---|---|---|---|
| D6.1 | Every public item of the crate has a doc comment (`#![deny(missing_docs)]` or equivalent passes). | AGENTS.md; PLAN.md B13 | CMD: `RUSTDOCFLAGS='-D missing_docs' cargo doc` |
| D6.2 | Each public function and `new` doc states the units (consistent unit system, no units in the crate), the valid range (I1 to I7 inputs), a citation or the statement that none is needed, and the f32 rule. | PLAN.md 9-13, B5; PROVENANCE.md | RD: one line check per item |
| D6.3 | The f32 rule (owner decision D45) is stated for each function as one of: "published f64 coefficients, computed in f64 and rounded once" or "caller's number type". | task rule D6 | RD |
| D6.4 | Each public item has one example that compiles and runs as a doc-test. | D6 | CMD: `cargo test --doc` and count of examples against the item list |
| D6.5 | The doc examples use values from the doc itself or the oracle, and the asserted result is within the tolerance of the spec. | D7 | RD of 5 examples; ORC |
| D6.6 | The crate doc and README repeat the sign rules S1 to S7. | PLAN.md 60 | RD |
| D6.7 | Each citation locator in docs names a source that PROVENANCE.md lists; no locator names a page or equation the repository did not read. | AGENTS.md citation rule; PROVENANCE.md | RD |
| D6.8 | The docs name the limits: B8 two-sign-change limit, B7 engine reaches the f32 limit before closed forms, extremes of continuous beams. | PLAN.md B7, B8 | RD |
| D6.9 | PLAN.md, README and the binding docs agree on the scope list (D1.8 to D1.10 conflicts, the status date, "Python package: later" against the Python ctypes surface). | PLAN.md 142; docs/python.md | RD: each outdated sentence is a doc finding only |
| D6.10 | No document names a build machine, a development branch or an absolute path of a machine. | repository rule | CMD: `grep -rn '/home/\|/Users/' --include='*.md' --include='*.rs' .` is empty |

## D7 Tests mean what they say

| Id | Statement | Input | Check |
|---|---|---|---|
| D7.1 | Every value in tests/fixtures/beams.tsv and beams_f32.tsv comes from `tools/oracle` (route O or S), none from the crate; the MANIFEST hash matches. | PLAN.md B11, B12; AGENTS.md fixture rule | CMD: the MANIFEST check; regenerate and diff |
| D7.2 | No test computes its expected value by calling the function under test. | AGENTS.md fixture rule | RD: one search for the call names in the expected expression of each test file |
| D7.3 | No test tolerance is wider than `k * eps * scale` with the `k` of the spec; no bare `1e-6` style tolerance without a stated route. | spec `k_min`; B11 | RD: `grep -rn 'abs_diff\|1e-' tests` and compare with the spec |
| D7.4 | Every `k` in the fixture files is a power of two, at least 16, and at least 4 times the numpy error of the checked form. | B11 | CMD: scan the `k` column |
| D7.5 | No test has `#[ignore]` without a reason string; no `#[should_panic]` without an `expected` text. | repository rule | CMD: `grep -rn '#\[ignore\]' tests src` |
| D7.6 | The fixture files include the hard cases of B11: 1e-9 and 1e-12 near a support, 1e-6 partial load, spans 1e-10 to 1e10, stiffness 1e-12 to 1e15, load points with the float before and after, `err:NoValue` rows. | B11 | CMD: scan args for each range |
| D7.7 | Each of the 35 spec names has at least one fixture row or one named test file that covers it. | spec/ names | CMD: count rows by `function` column |
| D7.8 | Each error variant and each input rule I1 to I7 has a test that fails when the check is removed (mutation or hand edit on a copy). | I1-I7 | CMD: the mutants report in docs/mutants |
| D7.9 | The mutation result in docs/mutants is at the stated bar, and the survivors listed are equivalent mutants with a reason. | docs/mutants | RD |
| D7.10 | Rows left out of the fixtures (99 in the f32 file, 11 extreme rows) match the counts in the file header. | PLAN.md 152-153 | CMD: count against the header |
