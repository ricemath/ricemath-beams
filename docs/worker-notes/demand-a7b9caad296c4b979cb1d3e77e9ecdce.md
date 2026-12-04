Resolve the merge conflict in excel-xll/tests/harness.c while preserving both branches' tests.
Inspect the conflict and repository build rules before editing.
Run the focused XLL harness checks and the repository gate where available.
Leave the resolved files on disk for the launcher to commit; make no git writes.
Inspected both sides: preserve test_replay_shapes and docs_check before the shared extra/fixture tests; CodeGraph returned no indexed source.
Confirmed the original conflict fails C compilation; combined both calls and the focused strict syntax check now passes. Next run the full gate, including XLL build and Wine replay.
Resolved harness retains replay-shape checks, documentation checks, extra UDF checks and fixture replay. Full gate has passed fixture/spec/fmt/clippy and is running C lint.
