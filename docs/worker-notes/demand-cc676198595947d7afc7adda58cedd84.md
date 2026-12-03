The requested follow-up is to reduce the existing change from 421 lines to the 400-line budget.
I will inspect the current binding and tests, remove duplication without reducing coverage, and run tools/gate.sh.
No plan, fixture, dependency, or Petri changes are intended.
Consolidated the 12 repeated POD entries into one signature-and-result list; code and test coverage are unchanged. Next: focused Perl tests and the full gate.
Focused Perl suite passed all 113 tests; perlcritic, perltidy and podchecker passed for the edited module. Net additions are 390 including these notes; full gate is running.
The full gate stopped after the C checks; inspecting the failing output before deciding the next validation step.
Gate failure was a read-only staticcheck cache outside the checkout; rerunning with XDG_CACHE_HOME and GOLANGCI_LINT_CACHE in /tmp, without repository configuration changes.
- 2026-12-03T12:57:06Z launcher: no commit for 60 s; 243 s elapsed. Files changed so far: capi/include/ricemath_beams.h, capi/src/lib.rs, capi/tests/smoke.c, docs/c-api.md, docs/worker-notes/demand-cc676198595947d7afc7adda58cedd84.md, perl/MANIFEST, perl/lib/Math/RiceMath/Beams.pm, perl/lib/Math/RiceMath/Beams/Error.pm, perl/lib/Math/RiceMath/Beams/FFI.pm, perl/t/02-part2.t, tools/gate.sh.
The gate rerun is still active with writable tool caches; the focused Perl suite and documentation checks remain green.
Finished: full tools/gate.sh exited 0 with GATE GREEN using writable temporary caches; all 113 Perl tests passed. Consolidated POD preserves signatures and return descriptions, with no implementation or coverage changes.
