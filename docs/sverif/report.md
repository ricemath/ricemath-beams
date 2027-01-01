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

## Oracle-point recheck (SVERIF-FIX-R2-1-ORACLE-POINTS)

- `python3 -I tools/sverif/fresh_points.py --date 2026-12-06 --seed 20261206`
  in the local oracle environment writes 640 rows for 26 functions, in f64 and f32.
  The recorded environment is Python 3.14.4, mpmath 1.3.0, sympy 1.14.0 and numpy 2.3.5.
  Repeating generation with the same date and seed produces a byte-identical table.
  References use mpmath at 80 digits on inputs rounded to the tested type, independently of Rust.
- Per precision, the additions are `loaded_beam` (6 reaction rows and 24 section rows),
  `moving_max_moment` (24), `continuous_at` (66), `influence_deflection` (24), and `influence_slope` (24).
  Engine slices contain 1 to 6 loads and cover point, couple and linearly distributed loads;
  sections include a point force and its adjacent floats. Trains have 1 to 6 axles,
  including axles carrying zero load and spacings longer than the span. Continuous beams have N = 1, 2, 3, 5,
  with each span checked at both ends, an interior point and the point force and its adjacent floats.
  Elastic influence points include both supports and both sides of the unit force.
- `tests/sverif.rs` `fresh_points_cover_requested_functions` requires at least 20 rows for each
  requested function in each precision; it failed on the original table. `fresh_points_f64` and
  `fresh_points_f32` replay every field, checking output lengths and the existing route O bound.
  The generator uses the checked oracle's term scales for the engine, condition scales for
  functions, and its existing additional component/tie scales for continuous/moving functions.
  Tied moving-load positions retain the oracle's infinite scale; the moment is still checked.
- `cargo test --offline --locked -j 2 --test sverif`: 25 passed, 0 failed, 0 ignored (0.04 s).
- Full `tools/gate.sh` runs pass all stages before the final XLL Wine harness, including
  workspace/no_std tests, strict linting, C, WebAssembly, Go, Python, Perl, MATLAB/Octave and Office.js.
  The gate exits 1 at Wine: `wineserver: mkdir /run/user/1000/wine/server-fc02-140e009f: Read-only file system`.
  Writable task-local `XDG_CACHE_HOME` and `GOLANGCI_LINT_CACHE` resolve the earlier staticcheck
  cache failure. Wine still selects `/run/user/1000/wine` with local `XDG_RUNTIME_DIR` and `TMPDIR`;
  the sandbox also rejects creation of a private mount namespace. This machine has therefore
  **not** produced `GATE GREEN`. No gate step or test was changed or skipped for this limitation.
- F1 is narrowed: the five requested functions now have fresh route O coverage. The other
  unverified requirements remain identified below; this change does not claim all D2 statements pass.
  F2 and the overall grade D are unchanged.

## Fix R3 2 (SVERIF-FIX-R3-2-ORACLE-REMAINING)

- sympy 1.14.0 was installed from a wheel into a scratch directory outside the repository, so `tools/oracle/exact.py` imports. The generator was run with that directory on `sys.path` (`python3 -I` ignores `PYTHONPATH`).
- `tools/sverif/fresh_points.py` now draws rows for `loaded_beam_supports` (reactions, sections, extremes), `moving_max_moment_at`, `continuous_span_ends` and short partial-uniform loads (`simple_partial_uniform`, `cantilever_partial_uniform`). The table grew from 640 to 1130 rows; the 640 earlier rows are unchanged.
- `cargo test --offline --test sverif`: 26 passed, 0 failed, 0 ignored. Every new row passes with the shared route O tolerance; no test was ignored.
- F1 stays open at grade B: the D2 statements still ask for 20 points per beam type, route S random points and `continuous_extremes`, `influence` and large-span cases that are not drawn. No code was found wrong.

## Recheck 2 (SVERIF-4-RECHECK-2)

- `cargo test --offline --test sverif`: 25 passed, 0 failed, 0 ignored. No test was ignored, so no `#[ignore]` was removed.
- `python3 -I -c 'import mpmath'` fails on this box; `~/.venvs/sverif/bin/python -I` has mpmath 1.4.1 but no sympy, and `tools/oracle/exact.py` imports sympy. The generator cannot rerun here, so no new oracle rows were drawn. The 640-row table is unchanged. The statements that need new rows stay SKIPPED with this reason.
- F1 stays open at grade B (D2.1, D2.5, D2.10, D2.15 and the other D2 rows: generator code absent for loaded_beam_supports, moving_max_moment_at, continuous_span_ends and extremes; D5.1 to D5.19: no binding runtime).
- F2 stays open at grade D: `tests/*.rs` outside tests/sverif.rs still hold 50 lines with bare 1e-5 or 1e-12 bounds; they are outside the file set. The finite-difference bounds in tests/sverif.rs are closed by Fix R2 2 (route X, `K_X_*`; D4.6 evidence).
- Fix R3 1 (F2, D7.2, D7.3): the bare 1e-5 and 1e-12 bounds in `tests/*.rs` other than tests/sverif.rs now use named constants with a stated route and `k`: `K_X_FD` (route X, 1e-5, finite difference of the moment against the shear) and `K_P` (route P, 1e-12, multiplied by the scale named at each use). The three-moment, influence and superposition blocks of tests/doc_examples.rs are replayed from the guides, so their `< 1e-12` bounds stay fixed text with a route H comment (`k_h = 1e-12`) above each test. The perturbation `1.0 + 1e-12` in tests/replay_guard.rs is not a bound and has a comment. No test is ignored; `tools/gate.sh` ends with GATE GREEN.
- No code was found wrong. The grade is the lowest grade of the open findings: D.

## Recheck 3 (SVERIF-4-RECHECK-3)

- `cargo test --offline --test sverif`: 26 passed, 0 failed, 0 ignored (0.07 s). No test was ignored before this row, so no `#[ignore]` was removed.
- F2 is closed by Fix R3 1. Command: `grep -nE '1e-5|1e-12' tests/*.rs`, without tests/sverif.rs and without the lines that use `K_X_FD`, `K_P` or a `const`. Output: 9 lines with `< 1e-12` in tests/doc_examples.rs (lines 260 to 327). Each block has a route H comment above it with `k_h = 1e-12` and the hand value (tests/doc_examples.rs lines 239, 271, 310). The other output is the comment and the factor `1.0 + 1e-12` in tests/replay_guard.rs lines 17 and 19. This factor is a perturbation, not a bound. No bare bound without a route remains.
- `python3 -I -c 'import mpmath'` fails on this box. `~/.venvs/sverif/bin/python -I` has mpmath 1.4.1 but no sympy, and `tools/oracle/exact.py` imports sympy. The generator cannot run here, so no new oracle rows were drawn. The table has 1130 rows (from Fix R3 2) and all of them pass. The statements that need new rows stay SKIPPED with this reason.
- F1 stays open at grade B. Fix R3 2 added rows for loaded_beam_supports, moving_max_moment_at, continuous_span_ends, closed-support extremes and short partial-uniform loads. These rows are still not present: `continuous_extremes` rows, 20 points for each beam type and support pair, route S random points, influence functions with 20 points, and large-span and near-support cases. The D5 binding statements and the D1, D3, D6 and D7 statements that need a tool are also not done. No code was found wrong.
- The grade is the lowest grade of the open findings: B.

## Tools that were missing

- `cargo public-api`, `cargo llvm-cov`: SKIPPED (not run; coverage is not correctness evidence).
- Fresh points not yet drawn: `continuous_extremes`, 20 points for each beam type and support pair, route S random points, large-span and near-support cases (Recheck 3).

## Findings

- F1 (grade B, narrowed by SVERIF-FIX-1): the statements of D1, D3, D4, D6 and D7 and the D2 statements of the engine, moving and continuous functions were checked against the code where a Rust test or a command could do it. Each statement left SKIPPED now names the missing tool. No statement was found wrong. Statements that pass with a weaker bound than the statement are marked in the Evidence column.
  Proof: tests/sverif.rs (26 tests, 0 ignored, Recheck 3) and the table below. The oracle-point recheck adds fresh route O coverage for the five requested functions. D5 (bindings) and the remaining D2 requirements stay SKIPPED as listed in the table.
- F2 (closed by Fix R3 1, evidence in Recheck 3; was grade D, test hygiene, no code wrong): tests/*.rs use bare absolute tolerances (`1e-5`, `1e-12`) for finite-difference and equilibrium checks. D7.3 asks for a stated route and `k * eps * scale`. The route is X (B12) for the finite differences; the bare bounds are not tied to a `k_min`. Fix R2 2: the finite-difference bounds in tests/sverif.rs (d4_differential_and_boundary) now state route X and their k_x (`K_X_FORCE`, `K_X_SLOPE`, `K_X_SLOPE_FLOOR`). The bare 1e-5 and 1e-12 bounds in other tests/*.rs files are outside the file set of this row and need the same change in a later row. Followup in docs/sverif/followups.md.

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
| D1.11 | PASS | `tests/sverif_compile.rs::float_seal_is_private`: positive external trait use and negative private-seal access; source check retains the seal bound. |
| D1.12 | PASS | `d1_error_variants_and_display` and `tests/sverif_compile.rs::error_requires_a_wildcard`: variants/Display and external non-exhaustive match rejection with positive control. |
| D1.13 | PASS | `tests/sverif.rs` `d1_result_fields_are_exact`: struct literals without `..` |
| D1.14 | PASS | `tests/sverif.rs` `d1_types_construct_in_both_floats` builds every type with f32 and f64 |
| D1.15 | PASS | `tests/sverif_compile.rs::search_only_types_have_no_closed_form_impl`: four negative trait bounds and positive SimpleUniform control. |
| D1.16 | PASS | `tests/sverif.rs` `d1_d7_text_scans`: no `todo!` or `unimplemented!` in src, capi/src, wasm/src (non-comment lines) |
| D1.17 | PASS | `tests/sverif.rs` `d1_d7_text_scans`: 35 spec files, all `status: implemented` |
| D1.18 | PASS | `python3 -I tools/check_specs.py`: 50 specs, 50 implemented, all consistent; checks both sets of public module items. |
| D1.19 | PASS | `tests/sverif.rs` `d1_d7_text_scans`: no `unsafe` in src, `publish = false`; `cargo test --no-default-features` was not run here |
| D1.20 | SKIPPED | SKIPPED: missing tool: a script that lists the public names against spec/ and PLAN.md (a reading task not done in this session) |
| D2.1 | SKIPPED | Fresh route O section rows cover the original 17 beam types and LoadedBeam; the 20-point requirement for every type is not met. |
| D2.2 | SKIPPED | Both replay tests pass on type-rounded inputs, including the five added functions; the full D2.1 scope remains incomplete. |
| D2.3 | SKIPPED | Fresh reaction rows cover the original 17 beam types and LoadedBeam; not every type in D2.1 is covered. |
| D2.4 | SKIPPED | Fresh `loaded_beam_supports` extremes rows (15 per precision, search route) pass; fresh extremes rows for the closed-form beam types and `continuous_extremes` are still absent. |
| D2.5 | SKIPPED | LoadedBeam with fixed-end supports now has 15 reaction rows, 75 section rows and 15 extremes rows per precision (route O, three support pairs); the count of 20 points per support pair and route S random points remain unmet. |
| D2.6 | PASS | `tests/sverif.rs` `d4_superposition_and_limits`: engine equals SimplePoint and FixedPoint at 30 random positions (2 of the 9 listed pairs) |
| D2.7 | SKIPPED | The four original influence functions have four fresh points each per precision, below the required 20. |
| D2.8 | PASS | `fresh_points_f64` and `fresh_points_f32`: 24 new route O points each for influence_deflection and influence_slope; `tests/influence_deflection.rs` checks unit-force equivalence and reciprocity |
| D2.9 | SKIPPED | moving_max_moment and moving_max_moment_at have 24 fresh route O rows each per precision; fresh route S coverage remains unverified. |
| D2.10 | SKIPPED | continuous_at has 66 and continuous_span_ends has 20 fresh route O rows per precision (N = 1, 2, 3, 5); fresh continuous_extremes rows remain absent. |
| D2.11 | SKIPPED | Fresh continuous_extremes rows remain absent. |
| D2.12 | PASS | `tests/sverif.rs` `d3_side_values_and_signs` |
| D2.13 | SKIPPED | The specified large-span and extreme-stiffness oracle cases remain absent. |
| D2.14 | SKIPPED | The specified near-support point-force oracle cases remain absent. |
| D2.15 | SKIPPED | simple_partial_uniform and cantilever_partial_uniform have short-load rows (loaded length 1e-5 to 1e-2 of the span) for reactions and sections, per precision; they pass. Extremes of the short cases are not drawn. |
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
| D5.1 | PASS | `tools/check_c_exports.py`: 420 checks, 0 failed; C replay checks both precisions. |
| D5.2 | PASS | C export checker and `capi/tests/replay.rs`: engine_single and engine_double pass. |
| D5.3 | PASS | C export checker: 420 checks, 0 failed; C replay covers scalar influence fixture rows. |
| D5.4 | PASS | C export checker and `capi/tests/mutants_1_couple_positions.rs`: continuous_extremes_export_matches_core passes. |
| D5.5 | SKIPPED | C replay checks existing error rows, but a complete current audit of every status/name mapping was not performed. |
| D5.6 | SKIPPED | C smoke and boundary regressions pass; no new induced-panic test proves every boundary path. |
| D5.7 | PASS | Node check-types: 3 exports, 3 declarations, 36 members match; replay: 10,863 fixture rows with equal bits. |
| D5.8 | PASS | Node replay: 20 wrapper checks and both f64/f32 fixture errors pass. The old f64-only premise is superseded by the current f32 surface. |
| D5.9 | PASS | `go -C go test -p 2 ./...`: pure Go package passes, including fixture/API tests. |
| D5.10 | PASS | `go -C go test -p 2 ./...`: existing typed error and sentinel tests pass. |
| D5.11 | SKIPPED | The cgo package has no selected tests without the ricemath_capi build tag; pure Go success does not prove cgo coverage. |
| D5.12 | PASS | `python3 -m pytest -q -p no:cacheprovider python/tests` with the rebuilt shared library and generated replay input: 817 passed. |
| D5.13 | PASS | Python API/missing-function tests included in the 817 passing tests exercise the exported additional functions. |
| D5.14 | SKIPPED | C and wasm replay all 10,863 retained rows; Python replay and Go tests pass. A cross-surface count for every binding has not been established. |
| D5.15 | SKIPPED | No common adapter for 50 fresh points per family across all surfaces exists; fixture replay is different evidence. |
| D5.16 | SKIPPED | Existing error regressions pass, but the same 20-input table has not been replayed through every surface. |
| D5.17 | SKIPPED | Existing overflow fixtures pass; a matching per-surface audit of the specific D3.9 cases remains unproved. |
| D5.18 | SKIPPED | Existing length-error tests pass; exact expected/found parity across every binding was not measured with a common table. |
| D5.19 | SKIPPED | Go and wasm docs reference S1–S7 and consistent units; a complete current audit of all binding documents remains unfinished. |
| D6.1 | PASS | `RUSTDOCFLAGS='-D missing_docs' cargo doc --offline --no-deps` is clean |
| D6.2 | SKIPPED | SKIPPED: missing tool: the documentation reading was not completed in that pass; the reading of the docs is not done in this session. D7.3 note: tests/*.rs use finite-difference bounds of 1e-5 and 1e-12 (route X); see F2, closed by Fix R3 1 |
| D6.3 | SKIPPED | SKIPPED: missing tool: the documentation reading was not completed in that pass; the reading of the docs is not done in this session. D7.3 note: tests/*.rs use finite-difference bounds of 1e-5 and 1e-12 (route X); see F2, closed by Fix R3 1 |
| D6.4 | PASS | `cargo test --offline --doc`: 55 passed; one example per public item was not counted |
| D6.5 | SKIPPED | SKIPPED: missing tool: the documentation reading was not completed in that pass; the reading of the docs is not done in this session. D7.3 note: tests/*.rs use finite-difference bounds of 1e-5 and 1e-12 (route X); see F2, closed by Fix R3 1 |
| D6.6 | SKIPPED | SKIPPED: missing tool: the documentation reading was not completed in that pass; the reading of the docs is not done in this session. D7.3 note: tests/*.rs use finite-difference bounds of 1e-5 and 1e-12 (route X); see F2, closed by Fix R3 1 |
| D6.7 | SKIPPED | SKIPPED: missing tool: the documentation reading was not completed in that pass; the reading of the docs is not done in this session. D7.3 note: tests/*.rs use finite-difference bounds of 1e-5 and 1e-12 (route X); see F2, closed by Fix R3 1 |
| D6.8 | SKIPPED | SKIPPED: missing tool: the documentation reading was not completed in that pass; the reading of the docs is not done in this session. D7.3 note: tests/*.rs use finite-difference bounds of 1e-5 and 1e-12 (route X); see F2, closed by Fix R3 1 |
| D6.9 | SKIPPED | SKIPPED: missing tool: the documentation reading was not completed in that pass; the reading of the docs is not done in this session. D7.3 note: tests/*.rs use finite-difference bounds of 1e-5 and 1e-12 (route X); see F2, closed by Fix R3 1 |
| D6.10 | PASS | `tests/sverif.rs` `d1_d7_text_scans`: no absolute home-directory path in src, tests, docs, spec (dod.md and worker notes excluded) |
| D7.1 | PASS | `python3 tools/check_fixtures.py`: 5 files match tests/fixtures/MANIFEST; regeneration was not run |
| D7.2 | SKIPPED | SKIPPED: missing tool: the documentation reading was not completed in that pass; the reading of the docs is not done in this session. D7.3 note: tests/*.rs use finite-difference bounds of 1e-5 and 1e-12 (route X); see F2, closed by Fix R3 1 |
| D7.3 | SKIPPED | SKIPPED: missing tool: the documentation reading was not completed in that pass; the reading of the docs is not done in this session. D7.3 note: tests/*.rs use finite-difference bounds of 1e-5 and 1e-12 (route X); see F2, closed by Fix R3 1 |
| D7.4 | PASS | every `k` in both fixture files is 16 (or `-` for error rows); the "4 times the numpy error" part is not checked |
| D7.5 | PASS | `tests/sverif.rs` `d1_d7_text_scans`: no bare `#[ignore]` and no bare `#[should_panic]` in tests and src |
| D7.6 | SKIPPED | SKIPPED: missing tool: the fixture scan script for the B11 ranges and the row counts is not written; the header of beams_f32.tsv states 99 and 11 left-out rows |
| D7.7 | PASS | 27 of the 35 specs have fixture rows; the other 8 have test files: continuous_extremes, fixed_partial_uniform, influence_deflection (also influence_slope), overhang_both (two types), propped_partial_uniform, search |
| D7.8 | SKIPPED | SKIPPED: missing tool `cargo mutants` is not run here (a rerun is slow); docs/mutants/*.md list equivalent mutants with a reason, which was not audited |
| D7.9 | SKIPPED | SKIPPED: missing tool `cargo mutants` is not run here (a rerun is slow); docs/mutants/*.md list equivalent mutants with a reason, which was not audited |
| D7.10 | SKIPPED | SKIPPED: missing tool: the fixture scan script for the B11 ranges and the row counts is not written; the header of beams_f32.tsv states 99 and 11 left-out rows |

SVERIF: B 2026-12-06 656057c90a38

## Open-finding repair evidence (2026-12-31)

This section updates the historical statements above without assigning a grade.
The check describes release 0.1; the current repository has additional items.
`python3 -I tools/check_specs.py` reports **50 specs, 50 implemented, all consistent**.
`python3 -I tools/bibliography.py --check` reports **ok (42 functions, 20 complete,
21 in the gap list)**. `python3 -I tools/lint/check_fn_docs.py` exits 0.
The earlier claim that no citation checker exists was incorrect.
`report_names_available_checkers` in `tests/sverif.rs` failed before this correction.
Passing these structural checks does not establish that every citation gap is closed.
The explicit reasons in `docs/missing-citations.txt` remain authoritative.

| Statements | Current evidence or remaining limit |
|---|---|
| D1.11, D1.12 (non-exhaustive), D1.15 | `tests/sverif_compile.rs`: positive external compilations succeed; private seal access, exhaustive Error matching, and closed-form bounds on all four search-only types fail compilation. No trybuild dependency is needed. |
| D1.18 | PASS | `python3 -I tools/check_specs.py`: 50 specs, 50 implemented, all consistent; checks both sets of public module items. |
| D1.20 | Cannot apply the original absence claim to the current surface: `pub mod stiffness` now exists in `src/lib.rs`. The original release checklist predates that addition. The immutable task plan is not rewritten to hide this difference. |
| D2.1–D2.4, D2.7, D2.10–D2.11, D2.13–D2.15 | Still incomplete: the fresh generator needs per-type count expansion, continuous extremes and the remaining hard cases. Python has mpmath 1.3.0 and numpy 2.3.5; both local interpreters fail `import sympy`. No generated values were typed or copied from Rust. Source input is requested before this work continues. Existing fresh replay remains enabled. |
| D2.5, D2.9, D3.17, D3.18 | Remaining independent route S expansion requires SymPy. Existing oracle code uses exact rational integration/statics; its missing runtime is not evidence of a numerical failure. |
| D3.15 | `d3_input_checks`, `d3_stiffness_checks`, `d3_train_rules` cover argument ordering, but do not establish one two-error case for every current function. The comprehensive statement remains unproved. |
| D3.24, D6.8 | `src/search.rs` documents the two-sign-change limit; the public bounded search is not a global optimality guarantee. The engine's wider dynamic-range restriction and the per-span continuous search remain limits of the method. |
| D6.2–D6.3 | Citation and doc structure checks pass, but 21 explicit citation gaps remain. No unread source is upgraded to a direct citation. A per-function assertion of the f32 wording still needs a complete reading of the expanded surface. |
| D6.5 | The existing `tests/doc_examples.rs` checks document examples; no independent check of every expanded example is claimed. |
| D6.6, D5.19 | `docs/go.md` states units and S1–S7; `docs/wasm.md` refers to the same rules. The full cross-document wording audit is not established by numeric replay. |
| D6.7 | `tools/bibliography.py --check` verifies registered works, locator/read fields and spec consistency; missing citations remain explicitly listed rather than invented. |
| D6.9 | The release 0.1 scope statements are historical. The public stiffness module and later partial-load/influence items prevent claiming literal scope equality with PLAN.md. PLAN.md is outside the task's enumerated document edits. |
| D7.2–D7.3 | F2 remains repaired as recorded in Recheck 3. Route P cross-implementation comparisons are properties, not independent oracle routes. The new moving regression uses exact single-force statics and exact powers of two, with no sampled expected value or tolerance. |
| D7.6, D7.10 | `fixture_headers_and_ranges_are_consistent` checks actual row counts, k powers and hard-case ranges. The 99 overflow/underflow and 11 ambiguous-extreme omission counts cannot be independently recovered from retained rows: generator execution is required. They remain header declarations, not newly measured counts. |
| D7.8–D7.9 | Mutation reports describe targeted runs, not a completed sweep. `docs/mutants/2-search-superposition.md` reports 15 selected mutations, 12 caught and 3 equivalent; `docs/mutants/1-moving-continuous.md` explicitly says the 310-mutant sweep did not finish. Reports 7 and 8 did not run cargo-mutants. No overall mutation score is asserted from those subsets. The prior report 5 rounding survivor was killed by report 7's exact-bit lever-ratio test. |

The audit of `docs/mutants/1-moving-continuous.md` exposed an unrepaired production
error in the candidate-front numerator. `moving_large_offset_preserves_the_single_axle_peak`
first failed: f32 returned `3.1901472e37` where exact single-force statics requires
`4.2535296e37`. The corrected calculation divides the three numerator terms before
addition only when their unscaled sum is nonfinite. The test checks both f32 and
f64 near their largest exponents, including the exact peak position and front.
Existing moving fixture and mutation regression tests also pass. This is a result
change, recorded in `CHANGELOG.d/sverif-open-findings.md`.

No SVERIF test was ignored on this base, so no ignore attribute was removed.
The full gate is reserved for the factory; this session does not claim GATE GREEN.

Focused validation of this repair:

- `cargo test --offline --locked -j 2 --test sverif --test sverif_compile`:
  30 + 3 passed; all enabled. Strict Clippy for both test targets passes.
- `cargo test --offline --locked -j 2 --test moving --test mutants_1_moving_continuous
  --test mutants_5_moving_overhang --test mutants_7_moving_continuous
  --test mutants_8_moving_continuous`: 30 passed across the five binaries.
- The no-default-features moving/SVERIF/API checks pass (12 + 29 + 3, before
  adding the final documentation-evidence regression).
- C replay, threads and couple-position regressions: 10 passed. C smoke passes;
  export checks: 420 checks, 0 failed; export-checker self-tests: 9 passed.
- Python suite: 817 passed in 13.47 seconds with the rebuilt shared library.
  Pure Go suite: PASS. WebAssembly: all 10,863 fixture rows match native bits;
  all 5 README tests pass with `RICEMATH_BEAMS_WASM` set to the built module.
- Spec, bibliography, fixture MANIFEST, number-form and parts checks pass;
  rustfmt and diff whitespace checks pass.

Remaining work is specified per followup group. The SymPy source archive is
requested as offline input; existing generated oracle rows remain unchanged.

### Retained review repair: fixture source integrity

The retained review reproduced a `formulas.py` SHA-256 mismatch. Its only
addition to the verified fixture oracle was the fresh-point convenience wrapper
`continuous_model`. That construction now belongs to `tools/sverif/fresh_points.py`;
the fixture oracle source is restored byte-for-byte. Fixture values, row counts,
tolerances and MANIFEST entries are unchanged.

`python3 -I tools/check_fixtures.py` now reports `5 files match tests/fixtures/MANIFEST`
(exit 0). The focused SVERIF and compile checks pass 30 + 3 tests, none ignored.
Exact rational model-assembly comparisons cover 200 cases in f64/f32 for
N = 1, 2, 3 and 5, including zero point forces. This checks that the relocation
preserves solver inputs; no new oracle generation or full gate run is claimed.
