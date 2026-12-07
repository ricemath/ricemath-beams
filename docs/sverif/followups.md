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
