Implement the WASM ABI over existing C API beam dispatch, without new formulas.
Write native regression tests first, then implement dispatch, state and exports.
Document ABI and verify native tests, WASM imports when available, and repository gate.
Only task files and this required worker record will change; launcher handles commits.
CodeGraph has no indexed Rust source; direct reads confirmed existing AnyBeam dispatch and shared error records. WASM target and Node are installed.
Base focused test fails because the WASM package is absent. Wrote direct-core bit tests first; implementing the six task files now.
WASM crate builds and lockfile gained its package. First focused test run found two qualification lints; fixed those and added ABI documentation.
Four native tests and focused clippy pass. Compact scenario macros preserve full coverage within the row line limit; release WASM build is running.
Release WASM imports output: []; size: 223496 bytes. Node ABI smoke passes. Gate rejected a new lint exception; replaced narrowing with a checked masked conversion.
Second gate passed lint checks and workspace tests; no_std tests and documentation checks remain. Diff from base has only six task files plus this required record, below 400 added lines.
Complete: tools/gate.sh exited 0 with final line GATE GREEN; four native WASM tests pass, release WASM has imports [] and size 223496 bytes, Node ABI smoke passes. Launcher owns commits.
