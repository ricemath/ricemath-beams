Refactor capi/tests/smoke.c to address the listed clang-tidy findings.
Preserve check labels, counts, call order, exit codes, and example output.
Read the repository rules and checked sources before editing; change only the C test plus these required notes.
Run the focused C validation and the declared project gate, recording tool availability and outcomes.
Baseline clang-tidy reproduced the size, complexity, and declaration findings; both clang-tidy and cppcheck are installed. Split the type macro into topic helpers and replaced GOOD's do/while with a sequenced expression; validating next.
Refactored clang-tidy passes with no project finding; full C lint (GCC analyzer, sanitizer smoke test, clang-tidy, cppcheck) passed in the gate. Gate is running Rust tests; checking expanded check labels against the original base.
The initial preservation comparison encountered shortened git source output; comparing the complete original macro prefix verified all 131 expanded check sites, labels, and source order. Original and refactored smoke tests both report 365 checks, 0 failed.
Finished: tools/gate.sh exited successfully with GATE GREEN; clang-tidy and cppcheck both ran successfully. Changes are limited to capi/tests/smoke.c and this required worker note; no suppressions, configuration, fixtures, or library code changed.
