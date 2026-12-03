Review continuation: fix the retained Perl replay lint failure without changing replay behavior.
Inspect the replay helper and gate configuration; preserve existing acceptance checks.
Run focused Perl lint and replay tests, then the declared tools/gate.sh command.
Reproduced RequireBriefOpen; close input before parsing. Also fixed simple_point lookup: kind zero must use exists.
C library built. Applied perltidy to the replay helper; running generated fixture replay before the full gate.
First complete replay covered 10863 rows and exposed 792 encoded-status mismatches. Decode C error kind and avoid hex portability warnings.
Remaining 34 differences were empty NoValue detail fields versus the native dash sentinel; normalized absent fields. Unset-variable check exits 1 as required.
Focused replay passes all 10863 rows (5489 f64, 5374 f32), zero differences, 2 seconds. Full gate is compiling Rust tests.
Replay helper passes perlcritic and perltidy with no changes; git diff --check passes. Full gate Rust suite is passing so far.
Full gate passed Rust tests, doctests, and validation-report comparison; no_std host tests are compiling.
Gate passed no_std host tests, cargo doc, microcontroller build, and 401 C smoke checks; WebAssembly build is running.
WebAssembly replay passed all 10863 rows with equal bits; gate advanced to Go and remaining binding checks.
Gate stopped at Go staticcheck: default cache is read-only. Rerun unchanged gate with XDG_CACHE_HOME and GOLANGCI_LINT_CACHE under writable /tmp.
Writable caches resolved Go lint failure (0 issues). Applied required perltidy formatting to 10-replay.t; no assertion changes.
Gate passed Go race tests and benchmarks; Go cross builds are running. No changes outside replay files and required worker notes.
Complete: unchanged tools/gate.sh exits 0 with GATE GREEN using writable test caches. Perl prove: 118 tests, 1 second; fixture replay: 10863 rows, zero differences. Retained review failure resolved.
