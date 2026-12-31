Review the existing language lint task and fix the reported Rust formatting finding.
Keep the existing task scope and preserve the lint checks.
Run focused lint-script tests and formatting checks; leave the whole gate to merge tests.
Fixed the rustfmt import order in tests/lint_script.rs; the existing test suite covers the three script behavior criteria.
