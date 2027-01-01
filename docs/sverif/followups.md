KEY_TAIL: SVERIF-FIX-R4-1-CONTINUOUS-EXTREMES
TITLE: Beams SVERIF fix R4 1: oracle points for continuous_extremes
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 of docs/sverif/report.md (D2.10, D2.11). No test is ignored. In an environment with mpmath and sympy, extend the generator with `continuous_extremes` rows for N = 1, 2, 3, 5 in f64 and f32, at least 20 per precision, and replay them in tests/sverif.rs with the route O bound. Files it may change: tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, tests/sverif.rs, docs/sverif/report.md, docs/sverif/followups.md. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given tools/sverif/fresh_points.py, when it runs with `python3 -I`, then the table has at least 20 `continuous_extremes` rows per precision.
2. Given tests/sverif.rs, when `cargo test --offline --test sverif` runs, then every row passes or the failing test is ignored with `#[ignore = "SVERIF F<n>: ..."]`.
3. Given the head, when `tools/gate.sh` runs, then it exits 0 and its last line is GATE GREEN.

KEY_TAIL: SVERIF-FIX-R4-2-POINT-COUNTS
TITLE: Beams SVERIF fix R4 2: 20 oracle points per beam type, support pair and influence function
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 of docs/sverif/report.md (D2.1, D2.2, D2.3, D2.4, D2.5, D2.7, D2.15). No test is ignored. In an environment with mpmath and sympy, extend the generator so that every beam type of D2.1, every LoadedBeam support pair and every influence function has at least 20 section rows per precision, add extremes rows for the closed-form types and the short partial-uniform cases, and replay them. Files it may change: tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, tests/sverif.rs, docs/sverif/report.md, docs/sverif/followups.md. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given tests/sverif.rs, when the coverage test runs, then it requires at least 20 rows per precision for each beam type, support pair and influence function, and passes.
2. Given the table, when it is read, then it has extremes rows for each closed-form beam type and for the short partial-uniform cases.
3. Given the head, when `cargo test --offline --test sverif` runs, then every row passes or the failing test is ignored with `#[ignore = "SVERIF F<n>: ..."]`.
4. Given the head, when `tools/gate.sh` runs, then it exits 0 and its last line is GATE GREEN.

KEY_TAIL: SVERIF-FIX-R4-3-ROUTE-S-AND-EDGE-CASES
TITLE: Beams SVERIF fix R4 3: route S random points, large-span and near-support cases
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 of docs/sverif/report.md (D2.5, D2.9, D2.13, D2.14). No test is ignored. Add route S random points for LoadedBeam and the moving functions, and oracle rows for the large-span, extreme-stiffness and near-support point-force cases of D2.13 and D2.14, then replay them. Files it may change: tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, tests/sverif.rs, docs/sverif/report.md, docs/sverif/followups.md. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given tests/sverif.rs, when `cargo test --offline --test sverif` runs, then a route S test with a fixed seed checks LoadedBeam and the moving functions and passes.
2. Given the table, when it is read, then it has rows for the large-span, extreme-stiffness and near-support cases of D2.13 and D2.14.
3. Given the head, when `cargo test --offline --test sverif` runs, then every row passes or the failing test is ignored with `#[ignore = "SVERIF F<n>: ..."]`.
4. Given the head, when `tools/gate.sh` runs, then it exits 0 and its last line is GATE GREEN.

KEY_TAIL: SVERIF-FIX-R4-4-BINDINGS
TITLE: Beams SVERIF fix R4 4: check the binding statements D5
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 of docs/sverif/report.md (D5.1 to D5.19). No test is ignored. Check each D5 statement against the binding tests that tools/gate.sh runs (C, WebAssembly, Go, Python and the other bindings), record a command and its output or a test name as evidence, and mark each statement PASS, FAIL or SKIPPED with a reason. Files it may change: docs/sverif/report.md, docs/sverif/followups.md, tests/sverif.rs. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given docs/sverif/report.md, when the D5 rows are read, then each row has PASS or FAIL with a named test or command, or SKIPPED with a reason.
2. Given the head, when src/ and the binding folders are compared with the base, then no line is changed.
3. Given the head, when `tools/gate.sh` runs, then it exits 0 and its last line is GATE GREEN.

KEY_TAIL: SVERIF-FIX-R4-5-DOC-AND-NAME-READINGS
TITLE: Beams SVERIF fix R4 5: read the docs, spec rules and public names
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 of docs/sverif/report.md (D1.18, D1.20, D3.15, D3.24, D6.2, D6.3, D6.5 to D6.9, D7.2, D7.3). No test is ignored. Add a test in tests/sverif.rs that lists the public names against spec/ and PLAN.md, and read the docs, citations and spec `rules` that these statements name; record the evidence in the statement table. Files it may change: tests/sverif.rs, docs/sverif/report.md, docs/sverif/followups.md. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given tests/sverif.rs, when `cargo test --offline --test sverif` runs, then a test compares the public names with spec/ and passes or is ignored with `#[ignore = "SVERIF F<n>: ..."]`.
2. Given docs/sverif/report.md, when the named rows are read, then each row has PASS or FAIL with evidence, or SKIPPED with a reason.
3. Given the head, when `tools/gate.sh` runs, then it exits 0 and its last line is GATE GREEN.

KEY_TAIL: SVERIF-FIX-R4-6-FIXTURES-MUTANTS-ORACLE
TITLE: Beams SVERIF fix R4 6: fixture scan, mutants audit and oracle venv statements
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 of docs/sverif/report.md (D7.6, D7.10, D7.8, D7.9, D3.17, D3.18, D1.11, D1.15). No test is ignored. Add a test in tests/sverif.rs that scans the fixtures for the B11 ranges and row counts, audit the equivalent mutants listed in docs/mutants/*.md, run the D3.17 and D3.18 checks in an environment with mpmath and sympy, and record each result; D1.11 and D1.15 stay SKIPPED with the reason when `trybuild` is not in the offline vendor set. Files it may change: tests/sverif.rs, docs/sverif/report.md, docs/sverif/followups.md. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given tests/sverif.rs, when `cargo test --offline --test sverif` runs, then the fixture scan test passes or is ignored with `#[ignore = "SVERIF F<n>: ..."]`.
2. Given docs/sverif/report.md, when the named rows are read, then each row has PASS or FAIL with evidence, or SKIPPED with a reason.
3. Given the head, when `tools/gate.sh` runs, then it exits 0 and its last line is GATE GREEN.

## Repair evidence

The work definitions above are retained. These notes record what was repaired and
what remains; they do not assign a grade or claim a full gate run.

- F1 / R4-1: repaired. `tools/sverif/fresh_points.py` now draws
  `continuous_extremes` rows for N = 1, 2, 3 and 5 in f64 and f32: 24 rows per
  precision (criterion: at least 20). Peaks come from the exact piecewise model of the whole
  continuous beam (route S, SymPy 1.14.0 from the kept source archive, no
  `NEEDS_INPUT.json` request needed any more), cut to each span; value scales
  are the route O `continuous_at` scales. The replay is `continuous_extremes` in
  `tests/sverif.rs` (`fresh_points_f64`, `fresh_points_f32`); the row count is
  checked by `fresh_points_cover_requested_functions`. All rows pass; no test is
  ignored. The old rows of the table are unchanged (generator diff is empty).
- F1 / R4-2: cannot close yet. Existing fresh replay passes, but the per-type and
  per-support 20-point requirement and complete extremes coverage are not proved.
  Use the same requested SymPy input; do not hand-edit the generated table.
- F1 / R4-3: partly repaired. The audit exposed the large-offset moving-load
  defect recorded in `docs/mutants/1-moving-continuous.md`.
  `moving_large_offset_preserves_the_single_axle_peak` in `tests/sverif.rs` failed
  before the repair and now passes in f32 and f64. It checks exact single-force
  statics, including value, section and front. Existing `tests/moving.rs` and
  mutation tests 1, 5, 7 and 8 pass. The fresh route S, large-span and near-support
  oracle expansion still needs SymPy; that part cannot close on this offline run.
- F1 / R4-4: repaired missing-runtime claims for C, WebAssembly, Go and Python.
  C replay: 4 passed; C threads: 2 passed; C couple-position/export regressions:
  4 passed. `tools/check_c_exports.py`: 420 checks, 0 failed.
  WebAssembly replay: 10,863 fixture rows with equal bits (5,489 f64 and 5,374
  f32), 20 wrapper checks. Node type check: 36 members match. Python tests:
  817 passed. `go -C go test -p 2 ./...`: PASS for the pure Go package.
  `docs/sverif/report.md` records the exact remaining D5 limits: there is still
  no common 50-fresh-point adapter or common 20-error-input table across every
  surface, and the cgo tests were not selected with the required tag. Existing
  replay success does not prove those stronger statements.
- F1 / R4-5: repaired the stale statement that no citation/spec checker exists.
  `report_names_available_checkers` failed before the correction and now passes.
  `tools/check_specs.py`: 50 specs, 50 implemented, all consistent.
  `tools/bibliography.py --check`: ok (42 functions, 20 complete, 21 in the gap
  list). `tools/lint/check_fn_docs.py`: exit 0. Scope equality cannot be asserted:
  the current public stiffness module postdates the release checklist. PLAN.md
  is not in the task's enumerated document-edit list, so this task records the
  conflict instead of changing that plan. Complete per-function wording and
  citation readings remain unproved; gap reasons remain in the citation register.
- F1 / R4-6: repaired the missing compile-check harness and fixture-scan gaps.
  `tests/sverif_compile.rs`: 3 passed, including positive controls for each
  compiler rejection; no new dependency. The fixture scan
  `fixture_headers_and_ranges_are_consistent` checks retained row counts,
  power-of-two k values, length/stiffness endpoint ranges and overflow rows.
  Generator omission totals cannot be reconstructed from retained rows, so the
  historical 99 and 11 omission counts still require regeneration. The targeted
  mutation reports were read: they explicitly do not prove a complete sweep.
  No overall mutation score is inferred from selected subsets. A future complete
  sweep and fresh D3.17/D3.18 generation remain necessary; the latter needs the
  requested SymPy input.
- F2: repaired before this task (Recheck 3). Named route X/P bounds remain; no
  tolerance was relaxed. The new exact moving regression has no tolerance.

No SVERIF ignore attribute existed, so none was removed. All original 26 SVERIF
tests remain enabled. Current focused command: `cargo test --offline --locked
-j 2 --test sverif --test sverif_compile`. Full gate execution belongs to the
factory for this run; there is no new GATE GREEN claim.

### Retained review: fixture oracle source hash

Repaired the `formulas.py` MANIFEST mismatch. The added `continuous_model`
convenience wrapper was the only difference from the verified fixture oracle;
it changed no fixture formula. Fresh-point generation now assembles that exact
piecewise model in `tools/sverif/fresh_points.py`, using the same rational span
positions, pin supports, point forces and uniform distributions. The fixture
oracle source is restored byte-for-byte; no fixture or MANIFEST was edited.

Proof: `python3 -I tools/check_fixtures.py` failed with the reported source-hash
mismatch before this repair and now reports `5 files match tests/fixtures/MANIFEST`.
`cargo test --offline --locked -j 2 --test sverif --test sverif_compile` passes
30 + 3 tests with none ignored. A standard-library AST-isolated comparison of
model assembly with the original `_cont_model(_spans(...))` produced 200 exact
matches across f64/f32 inputs, N = 1, 2, 3 and 5, including zero and signed
forces. This comparison checks solver inputs and span positions; it does not
claim a new SymPy solve or fresh-table regeneration. The previously generated
continuous-extremes rows still pass both replay tests. Ruff checks pass for both
changed Python sources. The full gate remains reserved for the factory.
