I will fix the reported exact.py type-checking and consecutive-append findings.
I will preserve arithmetic order, public signatures, and fixture bytes.
I will update only the generator hash in MANIFEST and run focused checks and the project gate.
Reproduced all seven reported findings; changed only the rational local and three append pairs, preserving arithmetic and element order.
Ruff and Refurb pass; all four Pyright attribute errors are gone, leaving only three missing-import errors for unavailable oracle packages. Fixture manifest and lint baseline checks pass; the full gate is running.
AST comparison confirms only the rational local rename and ordered append grouping changed. The gate has passed Clippy, lint checks, Rust tests, and doctests; remaining language and platform checks are running.
The gate passed C checks and all 10,863 wasm fixture rows with equal bits, then staticcheck failed writing its read-only home cache. Rerunning the unchanged gate with caches redirected under target/.
The base already has exact.py removed from the Ruff baseline and no Rust exception count for this Python file, so no baseline edit is needed for this repair.
The gate rerun has again passed Rust, C, and bit-identical wasm replay checks and reached Go static analysis with writable caches; no source changes were needed for the environment failure.
Writable caches resolved the staticcheck failure; Go lint, race tests, and cross builds pass. The gate is continuing through Python and other bindings.
Python package tests (741), Perl tests (162), Octave tests, and Excel tests now pass. The gate has reached the final XLL cross-build and validation steps.
The second gate run passed through XLL lint, then Wine could not create its server directory under read-only /run/user/1000. Rerunning with XDG_RUNTIME_DIR under target/ as well as writable caches.
The final gate rerun is in progress with writable cache and runtime directories; code and fixture changes remain limited to the reported fixes and generator hash.
The rerun has cleared the shared lint checks again and is progressing through fixture replay and binding checks; no additional code changes are planned.
The final rerun has passed Go static analysis using writable caches and is continuing through the remaining binding tests toward Wine.
Python and Perl tests pass again; the final gate rerun is executing MATLAB, Excel, and XLL checks with the writable runtime directory.
The final rerun has cleared MATLAB and Excel checks and is reaching the XLL harness. All requested source fixes remain complete.
Final: all seven reported findings are fixed; Ruff, Refurb, manifest, lint baseline, Clippy, Rust/C/wasm and binding checks pass. The full gate remains blocked only at the Wine XLL harness because wineserver still writes to read-only /run/user/1000 despite XDG_RUNTIME_DIR; Pyright has only missing mpmath/sympy import errors. No further source change is needed.
