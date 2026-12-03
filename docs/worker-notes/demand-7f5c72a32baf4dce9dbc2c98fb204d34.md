Implement Python ctypes bindings for the twelve named functions and f32 twins.
Inspect the C ABI and existing Rust bit-output route before implementation.
Add package tests and Python gate steps, then run focused checks and the project gate.
Keep changes within named paths plus this required work record.
C header exposes nine named functions: influence_deflection, influence_slope and continuous_extremes are absent; bind the existing ABI and report omissions. CodeGraph index has no relevant source.
Added replay and package-contract tests first; confirmed collection fails before package exists. Implemented native mirrors, exception decoding and table-driven wrappers; stubs and lint next.
Rust fixture-results route runs offline; Python replay passes influence, moving and search rows. Fixing continuous array pointer conversion and strict ALL lint findings while reducing line count.
- 2026-12-03T07:10:52Z launcher: about 60 s to the time limit of 40 minutes; 2355 s elapsed. Files changed so far: docs/worker-notes/demand-7f5c72a32baf4dce9dbc2c98fb204d34.md, python/ricemath_beams/__init__.py, python/ricemath_beams/__init__.pyi, python/ricemath_beams/_errors.py, python/ricemath_beams/_functions.py, python/ricemath_beams/_native.py, python/tests/test_part1.py, tools/gate.sh.
Fixed continuous result pointers. ALL selection overrides baseline ignores; replaced conflicting assert/unittest lint forms with pytest.fail checks, without lint exceptions.
