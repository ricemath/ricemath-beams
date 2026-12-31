Implement the shared language lint script using existing gate commands.
Add isolated Rust tests for language selection, findings, and missing tools.
Move independent lint checks into an early gate part; preserve build-dependent checks.
Run focused tests, all-language lint, and packaged-crate tests; leave the full gate to merge tests.
Inspected existing gate: preserve strict C, JavaScript, Go, Perl, MATLAB and Excel checks; no code is indexed in this checkout.
