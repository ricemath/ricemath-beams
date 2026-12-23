Read the repository plan and provenance before changing the Excel uncertainty bindings.
Inspect existing add-in and XLL implementations and reference tests to identify remaining task gaps.
Keep plain APIs unchanged, use repository generators, and validate focused tests followed by tools/gate.sh.
Added reference and edge-case tests first; they fail until the Excel _U exports exist. Next implement the six influence wrappers and XLL registration.
Implemented six add-in wrappers with mixed value/std_dev/note rows and generated metadata; building the wasm first exposed the missing exports as expected.
Add-in reference replay passes; invalid deviations use the existing #VALUE! bad-call mapping. Added XLL wrappers preserving empty deviation cells and returning named notes beside errors.
Added XLL independent reference replay and edge cases, plus later uncertainty sections in both Excel pages. Running strict TypeScript/lint checks and the full gate.
Strict lint required nullable deviation parameter types for actual blank cells; metadata still emits numeric parameters. XLL notes now name all nearby input bounds and the branch-deciding seam.
Focused add-in tests found documentation structure requirements (per-function sections and shared footer last); adjusting the new later section to meet those existing checks. Cross-build also exposed MinGW isfinite conversion and requires Cargo-reported native libraries.
Added executable examples for all six new functions and restored the shared footer. Resolving Windows header macro collision before rerunning XLL compiler, lints and harness.
Reference and edge-case checks are written for both add-ins; the full gate continues through Rust modes and language bindings while focused XLL checks run.
All 24 add-in tests pass. XLL harness passes 30 reference cases, edge cases and 395 legacy f64 replay rows with zero differences. Split note formatting and reference replay helpers to satisfy existing C complexity limits.
Both reference suites and legacy replay pass; strict TypeScript, metadata and formatting checks are running. Full gate has reached Java bindings after Rust, cross-target and core C checks.
Strict TS, ESLint, Prettier and cppcheck pass. C lint needed one nested conditional rewritten; added exact-input zero-deviation checks for every influence reference row in both bindings.
First full gate stopped at Go staticcheck because its default cache is read-only. Restarted the unchanged gate with XDG_CACHE_HOME and GOLANGCI_LINT_CACHE under /tmp; no source workaround or skipped check.
Final add-in suite rerun and fixture manifest verification completed; the full gate restart is progressing with writable tool caches.
Repository page checker requires Technical notes to be the last section. Moved the uncertainty section before Technical notes, preserving the plain-first ordering and exact footer, then passed the page checker.
Final C lints pass with no repository warnings. Rebuilt XLL after helper refactoring and expanded exact-input tests; waiting for the full gate with writable caches.
Rebuilt XLL passes all 18 registrations, 30 uncertain reference rows, exact-input checks and 395 legacy replay rows with zero failures. Full gate remains in progress.
Confirmed Go staticcheck succeeds with the writable cache; no Go source changes were needed. Waiting for the full gate to finish its cross-platform and binding checks.
Full gate continues; the ARM cross-target regression checks are running. No additional source changes have been necessary.
The full gate passed ARM checks and Go lint (zero issues) and is running the remaining language bindings. All Excel-specific functional and lint checks have already passed independently.
Go race tests and benchmarks passed. The full gate continues through its module isolation, cross-build and other language checks.
Full gate passed Go validation and reached Python extension builds; continuing to wait for its final Excel and XLL stages.
Full gate completed Python and Perl stages and reached R; the remaining gate stages include MATLAB, Excel and XLL.
Full gate reached Excel and caught an unnecessary optional chain in the recently expanded exact-input test. Replaced it with an explicit assertion; strict ESLint and formatting now pass. Restarting the full gate.
Final gate rerun is in progress after the exact-input test lint correction. Source implementation, generated metadata, documentation and focused functional checks are complete.
Final gate rerun continues through Rust configurations and platform checks; the corrected Excel tests have passed focused lint and formatting.
- 2026-12-23T03:55:07Z launcher: no commit for 60 s; 1059 s elapsed. Files changed so far: docs/excel-xll.md, docs/excel.md, docs/worker-notes/demand-bd48eaa57860438eb4b4a92e5eaf700d.md, excel-xll/src/udf_list.h, excel-xll/src/xll.c, excel-xll/tests/harness.c, excel-xll/tests/uncertain.h, excel/generated/functions.json, excel/src/functions.ts, excel/src/register.ts, excel/tests/addin.test.ts, excel/tests/lib/formula.ts.
Final gate passed C and WebAssembly checks, including 330 independent uncertainty rows and 10863 bit-equal fixture rows; remaining language checks are progressing.
Final gate passed Go and Python and reached Perl style checks, then continued toward the final spreadsheet stages.
Final full gate passed all 24 Excel tests and reached the XLL build, lints and Wine harness.
COMPLETE: full tools/gate.sh exited 0 with final line GATE GREEN using writable /tmp caches. Excel: 24 tests passed. XLL: 30 uncertain reference rows, exact/error/limit/seam cases, 395 legacy replay rows, 18 registrations, zero failures. No fixtures changed.
