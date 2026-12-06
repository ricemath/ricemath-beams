Refactor tools/oracle/exact.py to clear its recorded lint findings without changing arithmetic or public signatures.
Read repository plan and provenance before changing code; preserve all generated fixture bytes.
Use focused Ruff checks, update only the permitted generator SHA256 manifest line, and run tools/gate.sh.
Keep scope to the oracle, its lint baseline, the permitted manifest hash, and this required work record.
