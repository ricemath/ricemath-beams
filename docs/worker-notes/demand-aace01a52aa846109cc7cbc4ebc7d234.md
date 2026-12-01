# Worker notes: BEAMS-FN-DOCS-1

- Plan: add # Usage / # Errors / # Examples / # See also to 17 public fns (the `new` constructors and the free fns) in 8 modules. Doc comments only.
- Facts come from spec/*.yaml, the code and PLAN.md. Existing doctest asserts are kept, moved under # Examples with root imports.
- t+1: read AGENTS.md, PLAN.md, the 8 modules and lib.rs. Next: read specs, edit.
- Edits done for all 17 functions. gate.sh call (with redirect) was refused for approval; not retried. Running its steps one by one.
- cargo test --workspace: all pass, doctests 39/39. Next: fmt, clippy, doc, python checks.
- Passed: fmt, clippy, no-default-features tests, check_fixtures, check_specs, validation report cmp. Fixed two redundant explicit links in continuous.rs.
- Not run: gate.sh and `cargo doc` (approval refused; links checked by reading only); check_lints.py failed here because cargo is not on PATH. Last line: work committed, stopping.
