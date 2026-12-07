KEY_TAIL: SVERIF-FIX-R3-1-TOLERANCE-OTHER-TESTS
TITLE: Beams SVERIF fix R3 1: state the tolerance route in the other test files
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 of docs/sverif/report.md (D7.3, D7.2). No test is ignored. The bare bounds 1e-5 and 1e-12 in tests/*.rs other than tests/sverif.rs have no stated route. Replace each by a bound from the test helpers that states its route and `k`. Files it may change: tests/*.rs, docs/sverif/report.md, docs/sverif/followups.md. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given tests/*.rs, when they are read, then no bare 1e-5 or 1e-12 bound remains without a stated route and `k`.
2. Given the head, when `cargo test --offline` runs, then every test that is not ignored passes.
3. Given the head, when `tools/gate.sh` runs, then it exits 0 and its last line is GATE GREEN.

KEY_TAIL: SVERIF-FIX-R3-2-ORACLE-REMAINING
TITLE: Beams SVERIF fix R3 2: oracle points for the remaining D2 functions
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 of docs/sverif/report.md (D2.1, D2.5, D2.10, D2.15 and related D2 rows SKIPPED). No test is ignored. In an environment with mpmath and sympy, extend the generator for loaded_beam_supports, moving_max_moment_at, continuous_span_ends, extremes and short partial-uniform cases, and replay the rows. Files it may change: tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, tests/sverif.rs, docs/sverif/report.md, docs/sverif/followups.md. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given tools/sverif/fresh_points.py, when it runs with `python3 -I`, then the table has rows for the named functions.
2. Given tests/sverif.rs, when `cargo test --offline --test sverif` runs, then every row passes or the failing test is ignored with `#[ignore = "SVERIF F<n>: ..."]`.
3. Given the head, when `tools/gate.sh` runs, then it exits 0 and its last line is GATE GREEN.

KEY_TAIL: SVERIF-FIX-R3-2-ORACLE-REMAINING-DONE
NOTE: Fix R3 2 added oracle rows for loaded_beam_supports, moving_max_moment_at, continuous_span_ends, closed-support extremes and short partial-uniform loads. Still absent: continuous_extremes rows, 20 points per support pair, route S random points, large-span and near-support cases.
