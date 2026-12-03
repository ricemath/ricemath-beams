Implement Python ctypes bindings for the twelve named functions and f32 twins.
Inspect the C ABI and existing Rust bit-output route before implementation.
Add package tests and Python gate steps, then run focused checks and the project gate.
Keep changes within named paths plus this required work record.
C header exposes nine named functions: influence_deflection, influence_slope and continuous_extremes are absent; bind the existing ABI and report omissions. CodeGraph index has no relevant source.
Added replay and package-contract tests first; confirmed collection fails before package exists. Implemented native mirrors, exception decoding and table-driven wrappers; stubs and lint next.
Rust fixture-results route runs offline; Python replay passes influence, moving and search rows. Fixing continuous array pointer conversion and strict ALL lint findings while reducing line count.
