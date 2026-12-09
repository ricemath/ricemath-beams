"""Gate check of the action pins of every workflow file.

Two things fail the check:
  * any file that pins pypa/gh-action-pypi-publish to aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b,
    a commit that does not exist in that repository (the real v1.14.3 is 7245906f);
  * any "uses: owner/repo@<ref>" line whose ref is not 40 lowercase hex characters.

The gate has no network, so the check never asks GitHub whether a commit exists.

Standard library only. Usage:
    python3 -I tools/check_action_pins.py [path ...]    check files
                                                        (default: .github/workflows/*.yml)
    python3 -I tools/check_action_pins.py --self-test   check that bad files fail the check
"""

import re
import sys
from pathlib import Path

WORKFLOWS = Path(".github/workflows")
BAD_PYPI_PIN = "aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b"
BAD_PYPI_ACTION = "pypa/gh-action-pypi-publish@" + BAD_PYPI_PIN
USES = re.compile(r"^\s*(?:-\s+)?uses:\s*['\"]?([\w.-]+/[\w.-]+(?:/[\w./-]+)?)@([^\s'\"#]+)")
FULL_SHA = re.compile(r"[0-9a-f]{40}")


def problems(name: str, text: str) -> list[str]:
    """Return one message per bad pin, each naming the file and line."""
    found = []
    for number, line in enumerate(text.splitlines(), 1):
        if BAD_PYPI_ACTION in line:
            found.append(f"{name}:{number}: pins {BAD_PYPI_ACTION}, a commit that does not "
                         "exist; use pypa/gh-action-pypi-publish@"
                         "7245906fb61fa33a13554f9d5fb856fe61758086 # v1.14.3")
            continue
        match = USES.match(line)
        if match and not FULL_SHA.fullmatch(match.group(2)):
            found.append(f"{name}:{number}: action {match.group(1)} is pinned to "
                         f"{match.group(2)!r}, which is not a 40-character lowercase hex commit")
    return found


SELF_TEST_BAD_PIN = (
    "jobs:\n  publish:\n    steps:\n"
    f"      - uses: {BAD_PYPI_ACTION} # v1.14.3\n"
)
SELF_TEST_SHORT_SHA = (
    "jobs:\n  build:\n    steps:\n"
    "      - uses: actions/checkout@34e114876b0b11c390a56381ad16ebd13914f8d # v4\n"
)
SELF_TEST_GOOD = (
    "jobs:\n  publish:\n    steps:\n"
    "      - uses: actions/checkout@34e114876b0b11c390a56381ad16ebd13914f8d5 # v4\n"
    "      - uses: pypa/gh-action-pypi-publish@7245906fb61fa33a13554f9d5fb856fe61758086 # v1.14.3\n"
    "      - run: echo uses: nothing@to-check\n"
)


def self_test() -> int:
    """Each bad case must produce a problem and the good case none."""
    cases = [
        ("bad pin", SELF_TEST_BAD_PIN, True),
        ("short sha", SELF_TEST_SHORT_SHA, True),
        ("correct file", SELF_TEST_GOOD, False),
    ]
    for label, text, should_fail in cases:
        found = problems("self-test:" + label, text)
        if bool(found) != should_fail:
            print(f"check_action_pins: self-test '{label}' gave {found!r}", file=sys.stderr)
            return 1
    print("check_action_pins: self-test passed (bad pin, short sha, correct file)")
    return 0


def main(argv: list[str]) -> int:
    """Check the files named on the command line, or every workflow file."""
    if argv == ["--self-test"]:
        return self_test()
    if argv and argv[0].startswith("--"):
        print(__doc__, file=sys.stderr)
        return 2
    paths = [Path(arg) for arg in argv] or sorted(WORKFLOWS.glob("*.yml"))
    failures = []
    for path in paths:
        failures += problems(str(path), path.read_text(encoding="utf-8"))
    for failure in failures:
        print("gate: ERROR: " + failure, file=sys.stderr)
    if failures:
        return 1
    print(f"check_action_pins: {len(paths)} workflow file(s) pinned by full commit hash")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
