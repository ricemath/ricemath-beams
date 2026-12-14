"""Gate check of .github/workflows/wheels.yml: the triggers, the publish job and the pins.

No workflow file may name the retired runners macos-13 or macos-14.
No build for an ubuntu-* runner may have manylinux off: PyPI refuses a linux_* wheel tag.

Standard library only. Usage:
    python3 -I tools/check_wheels_publish.py [path]        check a workflow (default: wheels.yml)
    python3 -I tools/check_wheels_publish.py --self-test   check that bad files fail the check
"""

import re
import sys
from pathlib import Path

WORKFLOW = Path(".github/workflows/wheels.yml")
WORKFLOWS = Path(".github/workflows")
# GitHub retired these runners: a job on macos-13 never gets a runner and a job on macos-14
# stops with "configuration not supported". Use macos-15-intel (x86_64) and macos-15 (arm64).
RETIRED_RUNNER = re.compile(r"\bmacos-1[34]\b")
USES_PIN = re.compile(r"uses: [\w.-]+/[\w.-]+(?:/[\w./-]+)?@[0-9a-f]{40} # v\S+$")
MULTI = re.MULTILINE
UBUNTU = re.compile(r"\bubuntu-[\w.-]+")
MANYLINUX_OFF = re.compile(
    r"""\bmanylinux:[ \t]*(["']?)off\1(?=[ \t]*(?:[,}#]|$))""", MULTI | re.IGNORECASE
)


def jobs_of(text: str) -> dict[str, str]:
    """Map each top-level job name to the text of its block."""
    if "\njobs:\n" not in text:
        return {}
    blocks: dict[str, list[str]] = {}
    current = ""
    for line in text.split("\njobs:\n", 1)[1].splitlines():
        match = re.match(r"^  ([A-Za-z_][\w-]*):\s*$", line)
        if match:
            current = match.group(1)
            blocks[current] = []
        elif current:
            blocks[current].append(line)
    return {name: "\n".join(lines) for name, lines in blocks.items()}


def check_triggers(text: str) -> list[str]:
    """Check that the only tag trigger is py-v* and workflow_dispatch is kept."""
    errors = []
    tag_lines = [line.strip() for line in text.splitlines() if re.match(r"^\s*tags:", line)]
    if tag_lines != ['tags: ["py-v*"]']:
        errors.append("the only tag trigger must be py-v*, found: " + repr(tag_lines))
    if not re.search(r"^  workflow_dispatch:\s*$", text, MULTI):
        errors.append("workflow_dispatch trigger is missing")
    return errors


def check_publish(blocks: dict[str, str]) -> list[str]:
    """Check the publish job: build needs, tag gate, PyPI environment and id-token."""
    errors = []
    if "publish" not in blocks:
        return ["the job publish is missing"]
    publish = blocks["publish"]
    needs = re.search(r"^    needs:\s*\[?([^\]\n]*)\]?\s*$", publish, MULTI)
    needed = set(re.findall(r"[\w-]+", needs.group(1))) if needs else set()
    build_jobs = [name for name in blocks if name != "publish"]
    if not build_jobs:
        errors.append("no build job")
    errors.extend(
        "publish does not need the build job " + name for name in build_jobs if name not in needed
    )
    checks = [
        (
            r"^    if: startsWith\(github\.ref, 'refs/tags/py-v'\)\s*$",
            "publish does not run only on refs/tags/py-v",
        ),
        (r"^    runs-on: ubuntu-24\.04\s*$", "publish does not run on ubuntu-24.04"),
        (
            r"^    environment:\n      name: pypi\n      url: https://pypi\.org/p/pyrmathbeams\s*$",
            "publish environment is not pypi with url https://pypi.org/p/pyrmathbeams",
        ),
        (
            r"^    permissions:\n      id-token: write\n      contents: read\s*$",
            "publish permissions are not id-token: write and contents: read",
        ),
        (
            (
                r"uses: pypa/gh-action-pypi-publish@[0-9a-f]{40} # v\S+\s*\n"
                r"\s+with:\n\s+packages-dir: dist\s*$"
            ),
            "publish does not publish dist with pypa/gh-action-pypi-publish",
        ),
    ]
    for pattern, message in checks:
        if not re.search(pattern, publish, MULTI):
            errors.append(message)
    if (
        "pattern: wheels-*" not in publish
        or "merge-multiple: true" not in publish
        or "path: dist" not in publish
    ):
        errors.append("publish does not download the wheels-* artifacts into dist")
    if "GITHUB_REF_NAME#py-v" not in publish or "python/pyproject.toml" not in publish:
        errors.append("publish has no version check of python/pyproject.toml against the tag")
    if "pyrmathbeams-*" not in publish:
        errors.append("publish has no file-name check for dist")
    return errors


def check_id_token(text: str, blocks: dict[str, str]) -> list[str]:
    """id-token: write appears only in the publish job."""
    errors = [
        "job " + name + " must not have id-token"
        for name, block in blocks.items()
        if name != "publish" and "id-token" in block
    ]
    if "id-token" in text.split("\njobs:\n", 1)[0]:
        errors.append("id-token must not be set at the top level")
    return errors


def check_pins(text: str) -> list[str]:
    """Every uses line is pinned to a full 40-hex commit with a version comment."""
    return [
        "unpinned action: " + line.strip()
        for line in text.splitlines()
        if re.match(r"^\s*(?:-\s*)?uses\s*:", line)
        and line.strip() != "uses: ./.github/workflows/platform-wheels.yml"
        and not USES_PIN.search(line.strip())
    ]


def check_runners(name: str, text: str) -> list[str]:
    """Return one error for each line of a workflow that names a retired macOS runner."""
    return [
        f"{name}: line {number}: retired macOS runner (use macos-15-intel or macos-15)"
        for number, line in enumerate(text.splitlines(), 1)
        if RETIRED_RUNNER.search(line)
    ]


def check_manylinux(blocks: dict[str, str]) -> list[str]:
    """Return one error for each ubuntu-* runner that builds with manylinux off."""
    errors = []
    for name, block in blocks.items():
        matrix, _, steps = re.sub(r"(?m)(^|\s)#.*$", r"\1", block).partition("\n    steps:\n")
        off = set()
        if MANYLINUX_OFF.search(steps):
            off.update(UBUNTU.findall(matrix))
        for entry in re.split(r"^\s*- ", matrix, flags=MULTI):
            if MANYLINUX_OFF.search(entry):
                off.update(UBUNTU.findall(entry))
        errors.extend(
            f"job {name}: manylinux is off for the runner {runner} (PyPI refuses a linux_* tag)"
            for runner in sorted(off)
        )
    return errors


def check(text: str) -> list[str]:
    """Return the list of problems; an empty list means the file passes."""
    blocks = jobs_of(text)
    return (
        check_triggers(text)
        + check_publish(blocks)
        + check_id_token(text, blocks)
        + check_pins(text)
        + check_runners(str(WORKFLOW), text)
        + check_manylinux(blocks)
    )


def self_test_manylinux(good: str) -> list[str]:
    """Both forms of manylinux off must fail and name the runner; correct files must pass."""
    step = "          manylinux: auto\n"
    per_entry = good.replace(step, "          manylinux: ${{ matrix.manylinux }}\n", 1)
    arm = "          - os: ubuntu-24.04-arm\n"
    mac = "          - os: macos-15\n"
    both = ["ubuntu-24.04", "ubuntu-24.04-arm"]
    one = ["ubuntu-24.04-arm"]
    bad = {
        'step manylinux: "off"': (good.replace(step, '          manylinux: "off"\n', 1), both),
        "step manylinux: off": (good.replace(step, "          manylinux: off # x\n", 1), both),
        'matrix entry manylinux: "off"': (
            per_entry.replace(arm, arm + '            manylinux: "off"\n', 1),
            one,
        ),
        "matrix entry with manylinux before os": (
            per_entry.replace(
                arm, "          - manylinux: 'off'\n            os: ubuntu-24.04-arm\n", 1
            ),
            one,
        ),
    }
    failures = []
    for label, (text, runners) in bad.items():
        errors = check(text)
        failures.extend(
            f"the check did not name {runner} on: {label}"
            for runner in runners
            if not any(f"runner {runner} " in error for error in errors)
        )
    correct = {
        "matrix entry manylinux: auto": per_entry.replace(
            arm, arm + "            manylinux: auto\n", 1
        ),
        "manylinux off on a macOS entry": per_entry.replace(
            mac, mac + '            manylinux: "off"\n', 1
        ),
    }
    failures.extend(
        "the check failed on a correct file: " + label
        for label, text in correct.items()
        if text == good or check(text)
    )
    return failures


def self_test() -> list[str]:
    """Return problems: the current file must pass, and each bad variant must fail."""
    good = WORKFLOW.read_text(encoding="utf-8")
    problems = check(good)
    if problems:
        return ["the current workflow fails its own check: " + "; ".join(problems)]
    cuts = {
        "no publish job": good.split("\n  publish:\n", 1)[0] + "\n",
        "unpinned action": good.replace(
            "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1",
            "actions/checkout@v4",
            1,
        ),
        "v* tag trigger": good.replace('tags: ["py-v*"]', 'tags: ["v*"]', 1),
        "id-token in a build job": good.replace(
            "    runs-on: ${{ matrix.os }}\n",
            "    runs-on: ${{ matrix.os }}\n    permissions:\n      id-token: write\n",
            1,
        ),
        "publish without needs": good.replace("    needs: [wheels]\n", "", 1),
        "wrong environment url": good.replace(
            "https://pypi.org/p/pyrmathbeams", "https://pypi.org/p/other", 1
        ),
        "retired x86_64 macOS runner": good.replace("os: macos-15-intel\n", "os: macos-13\n", 1),
        "retired arm64 macOS runner": good.replace("os: macos-15\n", "os: macos-14\n", 1),
        "no version check": good.replace("GITHUB_REF_NAME#py-v", "GITHUB_REF_NAME", 1),
    }
    # Matrix regressions are checked against the called workflow, rather than the caller.
    if "uses: ./.github/workflows/platform-wheels.yml" in good:
        cuts.pop("id-token in a build job")
        cuts.pop("retired x86_64 macOS runner")
        cuts.pop("retired arm64 macOS runner")
        cuts["remote workflow without a pin"] = good.replace(
            "uses: ./.github/workflows/platform-wheels.yml", "uses: owner/repo/workflow@main"
        )
        cuts["id-token in called job"] = good.replace(
            "    uses: ./.github/workflows/platform-wheels.yml",
            "    permissions:\n      id-token: write\n"
            "    uses: ./.github/workflows/platform-wheels.yml",
        )
    failures = [
        "the check did not fail on: " + label for label, bad in cuts.items() if not check(bad)
    ]
    if not check_runners("other.yml", "runs-on: macos-13\n"):
        failures.append("a retired runner in another workflow file is not rejected")
    if check_runners("other.yml", "runs-on: macos-15\n"):
        failures.append("a current runner in another workflow file is rejected")
    inline = (
        'on:\n  push:\n    tags: ["py-v*"]\n  workflow_dispatch:\n'
        'jobs:\n  wheels:\n    runs-on: ${{ matrix.os }}\n'
        '    strategy:\n      matrix:\n        include:\n'
        '          - os: ubuntu-24.04\n          - os: ubuntu-24.04-arm\n'
        '          - os: macos-15\n    steps:\n'
        '      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1\n'
        '        with:\n          manylinux: auto\n'
        '\n  publish:\n' + good.split("\n  publish:\n", 1)[1]
    )
    return failures + self_test_manylinux(inline)


def main(argv: list[str]) -> int:
    """Run the check on a file, or the self-test."""
    if argv[1:2] == ["--self-test"]:
        errors = self_test()
    else:
        path = Path(argv[1]) if len(argv) > 1 else WORKFLOW
        errors = check(path.read_text(encoding="utf-8"))
        for other in sorted(WORKFLOWS.glob("*.yml")):
            if other.resolve() != path.resolve():
                errors.extend(check_runners(str(other), other.read_text(encoding="utf-8")))
    for error in errors:
        print("gate: ERROR: wheels publish: " + error, file=sys.stderr)
    if errors:
        return 1
    print("wheels publish check: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
