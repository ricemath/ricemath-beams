Start: gate lint says noqa forbidden in python/pyrmathbeams/_whole_task.py; also test_package_contract fails. Will inspect and fix both.
Replaced noqa with *args/**inputs + explicit __signature__; running lint + python tests
Done: noqa removed, ruff/lint/808 python tests pass; committed via snapshot.
