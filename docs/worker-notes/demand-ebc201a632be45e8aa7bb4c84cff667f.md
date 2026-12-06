I will fix the reported exact.py type-checking and consecutive-append findings.
I will preserve arithmetic order, public signatures, and fixture bytes.
I will update only the generator hash in MANIFEST and run focused checks and the project gate.
Reproduced all seven reported findings; changed only the rational local and three append pairs, preserving arithmetic and element order.
Ruff and Refurb pass; all four Pyright attribute errors are gone, leaving only three missing-import errors for unavailable oracle packages. Fixture manifest and lint baseline checks pass; the full gate is running.
