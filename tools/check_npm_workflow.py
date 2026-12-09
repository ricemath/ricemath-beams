"""Gate check of .github/workflows/npm.yml: the triggers, the tag check, the publish gate and the pins.

A manual run (workflow_dispatch) may run only "npm publish --dry-run". The real publish runs only
for a tag npm-v<version>, in the GitHub environment npm. Standard library only. Usage:
    python3 -I tools/check_npm_workflow.py [path]        check a workflow (default: npm.yml)
    python3 -I tools/check_npm_workflow.py --self-test   check that bad files fail the check
"""

import re
import sys
from pathlib import Path

WORKFLOW = Path(".github/workflows/npm.yml")
MIN_NPM = (5, 1)  # npm 11.5.1 or later: trusted publishing needs it
TAG_LINE = re.compile(r"""^\s*tags:""")
TAG_TRIGGER = re.compile(r"""^\s*tags:\s*\[\s*(['"])npm-v\*\1\s*\]\s*$""")
DISPATCH = re.compile(r"^  workflow_dispatch:\s*$", re.MULTILINE)
JOB = re.compile(r"^  ([A-Za-z_][\w-]*):\s*$")
REAL_PUBLISH = re.compile(r"\bnpm publish\b(?!.*--dry-run)")
DRY_RUN = "npm publish --dry-run --access public"
TAG_GUARD = "github.ref_type == 'tag'"
TAG_PREFIX = "startsWith(github.ref_name, 'npm-v')"
ENVIRONMENT = re.compile(
    r"^    environment:\s*npm\s*$|^    environment:\n      name: npm\s*$", re.MULTILINE
)
USES = re.compile(r"^\s*(?:-\s*)?uses\s*:")
USES_PIN = re.compile(
    r"^\s*(?:-\s*)?uses:\s*[\w.-]+/[\w.-]+(?:/[\w./-]+)?@[0-9a-f]{40}\s+# v\S+\s*$"
)
NPM_PIN = re.compile(r"\bnpm@([\w.]+)")


def jobs_of(lines: list[str]) -> dict[str, list[tuple[int, str]]]:
    """Map each top-level job name to its (line number, text) pairs."""
    jobs: dict[str, list[tuple[int, str]]] = {}
    current = ""
    in_jobs = False
    for number, line in enumerate(lines, 1):
        if line == "jobs:":
            in_jobs = True
            continue
        if not in_jobs:
            continue
        match = JOB.match(line)
        if match:
            current = match.group(1)
            jobs[current] = []
        elif current:
            jobs[current].append((number, line))
    return jobs


def check_triggers(lines: list[str], text: str) -> list[tuple[int, str]]:
    """The only tag trigger is npm-v*, and workflow_dispatch is kept."""
    errors = []
    tag_lines = [number for number, line in enumerate(lines, 1) if TAG_LINE.match(line)]
    if not any(TAG_TRIGGER.match(lines[number - 1]) for number in tag_lines):
        where = tag_lines[0] if tag_lines else 1
        errors.append((where, "tag pattern must be tags: ['npm-v*']"))
    if not DISPATCH.search(text):
        errors.append((1, "workflow_dispatch trigger is missing"))
    return errors


def check_publish_jobs(jobs: dict[str, list[tuple[int, str]]]) -> list[tuple[int, str]]:
    """A real publish needs the tag guard, the environment npm and --provenance."""
    errors = []
    for name, block in jobs.items():
        body = "\n".join(line for _, line in block)
        publishes = [number for number, line in block if REAL_PUBLISH.search(line)]
        guard = re.search(r"^    if:(.*)$", body, re.MULTILINE)
        guarded = bool(guard) and TAG_GUARD in guard.group(1) and TAG_PREFIX in guard.group(1)
        has_env = bool(ENVIRONMENT.search(body))
        for number, line in block:
            if REAL_PUBLISH.search(line):
                if not guarded:
                    errors.append(
                        (number, "job " + name + " runs npm publish without the tag guard "
                         "(it can run on workflow_dispatch)")
                    )
                if not has_env:
                    errors.append((number, "job " + name + " publishes without environment: npm"))
                if "--provenance" not in line:
                    errors.append((number, "the publish in job " + name + " lacks --provenance"))
        if not publishes and "id-token" in body:
            errors.extend(
                (number, "id-token is allowed only in a job that publishes")
                for number, line in block
                if "id-token" in line
            )
    return errors


def check_dry_run(lines: list[str]) -> list[tuple[int, str]]:
    """The manual run must have the dry run step."""
    if any(DRY_RUN in line for line in lines):
        return []
    return [(1, "the manual run does not run '" + DRY_RUN + "'")]


def check_tag_check(lines: list[str], text: str) -> list[tuple[int, str]]:
    """A tag run compares the tag with npm-v plus the version of wasm/js/package.json."""
    if "wasm/js/package.json" in text and '"npm-v${v}"' in text:
        return []
    return [(1, "the tag/version check is missing (npm-v plus wasm/js/package.json version)")]


def check_pins(lines: list[str]) -> list[tuple[int, str]]:
    """Every uses line is pinned to a full 40-hex commit with a version comment."""
    return [
        (number, "action is not pinned by a full 40-character commit sha with a version comment")
        for number, line in enumerate(lines, 1)
        if USES.match(line) and not USES_PIN.match(line)
    ]


def check_npm_versions(lines: list[str]) -> list[tuple[int, str]]:
    """Each npm@ install names an exact 11.x version of 11.5.1 or later."""
    errors = []
    for number, line in enumerate(lines, 1):
        for match in NPM_PIN.finditer(line):
            found = re.fullmatch(r"11\.(\d+)\.(\d+)", match.group(1))
            if not found or (int(found.group(1)), int(found.group(2))) < MIN_NPM:
                errors.append(
                    (number, "npm@" + match.group(1) + " is not an exact 11.x version of 11.5.1 or later")
                )
    return errors


def check(text: str) -> list[tuple[int, str]]:
    """Return (line, problem) pairs; an empty list means the file passes."""
    lines = text.splitlines()
    return (
        check_triggers(lines, text)
        + check_publish_jobs(jobs_of(lines))
        + check_dry_run(lines)
        + check_tag_check(lines, text)
        + check_pins(lines)
        + check_npm_versions(lines)
    )


def self_test(path: Path) -> list[str]:
    """Return problems: the current file must pass, and each bad variant must fail."""
    good = path.read_text(encoding="utf-8")
    problems = [
        "the current workflow fails its own check: line " + str(number) + ": " + problem
        for number, problem in check(good)
    ]
    cuts = {
        "real publish can run on workflow_dispatch": good.replace(
            "    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')\n", "", 1
        ),
        "manual run without --dry-run": good.replace(DRY_RUN, "npm publish --access public", 1),
        "publish without environment npm": good.replace("    environment: npm\n", "", 1),
        "tag pattern not npm-v*": good.replace("tags: ['npm-v*']", "tags: ['v*']", 1),
        "no tag/version check": good.replace('"npm-v${v}"', '"v${v}"', 1),
        "action not pinned by sha": good.replace(
            "actions/setup-node@49933ea5288caeca8642d1e84afbd3f7d6820020",
            "actions/setup-node@v4",
            1,
        ),
        "npm floating major 11": good.replace("npm@11.5.1", "npm@11", 1),
    }
    for label, bad in cuts.items():
        if bad == good:
            problems.append("the self-test mutation did not apply: " + label)
            continue
        errors = check(bad)
        if not errors:
            problems.append("the check did not fail on: " + label)
        elif not all(isinstance(number, int) and number >= 1 for number, _ in errors):
            problems.append("the check does not name a line on: " + label)
    return problems


def main(argv: list[str]) -> int:
    """Run the check on a file, or the self-test."""
    if argv[1:2] == ["--self-test"]:
        problems = self_test(WORKFLOW)
        for problem in problems:
            print("gate: ERROR: npm workflow: " + problem, file=sys.stderr)
        if problems:
            return 1
        print("npm workflow check self-test: ok")
        return 0
    path = Path(argv[1]) if len(argv) > 1 else WORKFLOW
    errors = check(path.read_text(encoding="utf-8"))
    for number, problem in errors:
        print("gate: ERROR: npm workflow: " + str(path) + ":" + str(number) + ": " + problem,
              file=sys.stderr)
    if errors:
        return 1
    print("npm workflow check: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
