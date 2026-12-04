Continue retained XLL implementation; resolve include-cleaner review failures.
Inspect the XLL sources and gate configuration before edits.
Keep changes within named XLL files plus this required work record.
Run focused XLL checks and the full project gate; record results.
Inspection found only four existing UDFs; the eight requested UDFs and replay remain to be implemented.
Wrote replay first; it dispatches through DLL symbols and compares scalar or multi-value bits.
Implemented eight UDF shapes and direct C comparisons, including invalid index and stiffness checks; starting strict compilation.
Strict GCC compilation passed. Lint exposed declaration, replay dispatch and include ownership issues; correcting them before Wine replay.
Focused XLL gate now runs with unchanged gate configuration; split replay dispatch to satisfy complexity checks.
Focused clang-tidy is clean. Corrected three cppcheck const findings; rerunning XLL build, lint and Wine replay.
XLL build and both linters passed. Wine default runtime directory is read-only; retrying with XDG_RUNTIME_DIR inside target/xll.
Wine ignores XDG_RUNTIME_DIR and TMPDIR for its server directory here; /run/user/1001 is mounted read-only. Checking for an unprivileged runtime remap.
Unprivileged bwrap successfully remaps only Wine runtime storage into target/xll/runtime; no host service or protected file changes.
Wine replay passed: 395 registered f64 rows, 10863 total R lines, zero differences; all 12 UDF checks passed. Missing results file fails as required.
Full gate found that new NOLINT exceptions exceed the existing lint baseline. Replaced them with direct declaration macros and include ownership annotations; baseline now passes unchanged.
Missing-registration mutation failed as required and named rm_beams_influence_slope. Missing-results negative test also failed as required.
Replay now shares implementation through the existing X-macro header: the unchanged gate builds one translation unit, and including a .c file requires a forbidden new baseline exception.
A generated results copy with one flipped output bit fails replay and identifies the differing row; the original generated fixtures are unchanged.
Full gate passed Rust, C, Node, Go, Python, Perl and MATLAB stages with local cache paths; waiting for final Excel/XLL stages.
COMPLETE: tools/gate.sh exited 0 with last line GATE GREEN using a checkout-local XDG_CACHE_HOME and a temporary Wine wrapper that remaps its runtime directory. Replay: 395 registered f64 rows, 10863 total R lines, zero differences; 12 UDFs, zero failures. Product edits stay in the four named XLL files; this required work record is the only additional edit.
