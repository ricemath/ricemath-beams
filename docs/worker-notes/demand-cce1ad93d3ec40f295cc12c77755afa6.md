# Worker notes: BEAMS-PYTHON-WHEEL-PYRMBEAMS revision 5
- Review finding: gate failed with "python/LICENSE-MIT differs from LICENSE-MIT" (gitignored copy made by setup.py).
- Plan: check the licence files inside the built wheel against the root files instead of the python/ copies.
- Also check refurb on python/ (post-check said report-error ValueError).
- Replaced the python/ cmp check in tools/gate.sh with a check of the licences inside the wheel; running the gate next.
