# Notes demand-a71219b49ad2447abf0660e46cfacda3

- Plan: resolve the merge conflict in capi/tests/smoke.c (keep both sides), then run the C smoke test and tools/gate.sh.
- Why: the gate failure and the base conflict block the replay-engine C library branch.
- 2026-12-01T18:00:58Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: Cargo.toml, README.md, capi/tests/smoke.c, docs/metadata.toml, docs/worker-notes/demand-a71219b49ad2447abf0660e46cfacda3.md, tests/doc_examples.rs.
- Both sides split the same smoke checks into smaller functions. Took the origin/dev-001 form of smoke.c: same checks, so none from the head is lost.
- Passed: cargo test (workspace and no-default-features), clippy -D warnings, fmt check, release capi build, strict gcc -c of smoke.c, check_fixtures, check_specs, no conflict markers.
- Not run (needed permission, not retried): tools/gate.sh, cc smoke link and run, clang-tidy, cppcheck. check_lints.py stopped because cargo is not on PATH.
- Done. The launcher commits the resolved tree.
