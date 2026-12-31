Review the existing language lint task and fix the reported Rust formatting finding.
Keep the existing task scope and preserve the lint checks.
Run focused lint-script tests and formatting checks; leave the whole gate to merge tests.
Fixed the rustfmt import order in tests/lint_script.rs; the existing test suite covers the three script behavior criteria.
cargo fmt --all --check passes after the one-line import-order fix. Focused tests and the standalone all-language lint check are running.
The mw-test path form collected zero tests because the configured command did not translate the Rust path. Retrying with --test lint_script.
