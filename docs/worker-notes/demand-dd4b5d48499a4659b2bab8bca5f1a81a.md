Implement the shared language lint script using existing gate commands.
Add isolated Rust tests for language selection, findings, and missing tools.
Move independent lint checks into an early gate part; preserve build-dependent checks.
Run focused tests, all-language lint, and packaged-crate tests; leave the full gate to merge tests.
Inspected existing gate: preserve strict C, JavaScript, Go, Perl, MATLAB and Excel checks; no code is indexed in this checkout.
Added isolated Unix Rust tests first; running them against the missing script to establish failure.
- 2026-12-31T12:29:19Z launcher: no commit for 60 s; 152 s elapsed. Files changed so far: docs/worker-notes/demand-dd4b5d48499a4659b2bab8bca5f1a81a.md, tests/lint_script.rs.
Six new tests failed as expected before implementation. Added the lint script, gate part, and moved independent checks with original options.
Fixed isolated test PATH to use system utilities rather than environment wrappers. Full-language lint is still running its strict C checks.
All six focused Rust tests now pass. Checking strict Rust lints and package behavior next; all-language lint has completed C and wasm.
Strict Rust lint passed. mw-test filtered all Rust tests out; direct cargo test ran all six. Package extraction inside the checkout hit workspace discovery; retrying in a temporary folder outside it.
Packaged-crate tests and empty-HOME/PATH tests passed. Excel selected the system ESLint; corrected PATH priority to match the gate. Extending coverage to the remaining language folders.
Excel, PHP and Perl Alien lint now pass; other added language checks are running. Added failure aggregation coverage and portable system utility lookup to isolated tests.
Seven isolated tests pass in 0.59 seconds; lint-policy and gate-scope self-tests pass. A running shell saw a script edit, invalidating that run; the fresh all-language run uses a stable script.
All 111 gate prerequisite/platform regression tests passed. Seven focused Rust tests and strict clippy passed. Final all-language lint is still progressing without findings.
Final packaged-crate tests passed (7/7), and all 7 tests also passed with empty HOME and PATH=/usr/bin:/bin in 0.29 seconds. No source lint exemptions were needed.
Joined-file consistency, lint-policy self-tests and shell syntax checks passed. Reviewing final diff while the remaining language checks finish.
Executable mode and final diff checks passed. Full gate remains reserved for factory merge tests, as required by this work packet.
All-language lint has passed through PHP and Perl Alien, with Kotlin, Swift and Visual Basic remaining; no findings in the stable run.
Kotlin lint passed; waiting for Swift parsing and Visual Basic whitespace verification to complete.
Completed: sh tools/lint.sh --all exited 0 after all 18 language folders. Seven Rust tests, packaged-crate checks, empty-HOME checks, clippy, 111 prerequisite/platform tests, lint-policy checks and gate-scope checks passed. Full tools/gate.sh was not run, per the factory-only instruction.
