Refactor tools/oracle/exact.py to clear its recorded lint findings without changing arithmetic or public signatures.
Read repository plan and provenance before changing code; preserve all generated fixture bytes.
Use focused Ruff checks, update only the permitted generator SHA256 manifest line, and run tools/gate.sh.
Keep scope to the oracle, its lint baseline, the permitted manifest hash, and this required work record.
Confirmed all 78 strict Ruff findings before editing; implemented types, docs, constructor preservation via dataclasses and ordered list transformations. SymPy is absent from the default Python environment; next verify lint and gate prerequisites.
