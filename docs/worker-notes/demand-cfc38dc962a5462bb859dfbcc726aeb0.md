I will split the language gap register into one file per language to avoid concurrent edits to one shared line.
I will first read the repository rules and existing parity tests, then add focused regression coverage.
I will compare every language/function pair before and after migration and run the checks for changed files.
The full gate is reserved for the factory under this run's explicit budget instructions.
The new regression tests failed against the old checker as expected; implementing per-language validation and writes now.
All 11 focused tests pass, including the real Git merge. Migration comparison preserved 143 pairs; correcting one lint line and checking parity next.
Parity and mutation self-test pass for 80 functions and 13 languages; exact comparison against the assigned base confirms 143 preserved pairs. An unchanged --write preserves bytes and modification times of all 10 files.
Finished: mw-test passed all 11 Node regression tests; Ruff, parity, mutation self-test, page checks, parts, lint policy, package checks and diff whitespace validation passed. Full gate and compiled-library exports remain factory checks as instructed.
