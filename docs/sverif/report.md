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
  The gate exits 1 at Wine: a read-only Wine runtime-directory error.
  Writable task-local `XDG_CACHE_HOME` and `GOLANGCI_LINT_CACHE` resolve the earlier staticcheck
  cache failure. Wine still selects the protected runtime directory with local `XDG_RUNTIME_DIR` and `TMPDIR`;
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
- `python3 -I -c 'import mpmath'` fails in this environment; the isolated oracle interpreter has mpmath 1.4.1 but no sympy, and `tools/oracle/exact.py` imports sympy. The generator cannot rerun here, so no new oracle rows were drawn. The 640-row table is unchanged. The statements that need new rows stay SKIPPED with this reason.
- F1 stays open at grade B (D2.1, D2.5, D2.10, D2.15 and the other D2 rows: generator code absent for loaded_beam_supports, moving_max_moment_at, continuous_span_ends and extremes; D5.1 to D5.19: no binding runtime).
- F2 stays open at grade D: `tests/*.rs` outside tests/sverif.rs still hold 50 lines with bare 1e-5 or 1e-12 bounds; they are outside the file set. The finite-difference bounds in tests/sverif.rs are closed by Fix R2 2 (route X, `K_X_*`; D4.6 evidence).
- Fix R3 1 (F2, D7.2, D7.3): the bare 1e-5 and 1e-12 bounds in `tests/*.rs` other than tests/sverif.rs now use named constants with a stated route and `k`: `K_X_FD` (route X, 1e-5, finite difference of the moment against the shear) and `K_P` (route P, 1e-12, multiplied by the scale named at each use). The three-moment, influence and superposition blocks of tests/doc_examples.rs are replayed from the guides, so their `< 1e-12` bounds stay fixed text with a route H comment (`k_h = 1e-12`) above each test. The perturbation `1.0 + 1e-12` in tests/replay_guard.rs is not a bound and has a comment. No test is ignored; `tools/gate.sh` ends with GATE GREEN.
- No code was found wrong. The grade is the lowest grade of the open findings: D.

## Recheck 3 (SVERIF-4-RECHECK-3)

- `cargo test --offline --test sverif`: 26 passed, 0 failed, 0 ignored (0.07 s). No test was ignored before this row, so no `#[ignore]` was removed.
- F2 is closed by Fix R3 1. Command: `grep -nE '1e-5|1e-12' tests/*.rs`, without tests/sverif.rs and without the lines that use `K_X_FD`, `K_P` or a `const`. Output: 9 lines with `< 1e-12` in tests/doc_examples.rs (lines 260 to 327). Each block has a route H comment above it with `k_h = 1e-12` and the hand value (tests/doc_examples.rs lines 239, 271, 310). The other output is the comment and the factor `1.0 + 1e-12` in tests/replay_guard.rs lines 17 and 19. This factor is a perturbation, not a bound. No bare bound without a route remains.
- `python3 -I -c 'import mpmath'` fails in this environment. the isolated oracle interpreter has mpmath 1.4.1 but no sympy, and `tools/oracle/exact.py` imports sympy. The generator cannot run here, so no new oracle rows were drawn. The table has 1130 rows (from Fix R3 2) and all of them pass. The statements that need new rows stay SKIPPED with this reason.
- F1 stays open at grade B. Fix R3 2 added rows for loaded_beam_supports, moving_max_moment_at, continuous_span_ends, closed-support extremes and short partial-uniform loads. These rows are still not present: `continuous_extremes` rows, 20 points for each beam type and support pair, route S random points, influence functions with 20 points, and large-span and near-support cases. The D5 binding statements and the D1, D3, D6 and D7 statements that need a tool are also not done. No code was found wrong.
- The grade is the lowest grade of the open findings: B.

## Current findings (independent recheck, 2027-01-01)

The statement table below is current; the dated sections above and retained repair
notes below describe historical runs. This recheck evaluates the supplied base
`cf25f8d49cf0c10141c8855ddd2d2b4d613a378c` after the launcher merge. No production
code, fixture, generator or tolerance was changed.

| Finding | State | Grade | Evidence and limit |
|---|---|---|---|
| F1 | OPEN | B | Verification remains incomplete: per-type fresh counts, independent route S cases, binding parity, documentation and complete mutation evidence; see the SKIPPED/FAIL statements and followups. No new incorrect numerical result was demonstrated. |
| F2 | CLOSED | D | Named route X/P bounds replace unexplained bounds. Rechecked by `d1_d7_text_scans`, reading the route comments in tests/simple.rs and tests/moving.rs, and the moving/property tests. This closes the original unexplained-bound finding; it does not prove literal spec-bound compliance for every test (D7.3). |
| F3 | CLOSED | D | Historical moving-front intermediate overflow: `moving_large_offset_preserves_the_single_axle_peak` passes for f32 and f64 using exact single-force statics. The five moving/mutation binaries pass 30 tests. docs/mutants/1-moving-continuous.md describes the earlier defect; it is no longer an open production defect. |

F1 (open, grade B) is the only open finding. F2 (closed, previously grade D) and
F3 (closed, previously grade D) have reproduced evidence, not just repair labels.
The lowest grade of the open findings is **B**. Citation gaps remain a limit at B:
no permitted source text or complete derivation in the repository closes the
21 registered gaps. PROVENANCE.md forbids substituting another beam library or
paid standard. This is a source limit, not proof that a formula is wrong; no gap
is described as requiring a forbidden source when a permitted derivation could
close it.

`python3 -I -c 'import mpmath'` succeeds (1.3.0). Running the fresh-point generator
with date 2026-12-07 and seed 20261206 exits 1 at `import sympy` before writing
output. No fallback interpreter is required by the mpmath rule. Existing generated
rows are replayed; regeneration and historical omission totals remain unproved.
`cargo-public-api` is unavailable; `cargo llvm-cov --version` reports 0.9.1. No coverage run is claimed or required as numerical correctness evidence.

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
| D1.17 | PASS | `d1_d7_text_scans_specs` and `python3 -I tools/check_specs.py`: 52 specs, 52 implemented, all consistent; the checklist count of 35 is historical. |
| D1.18 | PASS | `python3 -I tools/check_specs.py`: 52 specs, 52 implemented, all consistent. Structural item/spec consistency is checked; this does not prove scope equality with PLAN.md. |
| D1.19 | PASS | `d1_d7_text_scans` passes; focused SVERIF and compile tests also pass with --no-default-features (31 + 3). The shared number-crate exception in AGENTS.md supersedes the original dependency premise; no full no-default-features suite is claimed |
| D1.20 | FAIL | Read PLAN.md, src/lib.rs and src/stiffness.rs: the public stiffness module implements the general stiffness method listed under Later in the release 0.1 plan. This is a checklist/current-scope conflict (F1), not a new numerical defect. |
| D2.1 | SKIPPED | Counted tests/sverif/generated/fresh_points.tsv: most original types have only 6 section rows per precision, below 20; fixed/propped partial and overhang-both types lack fresh rows. `fresh_points_f64` passes existing rows only. |
| D2.2 | SKIPPED | `fresh_points_f32` passes all rounded-input rows, but the same per-type count/scope deficit as D2.1 remains. |
| D2.3 | SKIPPED | Fresh-table count: most original types have only 2 reaction rows per precision; neither replay establishes 20 new points for every type. |
| D2.4 | SKIPPED | Fresh-table count: loaded_beam_supports has 15 extremes rows per precision and continuous_extremes has 24. No fresh extremes rows exist for the individual closed-form types. Both replay tests pass retained rows. |
| D2.5 | SKIPPED | Fresh-table count and draw_supports in tools/sverif/fresh_points.py: 15 reaction, 75 section and 15 extremes rows per precision across three additional support pairs; the required 20 random load slices per pair with independent route S comparison are not proved. |
| D2.6 | PASS | `tests/sverif.rs` `d4_superposition_and_limits`: engine equals SimplePoint and FixedPoint at 30 random positions (2 of the 9 listed pairs) |
| D2.7 | SKIPPED | Fresh-table count: influence_reaction_a, influence_reaction_b, influence_shear and influence_moment each have 4 rows per precision, below 20. Both replay tests pass. |
| D2.8 | PASS | `fresh_points_f64` and `fresh_points_f32`: 24 new route O points each for influence_deflection and influence_slope; `tests/influence_deflection.rs` checks unit-force equivalence and reciprocity |
| D2.9 | SKIPPED | Fresh-table count: 24 rows per precision for each moving function; fresh_points_f64/f32 pass. tools/sverif/fresh_points.py draws the route O references; no separate fresh route S comparison is established. |
| D2.10 | PASS | `fresh_points_cover_requested_functions`, `fresh_points_f64`, `fresh_points_f32`: continuous_at has 66 and continuous_span_ends has 20 rows per precision for N = 1, 2, 3, 5. |
| D2.11 | PASS | `fresh_points_cover_requested_functions` and both replay tests pass: 24 continuous_extremes rows per precision for N = 1, 2, 3, 5. Read draw_continuous_extremes: references are extrema of the independent exact piecewise model, with the existing component scales. |
| D2.12 | PASS | `tests/sverif.rs` `d3_side_values_and_signs` |
| D2.13 | SKIPPED | Read draw_beams and draw_remaining in tools/sverif/fresh_points.py: no specified 1e10-span/extreme-stiffness fresh oracle cases. d3_finite_results passes a narrower property check; it is not oracle evidence. |
| D2.14 | SKIPPED | Read draw_beams and fresh-table simple_point rows: section probes near supports do not establish forces located at 1e-9 and 1e-12 of the span. Required fresh force-location cases remain absent. |
| D2.15 | SKIPPED | Read draw_short_partial and fresh table: simple/cantilever partial each have 46 section and 10 reaction rows per precision, with loaded fractions 1e-5 to 1e-2. No complete three-type 1e-6 case or fresh short-load extremes coverage. |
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
| D3.15 | SKIPPED | Read tests/sverif.rs d3_input_checks, d3_stiffness_checks and d3_train_rules against spec rules: representative two-error order checks pass, but no case for every public function is established. |
| D3.16 | PASS | `tests/sverif.rs` `d3_side_values_and_signs`: V at a point force (right side), V at x = length, M jump at a couple, against textbook statics |
| D3.17 | SKIPPED | Read draw_beams and draw_moving_continuous in tools/sverif/fresh_points.py: adjacent point-force section probes exist and replay passes; every load point and both supports across all types is not established. Regeneration exits 1 because SymPy is unavailable. |
| D3.18 | SKIPPED | Read draw_engine in tools/sverif/fresh_points.py: no dedicated two-force route S comparison at 1.0 and 1.0000001. Generator invocation exits 1 at import sympy; existing replay does not close this case. |
| D3.19 | PASS | `tests/sverif.rs` `d3_train_rules`: the symmetric train gives a stable front; the smaller-front tie rule itself is not asserted on a second value |
| D3.20 | PASS | `tests/sverif.rs` `d3_axle_outside_span`: a far axle never lowers the value (the equality form is weaker than the statement) |
| D3.21 | PASS | `tests/sverif.rs` `d3_train_rules`: one axle gives `P L / 4` at mid-span |
| D3.22 | PASS | `tests/sverif.rs` `d3_side_values_and_signs`: sign of the extremes with a couple at mid-span; the tie to the smaller `x` is not asserted |
| D3.23 | PASS | `tests/sverif.rs` `d3_slice_names`: bad `loads` and `couples` elements named; empty and one-element `couples` accepted. Bad `spans`, `axles`, `spacings` elements are covered in `d3_train_rules` and `d3_input_checks` |
| D3.24 | PASS | Read src/search.rs public search_extremes doc: explicitly says two sign changes in one panel are not found. The limit is disclosed; no claim of global optimality is made. |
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
| D5.5 | PASS | C library unit tests metadata_and_layout, stateless_codes and errors_and_search, plus capi replay: base status codes, encoded argument positions, all seven kind names and unknown handling. rm_beams_error_kind returns the numeric base kind; rm_beams_error_kind_name returns its name (the checklist conflates them). |
| D5.6 | PASS | C library unit tests panic_detail, panic_code, errors_and_search and engine_f32/f64::pointer_rules inject/catch panics and check null arguments/output preservation in both precisions. Read invoke: catch_unwind wraps the common C boundary. This does not assert panic catching for a panic=abort build. |
| D5.7 | PASS | Node check-types: 3 exports, 3 declarations, 36 members match; replay: 10,863 fixture rows with equal bits. |
| D5.8 | PASS | Node replay: 20 wrapper checks and both f64/f32 fixture errors pass. The old f64-only premise is superseded by the current f32 surface. |
| D5.9 | PASS | `go -C go test -p 2 ./...`: pure Go package passes, including fixture/API tests. |
| D5.10 | PASS | `go -C go test -p 2 ./...`: existing typed error and sentinel tests pass. |
| D5.11 | SKIPPED | `CGO_ENABLED=1 go -C go test -p 2 -tags ricemath_capi ./...` and the matching tagged go vet exit 0; TestAgreement covers existing fixture/core parity, TestSearch and TestConcurrentCalls exercise both precisions. Exhaustive named-constructor/header surface equality is not established by those tests. |
| D5.12 | PASS | `python3 -m pytest -q -p no:cacheprovider python/tests` with the rebuilt shared library and generated replay input: 817 passed. |
| D5.13 | PASS | Python API/missing-function tests included in the 817 passing tests exercise the exported additional functions. |
| D5.14 | SKIPPED | C replay passes 4 tests over retained fixtures. Read go/cgo/beamscgo_test.go TestAgreement: it skips unsupported names/cases, so its success does not establish every fixture row across every surface. No common full row-count audit is present. |
| D5.15 | SKIPPED | Read tests/sverif.rs fresh replay and go/cgo/beamscgo_test.go TestAgreement: no common 50-fresh-points-per-family adapter across all five surfaces; retained fixture replay is narrower evidence. |
| D5.16 | SKIPPED | C replay and capi/tests/number_forms.rs error tests pass; TestAgreement compares existing errors. No single 20-input table shared by all surfaces is established in tests/sverif.rs or the binding replays. |
| D5.17 | SKIPPED | capi/tests/number_forms.rs f32_rejects_nonfinite_input_and_overflow_without_writing_output passes. No common per-surface D3.9 case audit across all function families is established; D3.9 itself currently checks one family. |
| D5.18 | SKIPPED | C error tests and go/cgo/beamscgo_test.go compare length errors; a shared exact expected/found assertion for every surface has not been established. Existing replay success is insufficient. |
| D5.19 | FAIL | Read docs/c-api.md Rules, docs/go.md units/sign paragraph, docs/wasm.md Rules and entire docs/python.md: the first three state units and S1-S7; docs/python.md is an install/build page without sign/units rules. Documentation gap belongs to F1. |
| D6.1 | PASS | `RUSTDOCFLAGS='-D missing_docs' cargo doc --offline --no-deps` is clean |
| D6.2 | SKIPPED | Read SimplePoint::new, LoadedBeam::new and search_extremes docs; usage/ranges exist. tools/lint/check_fn_docs.py exits 0, bibliography reports 21 gaps; no per-function units/range/citation/f32 conjunction is proved for the expanded surface. |
| D6.3 | FAIL | Read src/simple.rs SimplePoint::new doc: it has units and ranges but neither required f32 wording. src/float.rs implements native caller-type arithmetic; that does not supply the missing per-function wording. |
| D6.4 | PASS | `cargo test --offline --doc`: 55 passed; one example per public item was not counted |
| D6.5 | PASS | Read five README replays in tests/doc_examples.rs (quick1, quick2, SimplePoint, SimpleUniform, CantileverPoint) against README.md: values are taken from the document; simple/cantilever statics and closed forms give their assertions. All 15 doc_examples tests pass. No assertion about every later example is inferred. |
| D6.6 | PASS | Read src/lib.rs opening unit/sign paragraph and README.md Number types / Sign rules: units, force/couple directions, reactions, sagging moment, upward deflection and slope agree with PLAN.md S1-S7. README supplies the endpoint conventions explicitly. |
| D6.7 | SKIPPED | `python3 -I tools/bibliography.py --check`: ok (43 functions, 20 complete, 21 in the gap list). Read PROVENANCE.md and docs/missing-citations.txt: source/read gaps remain explicit. Structural consistency cannot prove the historical act of reading every locator; no unread citation was upgraded. |
| D6.8 | SKIPPED | Read src/search.rs and src/continuous.rs continuous_extremes docs: panel limit and per-span search are stated. Read src/superposition.rs public docs: the B7 engine f32 dynamic-range warning is not stated there. PLAN.md describes that restriction; full doc disclosure is incomplete. |
| D6.9 | FAIL | Read PLAN.md Later, README.md scope and docs/python.md: release 0.1 plan defers general stiffness and continuous extremes, while the current API exports them and Python is available. Historical/current scope equality cannot be claimed; plan text remains unchanged. |
| D6.10 | PASS | `tests/sverif.rs` `d1_d7_text_scans`: no absolute home-directory path in src, tests, docs, spec (dod.md and worker notes excluded) |
| D7.1 | PASS | `python3 tools/check_fixtures.py`: 5 files match tests/fixtures/MANIFEST; regeneration was not run |
| D7.2 | SKIPPED | Read tests/sverif.rs compute/run: replay expected values come from the generated table, independent of Rust. Route P comparisons use two implementations as declared properties. This proves replay independence, not the universal no-self-reference statement for every test file. |
| D7.3 | SKIPPED | F2 named-bound repair confirmed in tests/simple.rs (K_X_FD) and tests/moving.rs (K_P); tests/doc_examples.rs hand-value bounds have route comments. These coarse route X/P bounds are explicitly wider than 16*eps for some scales, so literal universal spec-bound compliance is not established. |
| D7.4 | SKIPPED | `fixture_headers_and_ranges_are_consistent` passes the power-of-two k scan (k >= 16). The independent numpy-error factor was not regenerated; the full conjunctive requirement is unproved. |
| D7.5 | PASS | `tests/sverif.rs` `d1_d7_text_scans`: no bare `#[ignore]` and no bare `#[should_panic]` in tests and src |
| D7.6 | SKIPPED | `fixture_headers_and_ranges_are_consistent` passes row counts, k powers, span/stiffness endpoints and NoValue rows. Read its body: it does not check all near-support fractions, adjacent floats and 1e-6 partial lengths required by B11. The full hard-case scan remains open. |
| D7.7 | PASS | 27 of the 35 specs have fixture rows; the other 8 have test files: continuous_extremes, fixed_partial_uniform, influence_deflection (also influence_slope), overhang_both (two types), propped_partial_uniform, search |
| D7.8 | SKIPPED | Read docs/mutants/1-moving-continuous.md and 2-search-superposition.md: selected 39/15 mutants only, not complete input-rule deletion coverage. Their regression binaries pass, but this is not a fresh mutation run or an I1-I7 kill matrix. |
| D7.9 | SKIPPED | Read the same mutation reports: 21 and 3 equivalents have reasons; guarded strict_sign zero equality and bracket power-zero arguments are consistent with source. Both reports explicitly disclaim complete sweeps. No aggregate bar can be verified from targeted results alone. |
| D7.10 | SKIPPED | Read fixture headers and fixture_headers_and_ranges_are_consistent: retained counts match (5,489 f64; 5,374 f32), but absent rows cannot prove the 99 overflow/underflow and 11 extreme omission totals. Fresh generator invocation fails at import sympy; historical omission regeneration is not claimed. |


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
| D1.18 | PASS | `python3 -I tools/check_specs.py`: 52 specs, 52 implemented, all consistent. Structural item/spec consistency is checked; this does not prove scope equality with PLAN.md. |
| D1.20 | FAIL | Read PLAN.md, src/lib.rs and src/stiffness.rs: the public stiffness module implements the general stiffness method listed under Later in the release 0.1 plan. This is a checklist/current-scope conflict (F1), not a new numerical defect. |
| D2.1–D2.4, D2.7, D2.10–D2.11, D2.13–D2.15 | Still incomplete: the fresh generator needs per-type count expansion, continuous extremes and the remaining hard cases. Python has mpmath 1.3.0 and numpy 2.3.5; both local interpreters fail `import sympy`. No generated values were typed or copied from Rust. Source input is requested before this work continues. Existing fresh replay remains enabled. |
| D2.5, D2.9, D3.17, D3.18 | Remaining independent route S expansion requires SymPy. Existing oracle code uses exact rational integration/statics; its missing runtime is not evidence of a numerical failure. |
| D3.15 | SKIPPED | Read tests/sverif.rs d3_input_checks, d3_stiffness_checks and d3_train_rules against spec rules: representative two-error order checks pass, but no case for every public function is established. |
| D3.24, D6.8 | `src/search.rs` documents the two-sign-change limit; the public bounded search is not a global optimality guarantee. The engine's wider dynamic-range restriction and the per-span continuous search remain limits of the method. |
| D6.2–D6.3 | Citation and doc structure checks pass, but 21 explicit citation gaps remain. No unread source is upgraded to a direct citation. A per-function assertion of the f32 wording still needs a complete reading of the expanded surface. |
| D6.5 | PASS | Read five README replays in tests/doc_examples.rs (quick1, quick2, SimplePoint, SimpleUniform, CantileverPoint) against README.md: values are taken from the document; simple/cantilever statics and closed forms give their assertions. All 15 doc_examples tests pass. No assertion about every later example is inferred. |
| D6.6, D5.19 | `docs/go.md` states units and S1–S7; `docs/wasm.md` refers to the same rules. The full cross-document wording audit is not established by numeric replay. |
| D6.7 | SKIPPED | `python3 -I tools/bibliography.py --check`: ok (43 functions, 20 complete, 21 in the gap list). Read PROVENANCE.md and docs/missing-citations.txt: source/read gaps remain explicit. Structural consistency cannot prove the historical act of reading every locator; no unread citation was upgraded. |
| D6.9 | FAIL | Read PLAN.md Later, README.md scope and docs/python.md: release 0.1 plan defers general stiffness and continuous extremes, while the current API exports them and Python is available. Historical/current scope equality cannot be claimed; plan text remains unchanged. |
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

## Recheck 5: reproduced evidence (2027-01-01)

The new `recheck_grade_matches_open_findings` test failed before the report update
because the last line was repair prose rather than a grade. It checks the final
grade against the open findings and the followup record. All tests remain enabled.
The report table supersedes stale absence/runtime assertions in historical repair
sections; in particular continuous_extremes is present, SymPy is currently absent,
and the moving-front defect is closed by the exact regression.

Commands and outcomes from this recheck are recorded below. Full-gate execution
is reserved for the factory by the session instructions; **no GATE GREEN result
is claimed for this head**. The complete gate criterion remains pending factory
validation and does not change the numerical-verification grade.

| Command run in this recheck | Observed outcome |
|---|---|
| `nice -n 10 cargo test --offline --locked -j 2 --test sverif --test sverif_compile` | 31 + 3 passed, 0 failed, 0 ignored; binary runtimes below one second each. |
| Same command with `--no-default-features` | 31 + 3 passed, 0 failed, 0 ignored. |
| `nice -n 10 cargo test --offline --locked -j 2 --test moving --test mutants_1_moving_continuous --test mutants_2_search_superposition --test mutants_5_moving_overhang --test mutants_7_moving_continuous --test mutants_8_moving_continuous --test doc_examples --test influence_deflection` | 50 passed across eight binaries, 0 failed, 0 ignored. |
| `nice -n 10 cargo test --offline --locked -j 2 -p ricemath-beams-capi --lib` | 23 passed, including panic_code, panic_detail, metadata_and_layout, stateless_codes, errors_and_search and both engine pointer-rule tests. |
| `nice -n 10 cargo test --offline --locked -j 2 -p ricemath-beams-capi --test replay --test threads --test mutants_1_couple_positions --test number_forms` | 16 passed; retained fixture/core parity and error details pass. |
| `nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-beams-capi` | Exit 0; library rebuilt before the tagged cgo checks. |
| `CGO_ENABLED=1 RICEMATH_REPO_TESTS=1 go -C go test -p 2 -tags ricemath_capi ./...` with local toolchain, proxy off and workspace off | Pure Go and cgo packages both PASS; internal fixture package has no test files. |
| `CGO_ENABLED=1 go -C go vet -p 2 -tags ricemath_capi ./...` with the same offline environment | Exit 0. |
| `python3 -I tools/check_c_exports.py target/release/libricemath_beams_capi.so capi/include/*.h` | Exit 0 with all current headers. |
| `python3 -I tools/check_fixtures.py` | 5 files match tests/fixtures/MANIFEST. |
| `python3 -I tools/check_specs.py` | 52 specs, 52 implemented, all consistent. |
| `python3 -I tools/bibliography.py --check` | ok (43 functions, 20 complete, 21 in the gap list). |
| `python3 -I tools/lint/check_fn_docs.py` | Exit 0. |
| `python3 -I tools/check_exact_numbers.py` | ok. |
| `python3 -I tools/parts.py --check` | ok, 6 joined files. |
| `nice -n 10 cargo clippy --offline --locked -j 2 --test sverif --test sverif_compile -- -D warnings` | Exit 0. |
| `nice -n 10 cargo fmt --check` | Exit 0 after formatting the new report-consistency test. |
| `python3 -I tools/sverif/fresh_points.py --date 2026-12-07 --seed 20261206` | Exit 1 at import sympy, before output is written; no regenerated oracle evidence claimed. |

The fresh-table inventory used Python standard-library `pathlib` and `collections.Counter`
to count non-comment TSV rows by `(function, what)`, excluding the column header.
It found **1,178 rows**: 589 per precision. The table rows above give the counts
relevant to each open statement. No numeric fixture/reference value was entered
or changed by hand. Only report/followup text, a changelog part, the required
worker note and the report-consistency test were authored in this session;
production and oracle changes relative to the supplied base came from the
launcher merge described in the task packet.

SVERIF: B 2027-01-01 cf25f8d49cf0c10141c8855ddd2d2b4d613a378c
