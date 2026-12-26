Investigate the Excel replay failure reported at replay.test.ts:79.
Read project rules and inspect the current checkout and CodeGraph index.
Reproduce the failing test, fix its cause, and run affected gate steps.
The full gate is reserved for the factory because this session has a 40-minute limit.
Found the new wasm beamCheck member; Excel coverage assumes every named wasm method has a custom function.
CodeGraph has no indexed symbols; inspected the named test directly. Building local wasm and native replay results to reproduce the reported failure.
Reproduced the exact failure: wrapper member beamCheck has no custom function. Added a named coverage exception because the whole-beam binding scope is C, wasm and Python.
All 26 Excel tests pass, including the reported coverage test; replay checked 395 native result rows and 108 fixture rows. Running Excel type, lint, metadata, manifest and build checks.
Excel strict TypeScript checks, ESLint and Prettier passed. Metadata and manifest checks passed. Copied the built wasm to the gate path and reran the add-in build after its first invocation skipped that asset.
Finished: the coverage test explicitly excludes the wasm-only beamCheck method; every other wrapper member retains its required Excel mapping. All 26 Excel tests and affected Excel gate steps passed; the full gate remains for the factory.
