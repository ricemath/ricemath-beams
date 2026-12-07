KEY_TAIL: SVERIF-FIX-R2-1-ORACLE-POINTS
TITLE: Beams SVERIF fix R2 1: oracle points for engine, moving, continuous, influence
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 of docs/sverif/report.md (D2.1 to D2.15 SKIPPED). No test is ignored. Extend the generator so it draws mpmath points for loaded_beam, moving_max_moment, continuous_at, influence_deflection and influence_slope, and replay them in the existing fresh-points tests. Files it may change: tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, tests/sverif.rs, docs/sverif/report.md, docs/sverif/followups.md. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given tools/sverif/fresh_points.py, when it runs with `python3 -I`, then tests/sverif/generated/fresh_points.tsv has rows for the five named functions.
2. Given tests/sverif.rs, when `cargo test --offline --test sverif` runs, then every row passes, or the failing test is ignored with `#[ignore = "SVERIF F<n>: ..."]`.
3. Given the head, when `tools/gate.sh` runs, then it exits 0 and its last line is GATE GREEN.

KEY_TAIL: SVERIF-FIX-R2-2-TOLERANCE-ROUTE
TITLE: Beams SVERIF fix R2 2: state the tolerance route for the finite-difference tests
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 of docs/sverif/report.md (D7.3). The bare bounds 1e-5 and 1e-12 in tests/*.rs have no stated route. Replace them by a bound from the test helpers, route X, in tests/sverif.rs only, or record in the report which files outside the file set need the change. Files it may change: tests/sverif.rs, docs/sverif/report.md, docs/sverif/followups.md. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given tests/sverif.rs, when it is read, then every finite-difference bound states route X and its `k`.
2. Given tests/sverif.rs, when `cargo test --offline --test sverif` runs, then every test that is not ignored passes.
3. Given the head, when `tools/gate.sh` runs, then it exits 0 and its last line is GATE GREEN.

## Completion evidence for SVERIF-FIX-R2-1-ORACLE-POINTS

The five requested functions now have generated mpmath references and Rust replay in both
precisions. The table has 640 rows; the focused suite passes all 25 tests with none ignored.
`docs/sverif/report.md` records the sample counts, boundary cases and remaining F1 scope.
The original criteria above are retained.
The implementation and focused checks are complete. The full gate passes every stage before the
final XLL Wine harness, which cannot create its server directory under the sandbox's read-only
`/run/user/1000/wine`. Runtime overrides and a private namespace attempt did not resolve this
machine limitation. The gate remains unchanged; `GATE GREEN` is not claimed.

Post-check correction: the fresh-point generator now uses a protocol for the dynamically imported
oracle function specification, `chain.from_iterable` for load flattening, and tuples for fixed
iteration sequences. Pyright, refurb, Ruff check and Ruff format all pass. Regeneration through
`target/sverif-oracle/bin/python3 -I` with the recorded date and seed leaves the 640-row table
byte-identical, and the focused Rust suite again passes all 25 tests with none ignored.
The post-check gate retry used writable `XDG_CACHE_HOME` and `GOLANGCI_LINT_CACHE` paths.
It passed all stages through XLL cross-build and lint, then exited 1 at the final Wine harness:
`wineserver: mkdir /run/user/1000/wine/server-fc02-140e009f: Read-only file system`.
The existing sandbox limitation remains; no gate checks were weakened or skipped.
