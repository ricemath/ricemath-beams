KEY_TAIL: SVERIF-FIX-1-FINISH-CHECKS
TITLE: Beams SVERIF fix 1: check the SKIPPED statements of docs/sverif/report.md
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 of docs/sverif/report.md. Check the SKIPPED statements of D1, D3, D4, D6 and D7 and the D2 statements of the engine, moving and continuous functions against the code; add tests to tests/sverif.rs for any statement that has no test; for each wrong result add a failing test marked `#[ignore = "SVERIF F<n>: <one line>"]` and a finding in the report. Files it may change: tests/sverif.rs, docs/sverif/report.md, docs/sverif/followups.md. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given docs/sverif/report.md, when it is read, then no statement of D1, D3, D4, D6 or D7 is SKIPPED without a named missing tool.
2. Given tests/sverif.rs, when `cargo test --offline --test sverif` runs, then every test that is not ignored passes.
3. Given the head, when `tools/gate.sh` runs, then it exits 0 and its last line is GATE GREEN.

SVERIF-FIX-1 followup: replace the bare 1e-5 and 1e-12 bounds of tests/*.rs by a bound from tests/common (k * eps * scale, route X stated), and run the D2 oracle points (engine, moving, continuous, influence_deflection, influence_slope) with the oracle venv.
