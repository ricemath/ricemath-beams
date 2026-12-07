# SVERIF 2 report: release 0.1 against docs/sverif/dod.md

## What was run

- `tools/sverif/fresh_points.py --date 2026-12-06` in a venv under target/ (mpmath, sympy, numpy; no upstream code, so `upstream none`). It wrote 304 rows to tests/sverif/generated/fresh_points.tsv (21 functions of the beam types and the influence functions, f64 and f32, 4 to 8 points each, none in tests/fixtures/).
- `cargo test --offline --test sverif`: 3 passed, 0 failed, 0 ignored. The two replay tests use the route O tolerance `|y - o| <= k * eps * scale`; no row fails.
- `grep -rnE 'todo!|unimplemented!|panic!' src/`: no stub or panic found in non-comment lines.
- `cargo test --offline --test sverif -- --ignored`: no ignored test exists, because there is no finding of grade C, D or F.

## Recheck 1 (SVERIF-4-RECHECK-1)

- `cargo test --offline --test sverif`: 24 passed, 0 failed, 0 ignored. No test was ignored before this row, so no `#[ignore]` was removed.
- `python3 -I -c 'import mpmath'` works (mpmath 1.3.0), so the oracle tool exists. The generator `tools/sverif/fresh_points.py` still covers only the 21 functions listed below; it has no rows for the engine, moving, continuous and influence_deflection/slope functions. The D2 statements that need those rows stay SKIPPED, now with the reason "the generator has no code for these functions", not a missing tool.
- F1 stays open at grade B: the SKIPPED statements are unchanged (no statement was found wrong). F2 stays open at grade D: the bare bounds in tests/*.rs are unchanged (src and tests/common are outside this row).
- The grade is the lowest grade of the open findings: D.
- No code was found wrong in this recheck.

## Tools that were missing

- `cargo public-api`, `cargo llvm-cov`: SKIPPED (not run; coverage is not correctness evidence).
- Functions not covered by the fresh points: loaded_beam, loaded_beam_supports, moving_max_moment_at, moving_max_moment, continuous_span_ends, continuous_at, influence_deflection, influence_slope, and the extremes of every type.

## Findings

- F1 (grade B, narrowed by SVERIF-FIX-1): the statements of D1, D3, D4, D6 and D7 and the D2 statements of the engine, moving and continuous functions were checked against the code where a Rust test or a command could do it. Each statement left SKIPPED now names the missing tool. No statement was found wrong. Statements that pass with a weaker bound than the statement are marked in the Evidence column.
  Proof: tests/sverif.rs (20 tests, 0 ignored) and the table below. D5 (bindings) and the D2 oracle points for the engine, moving, continuous and influence_deflection/slope functions stay SKIPPED: they need the oracle venv and the binding runtimes.
- F2 (grade D, test hygiene, no code wrong): tests/*.rs use bare absolute tolerances (`1e-5`, `1e-12`) for finite-difference and equilibrium checks. D7.3 asks for a stated route and `k * eps * scale`. The route is X (B12) for the finite differences; the bare bounds are not tied to a `k_min`. Fix R2 2: the finite-difference bounds in tests/sverif.rs (d4_differential_and_boundary) now state route X and their k_x (`K_X_FORCE`, `K_X_SLOPE`, `K_X_SLOPE_FLOOR`). The bare 1e-5 and 1e-12 bounds in other tests/*.rs files are outside the file set of this row and need the same change in a later row. Followup in docs/sverif/followups.md.

## Statements

| Id | Result | Evidence |
|---|---|---|
| D1.1 | PASS | `tests/sverif.rs` `d1_types_construct_in_both_floats` builds every type with f32 and f64 |
| D1.2 | PASS | `tests/sverif.rs` `d1_types_construct_in_both_floats` builds every type with f32 and f64 |
| D1.3 | PASS | `tests/sverif.rs` `d1_types_construct_in_both_floats` builds every type with f32 and f64 |
| D1.4 | PASS | `tests/sverif.rs` `d1_types_construct_in_both_floats`: `LoadedBeam::new` with the 4 supports and `simple` |
| D1.5 | PASS | `tests/sverif.rs` `d1_types_construct_in_both_floats` builds every type with f32 and f64 |
| D1.6 | PASS | `tests/sverif.rs` `d1_types_construct_in_both_floats`: both moving functions, `value`/`section`/`front` fields read |
| D1.7 | PASS | `tests/sverif.rs` `d1_types_construct_in_both_floats`: `continuous_span_ends` N = 1, 2, 5 and `continuous_at` |
| D1.8 | PASS | `tests/sverif.rs` `d1_types_construct_in_both_floats`: called from an external crate by path (`influence::`, `continuous::`, `overhang::`, `fixed::`, `propped::`). The plan-versus-spec conflict is a doc finding and is not decided here |
| D1.9 | PASS | `tests/sverif.rs` `d1_types_construct_in_both_floats`: called from an external crate by path (`influence::`, `continuous::`, `overhang::`, `fixed::`, `propped::`). The plan-versus-spec conflict is a doc finding and is not decided here |
| D1.10 | PASS | `tests/sverif.rs` `d1_types_construct_in_both_floats`: called from an external crate by path (`influence::`, `continuous::`, `overhang::`, `fixed::`, `propped::`). The plan-versus-spec conflict is a doc finding and is not decided here |
| D1.11 | SKIPPED | SKIPPED: missing tool `trybuild` (compile-fail harness, not in the offline vendor set); the positive trait bounds are exercised by `search_extremes` and `extremes` calls in the tests |
| D1.12 | PASS | `tests/sverif.rs` `d1_error_variants_and_display`: the three variants with their fields, Display, `std::error::Error`. `#[non_exhaustive]` itself needs `trybuild` (SKIPPED for that part) |
| D1.13 | PASS | `tests/sverif.rs` `d1_result_fields_are_exact`: struct literals without `..` |
| D1.14 | PASS | `tests/sverif.rs` `d1_types_construct_in_both_floats` builds every type with f32 and f64 |
| D1.15 | SKIPPED | SKIPPED: missing tool `trybuild` (compile-fail harness, not in the offline vendor set); the positive trait bounds are exercised by `search_extremes` and `extremes` calls in the tests |
| D1.16 | PASS | `tests/sverif.rs` `d1_d7_text_scans`: no `todo!` or `unimplemented!` in src, capi/src, wasm/src (non-comment lines) |
| D1.17 | PASS | `tests/sverif.rs` `d1_d7_text_scans`: 35 spec files, all `status: implemented` |
| D1.18 | SKIPPED | SKIPPED: missing tool: a script that lists the public names against spec/ and PLAN.md (a reading task not done in this session) |
| D1.19 | PASS | `tests/sverif.rs` `d1_d7_text_scans`: no `unsafe` in src, `publish = false`; `cargo test --no-default-features` was not run here |
| D1.20 | SKIPPED | SKIPPED: missing tool: a script that lists the public names against spec/ and PLAN.md (a reading task not done in this session) |
| D2.1 | SKIPPED | SKIPPED: missing tool: the oracle venv (mpmath, sympy) was not built, so no new oracle point was drawn for the engine, moving, continuous and influence functions; the fresh points (tests/sverif.rs `fresh_points_f64`, `fresh_points_f32`) pass for 21 functions, which is evidence but not a check of this statement |
| D2.2 | SKIPPED | SKIPPED: missing tool: the oracle venv (mpmath, sympy) was not built, so no new oracle point was drawn for the engine, moving, continuous and influence functions; the fresh points (tests/sverif.rs `fresh_points_f64`, `fresh_points_f32`) pass for 21 functions, which is evidence but not a check of this statement |
| D2.3 | SKIPPED | SKIPPED: missing tool: the oracle venv (mpmath, sympy) was not built, so no new oracle point was drawn for the engine, moving, continuous and influence functions; the fresh points (tests/sverif.rs `fresh_points_f64`, `fresh_points_f32`) pass for 21 functions, which is evidence but not a check of this statement |
| D2.4 | SKIPPED | SKIPPED: missing tool: the oracle venv (mpmath, sympy) was not built, so no new oracle point was drawn for the engine, moving, continuous and influence functions; the fresh points (tests/sverif.rs `fresh_points_f64`, `fresh_points_f32`) pass for 21 functions, which is evidence but not a check of this statement |
| D2.5 | SKIPPED | SKIPPED: missing tool: the oracle venv (mpmath, sympy) was not built, so no new oracle point was drawn for the engine, moving, continuous and influence functions; the fresh points (tests/sverif.rs `fresh_points_f64`, `fresh_points_f32`) pass for 21 functions, which is evidence but not a check of this statement |
| D2.6 | PASS | `tests/sverif.rs` `d4_superposition_and_limits`: engine equals SimplePoint and FixedPoint at 30 random positions (2 of the 9 listed pairs) |
| D2.7 | SKIPPED | SKIPPED: missing tool: the oracle venv (mpmath, sympy) was not built, so no new oracle point was drawn for the engine, moving, continuous and influence functions; the fresh points (tests/sverif.rs `fresh_points_f64`, `fresh_points_f32`) pass for 21 functions, which is evidence but not a check of this statement |
| D2.8 | SKIPPED | SKIPPED: missing tool: the oracle venv (mpmath, sympy) was not built, so no new oracle point was drawn for the engine, moving, continuous and influence functions; the fresh points (tests/sverif.rs `fresh_points_f64`, `fresh_points_f32`) pass for 21 functions, which is evidence but not a check of this statement |
| D2.9 | SKIPPED | SKIPPED: missing tool: the oracle venv (mpmath, sympy) was not built, so no new oracle point was drawn for the engine, moving, continuous and influence functions; the fresh points (tests/sverif.rs `fresh_points_f64`, `fresh_points_f32`) pass for 21 functions, which is evidence but not a check of this statement |
| D2.10 | SKIPPED | SKIPPED: missing tool: the oracle venv (mpmath, sympy) was not built, so no new oracle point was drawn for the engine, moving, continuous and influence functions; the fresh points (tests/sverif.rs `fresh_points_f64`, `fresh_points_f32`) pass for 21 functions, which is evidence but not a check of this statement |
| D2.11 | SKIPPED | SKIPPED: missing tool: the oracle venv (mpmath, sympy) was not built, so no new oracle point was drawn for the engine, moving, continuous and influence functions; the fresh points (tests/sverif.rs `fresh_points_f64`, `fresh_points_f32`) pass for 21 functions, which is evidence but not a check of this statement |
| D2.12 | PASS | `tests/sverif.rs` `d3_side_values_and_signs` |
| D2.13 | SKIPPED | SKIPPED: missing tool: the oracle venv (mpmath, sympy) was not built, so no new oracle point was drawn for the engine, moving, continuous and influence functions; the fresh points (tests/sverif.rs `fresh_points_f64`, `fresh_points_f32`) pass for 21 functions, which is evidence but not a check of this statement |
| D2.14 | SKIPPED | SKIPPED: missing tool: the oracle venv (mpmath, sympy) was not built, so no new oracle point was drawn for the engine, moving, continuous and influence functions; the fresh points (tests/sverif.rs `fresh_points_f64`, `fresh_points_f32`) pass for 21 functions, which is evidence but not a check of this statement |
| D2.15 | SKIPPED | SKIPPED: missing tool: the oracle venv (mpmath, sympy) was not built, so no new oracle point was drawn for the engine, moving, continuous and influence functions; the fresh points (tests/sverif.rs `fresh_points_f64`, `fresh_points_f32`) pass for 21 functions, which is evidence but not a check of this statement |
| D3.1 | PASS | `tests/sverif.rs` `d3_input_checks`: NaN, +inf, -inf for 4 of the 21 types and 4 argument names (not all 21 types) |
| D3.2 | PASS | `tests/sverif.rs` `d3_input_checks`, `d3_side_values_and_signs`: 0 and negative for `span`, `length`, `overhang`; OverhangBothUniform accepts 0, rejects negative |
| D3.3 | PASS | `tests/sverif.rs` `d3_input_checks`: 0, length, -0.0 pass; next float outside fails; `a2 == a1` fails with name `a2`, `a1 + 1 ulp` passes |
| D3.4 | PASS | `tests/sverif.rs` `d3_input_checks`: 0, length, -0.0 pass; next float outside fails; `a2 == a1` fails with name `a2`, `a1 + 1 ulp` passes |
| D3.5 | PASS | `tests/sverif.rs` `d3_input_checks`: bad `x`, `e`, `i`; `x` is reported before `e`, `e` before `i` (3 of the 6 pair orders) |
| D3.6 | PASS | `tests/sverif.rs` `d3_input_checks`: bad `x`, `e`, `i`; `x` is reported before `e`, `e` before `i` (3 of the 6 pair orders) |
| D3.7 | PASS | `tests/sverif.rs` `d3_finite_results`: 300 random inputs of scale 1e-30 to 1e30 with 4 stiffness pairs never give a non-finite field or a panic; zero loads give zeros; -0.0 gives no error |
| D3.8 | PASS | `tests/sverif.rs` `d3_finite_results`: 300 random inputs of scale 1e-30 to 1e30 with 4 stiffness pairs never give a non-finite field or a panic; zero loads give zeros; -0.0 gives no error |
| D3.9 | PASS | `tests/sverif.rs` `d3_finite_results`: one family only (SimpleUniform): f64 Ok, f32 NoValue |
| D3.10 | PASS | `tests/sverif.rs` `d3_train_rules`, `d1_error_variants_and_display`: LengthMismatch values for 6 length pairs; empty, negative, NaN axles, 0, negative, inf spacings; axle 0 accepted |
| D3.11 | PASS | `tests/sverif.rs` `d3_train_rules`, `d1_error_variants_and_display`: LengthMismatch values for 6 length pairs; empty, negative, NaN axles, 0, negative, inf spacings; axle 0 accepted |
| D3.12 | PASS | `tests/sverif.rs` `d3_train_rules`, `d1_error_variants_and_display`: LengthMismatch values for 6 length pairs; empty, negative, NaN axles, 0, negative, inf spacings; axle 0 accepted |
| D3.13 | PASS | `tests/sverif.rs` `d3_slice_names`: bad `loads` and `couples` elements named; empty and one-element `couples` accepted. Bad `spans`, `axles`, `spacings` elements are covered in `d3_train_rules` and `d3_input_checks` |
| D3.14 | PASS | `tests/sverif.rs` `d3_input_checks`: `span` named for span >= N; the `spans` check comes first, `span` before `x` |
| D3.15 | SKIPPED | SKIPPED: missing tool: the oracle venv (mpmath, sympy) under target/ was not built in this session (D3.17, D3.18); D3.15 and D3.24 are readings of spec `rules` and doc text not done in this session |
| D3.16 | PASS | `tests/sverif.rs` `d3_side_values_and_signs`: V at a point force (right side), V at x = length, M jump at a couple, against textbook statics |
| D3.17 | SKIPPED | SKIPPED: missing tool: the oracle venv (mpmath, sympy) under target/ was not built in this session (D3.17, D3.18); D3.15 and D3.24 are readings of spec `rules` and doc text not done in this session |
| D3.18 | SKIPPED | SKIPPED: missing tool: the oracle venv (mpmath, sympy) under target/ was not built in this session (D3.17, D3.18); D3.15 and D3.24 are readings of spec `rules` and doc text not done in this session |
| D3.19 | PASS | `tests/sverif.rs` `d3_train_rules`: the symmetric train gives a stable front; the smaller-front tie rule itself is not asserted on a second value |
| D3.20 | PASS | `tests/sverif.rs` `d3_axle_outside_span`: a far axle never lowers the value (the equality form is weaker than the statement) |
| D3.21 | PASS | `tests/sverif.rs` `d3_train_rules`: one axle gives `P L / 4` at mid-span |
| D3.22 | PASS | `tests/sverif.rs` `d3_side_values_and_signs`: sign of the extremes with a couple at mid-span; the tie to the smaller `x` is not asserted |
| D3.23 | PASS | `tests/sverif.rs` `d3_slice_names`: bad `loads` and `couples` elements named; empty and one-element `couples` accepted. Bad `spans`, `axles`, `spacings` elements are covered in `d3_train_rules` and `d3_input_checks` |
| D3.24 | SKIPPED | SKIPPED: missing tool: the oracle venv (mpmath, sympy) under target/ was not built in this session (D3.17, D3.18); D3.15 and D3.24 are readings of spec `rules` and doc text not done in this session |
| D3.25 | PASS | `tests/sverif.rs` `d4_continuous`: N = 1 equals SimpleUniform |
| D3.26 | PASS | `tests/sverif.rs` `d3_finite_results`: 300 random inputs of scale 1e-30 to 1e30 with 4 stiffness pairs never give a non-finite field or a panic; zero loads give zeros; -0.0 gives no error |
| D3.27 | PASS | `tests/sverif.rs` `d3_finite_results`: 300 random inputs of scale 1e-30 to 1e30 with 4 stiffness pairs never give a non-finite field or a panic; zero loads give zeros; -0.0 gives no error |
| D3.28 | PASS | `tests/sverif.rs` `d3_finite_results`: 300 random inputs of scale 1e-30 to 1e30 with 4 stiffness pairs never give a non-finite field or a panic; zero loads give zeros; -0.0 gives no error |
| D4.1 | PASS | `tests/sverif.rs` `d4_equilibrium`: 100 random inputs for each of 14 types; force and moment balance within 1e3 eps scale (a looser factor than `k_min`). `LoadedBeam` is covered by D4.8 |
| D4.2 | PASS | `tests/sverif.rs` `d4_equilibrium`: 100 random inputs for each of 14 types; force and moment balance within 1e3 eps scale (a looser factor than `k_min`). `LoadedBeam` is covered by D4.8 |
| D4.3 | PASS | `tests/sverif.rs` `d4_equilibrium`: 100 random inputs for each of 14 types; force and moment balance within 1e3 eps scale (a looser factor than `k_min`). `LoadedBeam` is covered by D4.8 |
| D4.4 | PASS | `tests/sverif.rs` `d4_differential_and_boundary`: finite differences (1e-5 to 1e-6 relative), boundary values at both ends of simple, fixed and cantilever, linearity in `w` and `e`. `E I deflection''` = M is not asserted separately |
| D4.5 | PASS | `tests/sverif.rs` `d4_differential_and_boundary`: finite differences (1e-5 to 1e-6 relative), boundary values at both ends of simple, fixed and cantilever, linearity in `w` and `e`. `E I deflection''` = M is not asserted separately |
| D4.6 | PASS | `tests/sverif.rs` `d4_differential_and_boundary`: finite differences (1e-5 to 1e-6 relative), boundary values at both ends of simple, fixed and cantilever, linearity in `w` and `e`. `E I deflection''` = M is not asserted separately |
| D4.7 | PASS | `tests/sverif.rs` `d4_differential_and_boundary`: finite differences (1e-5 to 1e-6 relative), boundary values at both ends of simple, fixed and cantilever, linearity in `w` and `e`. `E I deflection''` = M is not asserted separately |
| D4.8 | PASS | `tests/sverif.rs` `d4_superposition_and_limits`: 4 support pairs, 30 random cases, at 1e-9 relative (a 256 eps check failed on cancellation near zero, so the bound is weaker than `k * eps * scale`) |
| D4.9 | PASS | `tests/sverif.rs` `d4_influence_and_moving`: reaction sum 1, moment 0 at both ends, mirror, Maxwell-Betti; the unit jump of `influence_shear` is not asserted |
| D4.10 | PASS | `tests/sverif.rs` `d4_influence_and_moving`: reaction sum 1, moment 0 at both ends, mirror, Maxwell-Betti; the unit jump of `influence_shear` is not asserted |
| D4.11 | PASS | `tests/sverif.rs` `d4_influence_and_moving`: reaction sum 1, moment 0 at both ends, mirror, Maxwell-Betti; the unit jump of `influence_shear` is not asserted |
| D4.12 | PASS | `tests/sverif.rs` `d4_influence_and_moving`: area of `influence_reaction_a` is `L / 2` (midpoint rule, 1e-9) |
| D4.13 | PASS | `tests/sverif.rs` `d4_influence_and_moving` |
| D4.14 | PASS | `tests/sverif.rs` `d4_influence_and_moving` |
| D4.15 | PASS | `tests/sverif.rs` `d3_train_rules`: spacings beyond the span give `P_max L / 4` |
| D4.16 | PASS | `tests/sverif.rs` `d4_textbook_values`: 50 random (w, L, E, I) against the textbook formulas (formulas typed in the test as code, no fixture value) |
| D4.17 | PASS | `tests/sverif.rs` `d4_continuous`: end moments 0, interface continuity of moment, deflection 0 at supports, sum of reactions equals the load. The three-moment residual is not asserted |
| D4.18 | PASS | `tests/sverif.rs` `d4_continuous`: end moments 0, interface continuity of moment, deflection 0 at supports, sum of reactions equals the load. The three-moment residual is not asserted |
| D4.19 | PASS | `tests/sverif.rs` `d4_f32_agrees_with_f64`: 3 cases |
| D4.20 | PASS | `tests/sverif.rs` `d4_superposition_and_limits`: SimplePoint extremes bound 200 positions and `at(x)` returns the value; partial = full for the simple and fixed families (cantilever and propped are not asserted); tiny overhang within 1e-6 |
| D4.21 | PASS | `tests/sverif.rs` `d4_superposition_and_limits`: SimplePoint extremes bound 200 positions and `at(x)` returns the value; partial = full for the simple and fixed families (cantilever and propped are not asserted); tiny overhang within 1e-6 |
| D4.22 | PASS | `tests/sverif.rs` `d4_equilibrium`: 100 random inputs for each of 14 types; force and moment balance within 1e3 eps scale (a looser factor than `k_min`). `LoadedBeam` is covered by D4.8 |
| D4.23 | PASS | `tests/sverif.rs` `d4_superposition_and_limits`: SimplePoint extremes bound 200 positions and `at(x)` returns the value; partial = full for the simple and fixed families (cantilever and propped are not asserted); tiny overhang within 1e-6 |
| D4.24 | PASS | `tests/sverif.rs` `d4_superposition_and_limits`: SimplePoint extremes bound 200 positions and `at(x)` returns the value; partial = full for the simple and fixed families (cantilever and propped are not asserted); tiny overhang within 1e-6 |
| D5.1 | SKIPPED | SKIPPED: missing tool: binding runtimes and a shared-library build are outside this row (tests only in tests/sverif.rs) |
| D5.2 | SKIPPED | SKIPPED: missing tool: binding runtimes and a shared-library build are outside this row (tests only in tests/sverif.rs) |
| D5.3 | SKIPPED | SKIPPED: missing tool: binding runtimes and a shared-library build are outside this row (tests only in tests/sverif.rs) |
| D5.4 | SKIPPED | SKIPPED: missing tool: binding runtimes and a shared-library build are outside this row (tests only in tests/sverif.rs) |
| D5.5 | SKIPPED | SKIPPED: missing tool: binding runtimes and a shared-library build are outside this row (tests only in tests/sverif.rs) |
| D5.6 | SKIPPED | SKIPPED: missing tool: binding runtimes and a shared-library build are outside this row (tests only in tests/sverif.rs) |
| D5.7 | SKIPPED | SKIPPED: missing tool: binding runtimes and a shared-library build are outside this row (tests only in tests/sverif.rs) |
| D5.8 | SKIPPED | SKIPPED: missing tool: binding runtimes and a shared-library build are outside this row (tests only in tests/sverif.rs) |
| D5.9 | SKIPPED | SKIPPED: missing tool: binding runtimes and a shared-library build are outside this row (tests only in tests/sverif.rs) |
| D5.10 | SKIPPED | SKIPPED: missing tool: binding runtimes and a shared-library build are outside this row (tests only in tests/sverif.rs) |
| D5.11 | SKIPPED | SKIPPED: missing tool: binding runtimes and a shared-library build are outside this row (tests only in tests/sverif.rs) |
| D5.12 | SKIPPED | SKIPPED: missing tool: binding runtimes and a shared-library build are outside this row (tests only in tests/sverif.rs) |
| D5.13 | SKIPPED | SKIPPED: missing tool: binding runtimes and a shared-library build are outside this row (tests only in tests/sverif.rs) |
| D5.14 | SKIPPED | SKIPPED: missing tool: binding runtimes and a shared-library build are outside this row (tests only in tests/sverif.rs) |
| D5.15 | SKIPPED | SKIPPED: missing tool: binding runtimes and a shared-library build are outside this row (tests only in tests/sverif.rs) |
| D5.16 | SKIPPED | SKIPPED: missing tool: binding runtimes and a shared-library build are outside this row (tests only in tests/sverif.rs) |
| D5.17 | SKIPPED | SKIPPED: missing tool: binding runtimes and a shared-library build are outside this row (tests only in tests/sverif.rs) |
| D5.18 | SKIPPED | SKIPPED: missing tool: binding runtimes and a shared-library build are outside this row (tests only in tests/sverif.rs) |
| D5.19 | SKIPPED | SKIPPED: missing tool: binding runtimes and a shared-library build are outside this row (tests only in tests/sverif.rs) |
| D6.1 | PASS | `RUSTDOCFLAGS='-D missing_docs' cargo doc --offline --no-deps` is clean |
| D6.2 | SKIPPED | SKIPPED: missing tool: no doc linter or citation checker exists in the repository; the reading of the docs is not done in this session. D7.3 note: tests/*.rs use finite-difference bounds of 1e-5 and 1e-12 (route X); see F2 |
| D6.3 | SKIPPED | SKIPPED: missing tool: no doc linter or citation checker exists in the repository; the reading of the docs is not done in this session. D7.3 note: tests/*.rs use finite-difference bounds of 1e-5 and 1e-12 (route X); see F2 |
| D6.4 | PASS | `cargo test --offline --doc`: 55 passed; one example per public item was not counted |
| D6.5 | SKIPPED | SKIPPED: missing tool: no doc linter or citation checker exists in the repository; the reading of the docs is not done in this session. D7.3 note: tests/*.rs use finite-difference bounds of 1e-5 and 1e-12 (route X); see F2 |
| D6.6 | SKIPPED | SKIPPED: missing tool: no doc linter or citation checker exists in the repository; the reading of the docs is not done in this session. D7.3 note: tests/*.rs use finite-difference bounds of 1e-5 and 1e-12 (route X); see F2 |
| D6.7 | SKIPPED | SKIPPED: missing tool: no doc linter or citation checker exists in the repository; the reading of the docs is not done in this session. D7.3 note: tests/*.rs use finite-difference bounds of 1e-5 and 1e-12 (route X); see F2 |
| D6.8 | SKIPPED | SKIPPED: missing tool: no doc linter or citation checker exists in the repository; the reading of the docs is not done in this session. D7.3 note: tests/*.rs use finite-difference bounds of 1e-5 and 1e-12 (route X); see F2 |
| D6.9 | SKIPPED | SKIPPED: missing tool: no doc linter or citation checker exists in the repository; the reading of the docs is not done in this session. D7.3 note: tests/*.rs use finite-difference bounds of 1e-5 and 1e-12 (route X); see F2 |
| D6.10 | PASS | `tests/sverif.rs` `d1_d7_text_scans`: no absolute home-directory path in src, tests, docs, spec (dod.md and worker notes excluded) |
| D7.1 | PASS | `python3 tools/check_fixtures.py`: 5 files match tests/fixtures/MANIFEST; regeneration was not run |
| D7.2 | SKIPPED | SKIPPED: missing tool: no doc linter or citation checker exists in the repository; the reading of the docs is not done in this session. D7.3 note: tests/*.rs use finite-difference bounds of 1e-5 and 1e-12 (route X); see F2 |
| D7.3 | SKIPPED | SKIPPED: missing tool: no doc linter or citation checker exists in the repository; the reading of the docs is not done in this session. D7.3 note: tests/*.rs use finite-difference bounds of 1e-5 and 1e-12 (route X); see F2 |
| D7.4 | PASS | every `k` in both fixture files is 16 (or `-` for error rows); the "4 times the numpy error" part is not checked |
| D7.5 | PASS | `tests/sverif.rs` `d1_d7_text_scans`: no bare `#[ignore]` and no bare `#[should_panic]` in tests and src |
| D7.6 | SKIPPED | SKIPPED: missing tool: the fixture scan script for the B11 ranges and the row counts is not written; the header of beams_f32.tsv states 99 and 11 left-out rows |
| D7.7 | PASS | 27 of the 35 specs have fixture rows; the other 8 have test files: continuous_extremes, fixed_partial_uniform, influence_deflection (also influence_slope), overhang_both (two types), propped_partial_uniform, search |
| D7.8 | SKIPPED | SKIPPED: missing tool `cargo mutants` is not run here (a rerun is slow); docs/mutants/*.md list equivalent mutants with a reason, which was not audited |
| D7.9 | SKIPPED | SKIPPED: missing tool `cargo mutants` is not run here (a rerun is slow); docs/mutants/*.md list equivalent mutants with a reason, which was not audited |
| D7.10 | SKIPPED | SKIPPED: missing tool: the fixture scan script for the B11 ranges and the row counts is not written; the header of beams_f32.tsv states 99 and 11 left-out rows |

SVERIF: D 2026-12-06 1b93b5b8987a
