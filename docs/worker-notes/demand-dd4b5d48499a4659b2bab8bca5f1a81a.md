Review the existing language lint task and fix the reported Rust formatting finding.
Keep the existing task scope and preserve the lint checks.
Run focused lint-script tests and formatting checks; leave the whole gate to merge tests.
Fixed the rustfmt import order in tests/lint_script.rs; the existing test suite covers the three script behavior criteria.
cargo fmt --all --check passes after the one-line import-order fix. Focused tests and the standalone all-language lint check are running.
The mw-test path form collected zero tests because the configured command did not translate the Rust path. Retrying with --test lint_script.
All seven lint-script tests pass (0.43 seconds), and focused clippy passes with warnings denied. The mw-test wrapper misroutes this Rust target, so the exact focused cargo target was used.
The packaged-crate lint-script tests pass, including the tools/ absence guard. The same seven tests also pass with an empty HOME and PATH=/usr/bin:/bin.
Workspace and SIMD clippy checks pass with warnings denied. Lint policy, Ruff checks, Python formatting, and PyO3 formatting also pass. Standalone language lint has reached perl-alien without findings.
Final: fixed the reported Rust import ordering. All-language lint exits 0; seven focused tests, empty-HOME tests, packaged-crate tests, formatting, workspace/SIMD clippy, lint policy, and Ruff checks pass. The whole gate was not run because this worker is explicitly forbidden to run it; merge tests must verify GATE GREEN.
