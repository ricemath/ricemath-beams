# demand-cce1ad93 worker notes
- Review finding: gate cmp of python/LICENSE-* runs before the wheel build; those copies are gitignored, so a clean checkout fails.
- Plan: move the licence check after pip wheel (setup.py copies them), check refurb, run gate.
