Implement the two moving-load functions from the checked oracle forms.
First add replay and property tests and confirm the stub fails to compile.
Keep changes to the assigned module, tests, spec statuses, and this required work record.
Run the focused Rust tests, then tools/gate.sh; record any tolerance obstacle without weakening checks.
The replay/property tests failed with unresolved imports as required; implemented the checked candidate loops and changed only the two spec statuses. Next run formatting and focused tests.
Focused tests passed all eight tests in 0.03 s, including f32/f64 replays and route P grids. Full gate has passed clippy and both standard and no_std test suites; waiting for documentation and target checks.
Finished: tools/gate.sh exited 0 with GATE GREEN; no tolerance exceptions. Microcontroller build was skipped by the gate because its Rust target is not installed. Implementation, replay/property tests, and both spec statuses are complete.
