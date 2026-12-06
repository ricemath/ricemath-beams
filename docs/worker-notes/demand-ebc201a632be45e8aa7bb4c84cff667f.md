Refactor tools/oracle/exact.py to clear its recorded lint findings without changing arithmetic or public signatures.
Read repository plan and provenance before changing code; preserve all generated fixture bytes.
Use focused Ruff checks, update only the permitted generator SHA256 manifest line, and run tools/gate.sh.
Keep scope to the oracle, its lint baseline, the permitted manifest hash, and this required work record.
Confirmed all 78 strict Ruff findings before editing; implemented types, docs, constructor preservation via dataclasses and ordered list transformations. SymPy is absent from the default Python environment; next verify lint and gate prerequisites.
Strict Ruff and lint-policy checks pass; removed exact.py baseline pairs and updated only its sha256sum manifest entry. Standard-library differential checks confirm unchanged arithmetic expression trees and public constructor argument names, positions and defaults. Full gate is running; workspace Clippy passed.
The first constructor compatibility probe lacked a Poly placeholder in its optional-package stub; corrected the probe and it passed names/kinds/defaults, input copying, defaults, identity equality and derived totals. No production correction was needed.
Reviewed the final oracle changes: each sum and polynomial arithmetic expression retains its operands and grouping; public Rust/C/TypeScript files are untouched. Gate Rust fixture replays are passing; waiting for remaining language bindings and platform checks.
Gate workspace tests, C ABI bit checks, fixture replays, documentation tests and validation-report comparison passed. The no_std and cross-language checks continue; strict Ruff remains clean and whitespace checks pass.
