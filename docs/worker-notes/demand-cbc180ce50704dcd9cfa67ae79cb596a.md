I will extract the wheel build and replay jobs into a reusable workflow and preserve the publishing contract.
I will add platform coverage, source-package validation, and workflow regression checks within the assigned scope.
I will read the repository rules and existing configuration before editing, then run focused checks and the project gate.
Read the shared test workflow and wheel publishing contracts; the current wheel replay requires both the pyo3 module and a separately built C library, including in a source install.
- 2026-12-14T21:06:55Z launcher: no commit for 60 s; 187 s elapsed. Files changed so far: .github/workflows/platform-tests.test.mjs, docs/worker-notes/demand-cbc180ce50704dcd9cfa67ae79cb596a.md.
Added failing Node workflow tests first, then extracted the caller and implemented native and target-container wheel jobs; preparing the source archive backend so pip can build the C library without prebuilt binaries.
Workflow contract tests now pass for all thirteen platform rows and preserved publishing identity; testing a source-only archive installation locally with Cargo offline.
Documented the platform matrix, source-install prerequisites, free-threaded and Pyodide exclusions, and a pinned caller example; the backend is embedded so another repository needs no helper copy. Started the full gate.
The action-pin and publishing checkers pass after teaching the existing workflow checker its exact local call; native source compilation is still running and all focused Node contracts pass.
The source archive installed successfully with Cargo offline; added a fast backend regression test proving workspace sources, removal of binaries, PEP 517 hook selection, and C build before extension build.
Confirmed source installation produces an abi3 manylinux wheel; the full gate has passed format/lint checks and is exercising the language bindings. Reviewing target setup and artifact guards before the final gate pass.
The installed source package passes both fixture replay tests in 0.44 seconds, using the installed pyo3 backend. Added explicit Rust setup for native runners and rejected unrepaired Linux wheel tags; all twelve Node contracts pass.
All workflow shell blocks parse with bash, YAML parses, action pins validate, and publishing self-tests pass. Remaining local validation is the full project gate; target runners and emulator builds require an online GitHub run.
Source replay is green and workflow validation is complete. The gate continues through the repository's existing no_std test suite; no fixtures, library modules, triggers, or publishing credentials were changed.
Implementation review is complete: publish remains in wheels.yml with its original identity and permissions, and all wheel artifacts share the download pattern. Waiting for the full gate; online platform execution remains unavailable in this offline run.
The gate passed Rust, validation reports, no_std, C and WebAssembly checks and reached Go validation. No implementation changes are pending; source replay and workflow contracts are green.
The gate stopped at staticcheck because its default cache is outside the writable sandbox. Retrying the unchanged gate with XDG_CACHE_HOME inside target/ so tooling can write its cache.
The gate retry uses only a writable tooling-cache override; no gate or project code change was needed for the sandbox failure. Source installation and replay remain validated offline.
The retry passed all 93 workflow/prerequisite tests and the complete pin/publish checks. Awaiting the cached full gate run; no further edits are planned.
Continuing the unchanged full gate with its cache in the task workspace; the source-only package has already been built, installed, and replayed successfully.
The cached full gate is progressing through the existing test suites with a writable tooling cache; workflow contracts and source replay need no further changes.
The cache override resolved the sandbox failure: Go lint, race tests and cross builds passed. The full gate is proceeding to Python and remaining binding checks.
The second gate reached the isolated Go-package check, where the environment's git wrapper emitted invalid archive output. Checking the system git executable so the existing gate can run without changing repository code.
System git produces a valid 61-entry Go archive. Restarting the unchanged gate with /usr/bin ahead of the environment shim and the writable XDG cache; all task-specific tests already pass.
The final gate run uses the real Git executable and a writable cache. These are environment-only corrections; the shared workflow, source backend, regression checks and documentation are finished.
The final retry passed Rust and C again and is progressing through remaining bindings with system Git selected. Awaiting the gate result before handoff.
System Git fixed the isolated Go-package check. All 766 Python ctypes tests passed; the gate is compiling and checking the pyo3 package before installed-wheel validation.
Pyo3 checks passed (14 tests, one existing skip), and the installed-wheel build completed. The gate is validating that wheel and then the remaining Perl, MATLAB/Octave and Excel bindings.
Installed-wheel validation passed all nine checks; Perl and MATLAB/Octave checks passed. The full gate is at its final Excel checks.
All checks through Excel passed; the final Wine harness stopped because XDG_RUNTIME_DIR points to read-only /run/user/1000. Retrying with a private runtime directory in target/, alongside the already validated Git and cache overrides.
Final gate retry now isolates both tooling cache and Wine runtime storage inside target/ and selects system Git. All previously completed project checks passed; only the Wine environment prevented GATE GREEN.
Checking the Wine harness directly with the private runtime directory while the unchanged gate reruns, to verify the sandbox correction before its final stage.
Wine still selects the original read-only runtime path despite XDG overrides. Inspecting only this run's generated Wine prefix for a cached server-directory link; repository implementation remains fully tested.
The Wine launcher continues to use read-only /run/user storage even with private runtime overrides; investigating its installed executable location without changing or bypassing the gate.
The installed Wine binaries expose no XDG runtime override and continue choosing read-only /run/user. The implementation and every gate stage before the final Wine harness pass; the harness needs a writable factory runtime directory.
Final handoff: implementation complete; 12 workflow contracts, source-install replay (2 tests), and installed-wheel validation (9 tests) pass. Every gate stage before the final Wine harness passes. The unchanged gate exits 1 because Wine cannot create /run/user/1000/wine on the read-only filesystem; GitHub platform execution and that harness need the factory environment. No further repository edits are pending.
