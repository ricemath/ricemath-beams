Resolve the merge conflict in excel-xll/tests/harness.c, preserving both branches’ test coverage.
Inspect the conflict and the XLL validation commands before editing.
Run focused XLL checks, then tools/gate.sh; fix any resulting issue within task scope.
Leave the resolved tree on disk for the launcher to commit; do not write Git metadata.
Conflict markers absent; both replay checks and documentation checks are present. Running focused XLL lint to identify the gate failure.
Focused clang-tidy reproduced the failure: docs.c inclusion needs the documented single-translation-unit exception already used for replay.c. Added that local annotation; all tests remain intact.
