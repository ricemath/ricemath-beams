# Copyright (c) 2026 Kevin J. Rice
"""Print the state of the GIL before and after the import of the package, as JSON.

Run it in a fresh process: `python gil_probe.py`. The output is `[before, after]`.
"""

import importlib
import json
import sys


def main() -> None:
    """Read `sys._is_gil_enabled()` before and after the import of pyrmathbeams."""
    check = getattr(sys, "_is_gil_enabled", lambda: True)
    before = check()
    importlib.import_module("pyrmathbeams")

    print(json.dumps([before, check()]))


if __name__ == "__main__":
    main()
