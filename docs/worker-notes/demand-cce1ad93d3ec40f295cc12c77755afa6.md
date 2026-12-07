# Worker notes: BEAMS-PYTHON-WHEEL-PYRMBEAMS revision 5
- Review finding: gate failed with "python/LICENSE-MIT differs from LICENSE-MIT" (gitignored copy made by setup.py).
- Plan: check the licence files inside the built wheel against the root files instead of the python/ copies.
- Also check refurb on python/ (post-check said report-error ValueError).
- Replaced the python/ cmp check in tools/gate.sh with a check of the licences inside the wheel; running the gate next.
- 2026-12-07T20:34:43Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, .gitignore, Cargo.toml, docs/release-checklist-0.1.md, docs/worker-notes/demand-cce1ad93d3ec40f295cc12c77755afa6.md, python/tests/test_part1.py, tools/gate.sh.
- 2026-12-07T20:35:46Z launcher: no commit for 61 s; 213 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, .gitignore, Cargo.toml, docs/release-checklist-0.1.md, docs/worker-notes/demand-cce1ad93d3ec40f295cc12c77755afa6.md, python/tests/test_part1.py, tools/gate.sh.
- Gate exit 0, last line GATE GREEN, wheel step built, installed and passed the replay test. Done.
