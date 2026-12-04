Resolve the merge conflict in excel-xll/tests/harness.c while preserving both branches' tests.
Inspect the conflict and repository build rules before editing.
Run the focused XLL harness checks and the repository gate where available.
Leave the resolved files on disk for the launcher to commit; make no git writes.
Inspected both sides: preserve test_replay_shapes and docs_check before the shared extra/fixture tests; CodeGraph returned no indexed source.
Confirmed the original conflict fails C compilation; combined both calls and the focused strict syntax check now passes. Next run the full gate, including XLL build and Wine replay.
Resolved harness retains replay-shape checks, documentation checks, extra UDF checks and fixture replay. Full gate has passed fixture/spec/fmt/clippy and is running C lint.
- 2026-12-04T14:41:15Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: README.md, docs/excel-xll.md, docs/matlab.md, docs/worker-notes/demand-a7b9caad296c4b979cb1d3e77e9ecdce.md, excel-xll/tests/docs.c, excel-xll/tests/harness.c, matlab/examples/example.m, matlab/pkg/DESCRIPTION, matlab/pkg/build_pkg.m, matlab/tests/test_docs.m, matlab/tests/test_pkg.m.
Gate passed C and script lint checks; Rust test compilation is in progress. Focused harness compilation remains clean; no further source edits needed.
Gate passed Rust tests in both feature modes, C smoke (401 checks), and wasm fixture replay (10863 matching rows); continuing remaining language and XLL checks.
Gate stopped at Go staticcheck because its default cache is read-only. Rerun with XDG_CACHE_HOME inside target so checks can write cache without changing source.
Restarted gate using a writable target cache; cached builds and Rust test reruns are passing. Waiting for the remaining checks.
Writable cache fixed Go static analysis (0 issues); gate continues through Go tests and remaining bindings before XLL.
Go tests and race checks passed; gate is still cross-building Go targets. Resolution remains unchanged and ready for XLL runtime validation.
Gate reached XLL: strict cross-build passed, but clang-tidy rejected the incoming docs.c include. Added the same documented one-translation-unit exception already used for replay.c; rerun gate next.
The lint baseline rejects a second suppression. Reverted that attempted fix to preserve scope and the incoming docs.c include; full gate is blocked by that pre-existing base lint issue. Run built Wine harness directly to validate both sides.
Direct Wine runtime validation is environment-blocked: wineserver cannot create its server directory under read-only /run/user/1001, including with XDG_RUNTIME_DIR redirected. Strict XLL cross-build passed; no conflict markers remain.
Final: both test_replay_shapes and docs_check run before the shared extra/fixture tests. No git writes performed; launcher owns commit. Gate remains blocked by incoming docs.c include lint; Wine replay is environment-blocked.
