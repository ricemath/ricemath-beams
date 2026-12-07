# demand-cce1ad93 worker notes
- Review finding: gate cmp of python/LICENSE-* runs before the wheel build; those copies are gitignored, so a clean checkout fails.
- Plan: move the licence check after pip wheel (setup.py copies them), check refurb, run gate.
- moved licence cmp after pip wheel; FURB173 fixed; moved python/LICENSE-* away to simulate a clean checkout; running gate
- gate failed: comment word 'have' tripped gate-prerequisites regex; reworded; rerunning gate
- 2026-12-07T20:29:57Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, .gitignore, Cargo.toml, docs/release-checklist-0.1.md, docs/worker-notes/demand-cce1ad93d3ec40f295cc12c77755afa6.md, python/tests/test_part1.py, tools/gate.sh.
- 2026-12-07T20:30:58Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, .gitignore, Cargo.toml, docs/release-checklist-0.1.md, docs/worker-notes/demand-cce1ad93d3ec40f295cc12c77755afa6.md, python/tests/test_part1.py, tools/gate.sh.
- gate green (exit 0, GATE GREEN), wheel step ran without the python/LICENSE-* copies present at start; refurb clean. Done.
