The requested follow-up is to reduce the existing change from 421 lines to the 400-line budget.
I will inspect the current binding and tests, remove duplication without reducing coverage, and run tools/gate.sh.
No plan, fixture, dependency, or Petri changes are intended.
Consolidated the 12 repeated POD entries into one signature-and-result list; code and test coverage are unchanged. Next: focused Perl tests and the full gate.
Focused Perl suite passed all 113 tests; perlcritic, perltidy and podchecker passed for the edited module. Net additions are 390 including these notes; full gate is running.
