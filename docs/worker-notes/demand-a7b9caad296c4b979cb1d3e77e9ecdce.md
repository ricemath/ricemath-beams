Resolve the merge conflict in excel-xll/tests/harness.c, preserving both branches’ test coverage.
Inspect the conflict and the XLL validation commands before editing.
Run focused XLL checks, then tools/gate.sh; fix any resulting issue within task scope.
Leave the resolved tree on disk for the launcher to commit; do not write Git metadata.
Conflict markers absent; both replay checks and documentation checks are present. Running focused XLL lint to identify the gate failure.
Focused clang-tidy reproduced the failure: docs.c inclusion needs the documented single-translation-unit exception already used for replay.c. Added that local annotation; all tests remain intact.
The gate rejected a second suppression against its fixed baseline. Moved the included documentation checks unchanged from docs.c to guarded docs.h, updated its include and documentation reference, and kept the original replay exception. Re-running focused lint and the gate.
Focused XLL clang-tidy and cppcheck passed; the full gate passed the unchanged lint baseline and is running. Launcher snapshots advanced HEAD, so preservation was checked against the initial snapshot instead.
The gate passed Rust, C, and WebAssembly tests, then Go staticcheck failed because its default cache is read-only in this sandbox. Re-running with XDG_CACHE_HOME set to a writable temporary directory; no gate changes.
Resolved-tree review passed: documentation test bodies are byte-for-byte preserved inside the new header guard, both branch test calls remain, and no conflict markers or whitespace errors remain. Full gate retry continues with writable caches.
Writable-cache gate retry passed Go lint, replay, cross builds, and all 741 Python binding tests; Perl and the remaining language checks are next. No further code changes needed so far.
Perl, MATLAB/Octave, and Excel custom-function tests passed. The gate reached XLL cross-build and final lint; waiting for the Wine harness and GATE GREEN.
Final Wine execution was blocked by its read-only default /run/user runtime directory. Retrying the unchanged gate with writable XDG_RUNTIME_DIR as well as XDG_CACHE_HOME.
- 2026-12-04T14:54:54Z launcher: no commit for 60 s; 365 s elapsed. Files changed so far: README.md, docs/excel-xll.md, docs/matlab.md, docs/worker-notes/demand-a7b9caad296c4b979cb1d3e77e9ecdce.md, excel-xll/tests/docs.h, excel-xll/tests/harness.c, matlab/examples/example.m, matlab/pkg/DESCRIPTION, matlab/pkg/build_pkg.m, matlab/tests/test_docs.m, matlab/tests/test_pkg.m.
Final gate retry continues; Wine runtime remains blocked by the sandbox despite writable cache/runtime environment overrides. No code, tests, lint tables, or gate checks were weakened.
Final result: both branches’ harness coverage retained; docs.c renamed to guarded docs.h with identical test bodies and its documentation reference updated. XLL cross-build, clang-tidy, cppcheck, and every preceding available gate check passed. GATE GREEN cannot be reached here: Wine harness startup fails creating /run/user/1001/wine/server-801-58e1d3 on the read-only sandbox filesystem, including with runtime/cache overrides. Resolved files are ready for launcher commit; no Git metadata was written.
