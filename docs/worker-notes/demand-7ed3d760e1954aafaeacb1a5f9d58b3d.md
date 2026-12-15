I will update the crates.io release workflow to use the organization token.
I will first add a failing regression check for token placement, preserving existing release checks.
I will limit product changes to the release workflow and its test, then run the focused check and tools/gate.sh offline.
The revised release tests failed against the OIDC workflow as expected; after the token change both focused tests pass, including job-level, other-step, and duplicate-token mutations. Next I will run the full prerequisite tests and gate.
Correction: the first post-change focused run caught the old minimum action count of five; removing the auth action leaves four. I updated that count while retaining every action-pin assertion, and will rerun the checks.
All 89 prerequisite and platform tests now pass. The full offline gate is running again after the action-count correction; no publishing command has been executed.
The focused release tests pass in under one second each; the full gate has passed workflow checks, fixture integrity, specs, formatting, and workspace Clippy so far. Waiting for the remaining repository checks.
The gate passed C, JavaScript, Python, shell, and function-documentation lint checks and is compiling the Rust tests. No additional code changes are needed so far.
The offline workspace test build is still compiling; I am waiting for its result before the gate continues to binding checks.
The workspace test build has not produced more output or a failure yet. The gate remains running with its configured two-job limit.
Workspace tests and all 60 Rust doctests passed; the generated validation report matches. The gate has advanced to the no-default-features checks.
The no-default-features build is compiling. Cargo emitted a nonfatal global-cache bookkeeping lock warning and continued; no test failure has occurred.
The no-default-features compilation remains active without further output; waiting for the full gate rather than skipping required checks.
The gate is still compiling no-default-features tests without a failure. Product changes remain limited to release.yml and its existing test file.
No new output from the no-default-features build this minute. I am preserving the required gate run and awaiting its result.
All no-default-features tests and doctests passed after compilation. The gate is generating documentation and proceeding to target and binding checks.
Documentation, the microcontroller target build, C header/example checks, and all 401 C smoke checks passed. The WebAssembly build is now running.
The full gate stopped at Go staticcheck because its default cache is on a read-only filesystem; WebAssembly replay and documentation checks passed. I will rerun the unchanged gate with XDG_CACHE_HOME pointing to a writable temporary cache.
The gate rerun is active with the writable temporary cache; repository files and gate configuration are unchanged.
The cache-adjusted gate rerun passed workflow and lint checks and reused the compiled Rust test outputs. Waiting for the remaining binding validations.
Go staticcheck and golangci-lint passed with the temporary writable cache (zero issues). The gate has progressed to Go race tests and remaining bindings.
Go race tests and benchmarks passed; the gate is cross-building Go targets. No product changes have been needed during validation.
Go cross-builds, standalone module checks, and all five Ada tests passed. Python formatting passed and binding tests are running; the gate reports its existing gnatcheck skip and no SPARK units.
Python ctypes tests passed (766); PyO3 build, Clippy, and tests passed (14 passed, one existing skip). The gate is building the wheel for install/replay checks.
The wheel install checks passed (nine tests), followed by Perl syntax, POD, lint, formatting, and all 248 tests. The gate is checking the standalone Perl distribution next.
Standalone Perl distribution, MATLAB generation/lint/Octave tests, and all 19 Excel Node tests passed. The gate is completing Excel add-in and XLL checks.
The Windows C library and XLL cross-build passed. XLL static analysis is running before the harness tests.
XLL static analysis passed, but Wine failed to create its server directory under read-only /run/user/1000. I will rerun the unchanged gate with a writable XDG_RUNTIME_DIR as well as XDG_CACHE_HOME.
The third gate run is active with writable cache and runtime directories. The only previous blockers were sandbox write permissions; release regression tests and all reached code checks passed.
The final gate rerun passed workflow, fixture/spec, formatting, Clippy, and C checks again with both temporary-directory overrides; continuing without repository changes.
The final rerun passed Rust/no_std, C, WebAssembly, and Go static analysis again. Waiting for binding checks and the Wine harness with its writable runtime directory.
The final rerun passed Go, Ada, Python bindings, and wheel install/replay checks. It is progressing through Perl and the remaining MATLAB/Excel/XLL checks.
Perl distribution and MATLAB checks passed again; the final rerun is finishing Excel checks before the XLL harness.
Final result: release workflow and regression tests are complete; all 89 prerequisite/platform tests pass, including rejection of job-level, moved, and duplicate tokens. Full gate attempts passed every reached check but stop at the XLL Wine harness: wineserver still requires read-only /run/user/1000/wine despite the runtime override. GATE GREEN could not be reached in this sandbox; the XLL harness and subsequent gate steps require a writable Wine runtime. No publishing, tagging, pushing, or gate changes were performed.
