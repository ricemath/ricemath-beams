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


def artifact_names(block: str) -> list[str]:
    """Return the artifact names that the upload-artifact steps of a job block set."""
    names = []
    for step in re.split(r"^      - ", block, flags=MULTI):
        if re.search(r"^\s*(?:- )?uses: actions/upload-artifact@", step, MULTI):
            found = re.search(r"^\s+name:[ \t]*(\S+)", step.split("with:", 1)[-1], MULTI)
            names.append(found.group(1).strip("\"'") if found else "")
    return names


def is_auxiliary(block: str) -> bool:
    """Return True when the job uploads artifacts, all named extra-* and none wheels-*."""
    names = artifact_names(block)
    return bool(names) and all(
        n.startswith("extra-") and not n.startswith("wheels-") for n in names
    )


def check_pyodide(pyodide: str, needed: set[str]) -> list[str]:
    """Check the pyodide job: artifact, publish needs, pins and the size check."""
    errors = []
    if "name: wheels-pyodide" not in pyodide:
        errors.append("the job pyodide does not upload the artifact wheels-pyodide")
    if "pyodide" not in needed:
        errors.append("publish does not need the job pyodide")
    pin = "62ecaa994dad20320be4efba7e56e2dd5ff45123"
    if pin not in pyodide or "cp314-pyodide_wasm32" not in pyodide:
        errors.append(
            "the job pyodide does not pin cibuildwheel 4.4.0 and the build cp314-pyodide_wasm32"
        )
    if "5242880" not in pyodide:
        errors.append("the job pyodide has no size check of 5 MB")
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
        "publish does not need the build job " + name for name in build_jobs
        if name not in needed and not is_auxiliary(blocks[name])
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
    errors.extend(check_pyodide(blocks.get("pyodide", ""), needed))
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
        if re.match(r"^\s*(?:-\s*)?uses\s*:", line) and not USES_PIN.search(line.strip())
        and not re.match(r"^\s*(?:-\s*)?uses\s*:\s*\./\.github/workflows/[\w.-]+\.yml\s*$", line)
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


PLATFORM = Path(".github/workflows/platform-wheels.yml")


def check_platform(text: str) -> list[str]:
    """Check the shared build workflow: pins, id-token, retired runners and manylinux."""
    blocks = jobs_of(text)
    errors = check_id_token(text, blocks)
    return (
        errors
        + check_pins(text)
        + check_runners(str(PLATFORM), text)
        + check_manylinux(blocks)
    )


def check(text: str) -> list[str]:
    """Return the list of problems of wheels.yml; an empty list means the file passes."""
    blocks = jobs_of(text)
    return (
        check_triggers(text)
        + check_publish(blocks)
        + check_id_token(text, blocks)
        + check_pins(text)
        + check_runners(str(WORKFLOW), text)
    )


def self_test_manylinux(good: str) -> list[str]:
    """Each form of manylinux off must fail and name the runner; correct files must pass."""
    step = "          manylinux: auto\n"
    arm = "os: ubuntu-24.04-arm, target: aarch64-unknown-linux-gnu"
    mac = "os: macos-15, target"
    both = ["ubuntu-24.04", "ubuntu-24.04-arm"]
    bad = {
        'step manylinux: "off"': (good.replace(step, '          manylinux: "off"\n', 1), both),
        "step manylinux: off": (good.replace(step, "          manylinux: off # x\n", 1), both),
        "matrix entry manylinux: off": (
            good.replace(arm, arm.replace(", target", ", manylinux: off, target", 1), 1),
            ["ubuntu-24.04-arm"],
        ),
    }
    failures = []
    for label, (text, runners) in bad.items():
        errors = check_platform(text)
        failures.extend(
            f"the check did not name {runner} on: {label}"
            for runner in runners
            if not any(f"runner {runner} " in error for error in errors)
        )
    correct = {
        "matrix entry manylinux: auto": good.replace(
            arm, arm.replace(", target", ", manylinux: auto, target", 1), 1
        ),
        "manylinux off on a macOS entry": good.replace(
            mac, 'os: macos-15, manylinux: "off", target', 1
        ),
    }
    failures.extend(
        "the check failed on a correct file: " + label
        for label, text in correct.items()
        if text == good or check_platform(text)
    )
    return failures


def self_test_auxiliary(good: str) -> dict[str, str]:
    """Variants of wheels.yml that must fail: bad auxiliary jobs and a wheel job not in needs."""
    blocks = jobs_of(good)
    aux = next((n for n, b in blocks.items() if n != "publish" and is_auxiliary(b)), None)
    if aux is None:
        return {"no auxiliary job in wheels.yml": good}
    start = good.index(f"\n  {aux}:\n")
    end = good.index("\n  ", start + len(aux) + 5)
    while not re.match(r"\n  [A-Za-z_][\w-]*:\n", good[end:]):
        end = good.index("\n  ", end + 1)
    block = good[start:end]
    plain = block.split("\n    steps:", 1)[0] + "\n    steps:\n      - run: echo hi\n"
    return {
        "auxiliary job uploads wheels-*": good.replace(
            block, block.replace("name: extra-", "name: wheels-")
        ),
        "job without an upload not in needs": good.replace(block, plain),
        "wheel job not in needs": good.replace(
            "    needs: [wheels, pyodide]\n", "    needs: []\n", 1
        ),
        "pyodide job not in needs": good.replace("needs: [wheels, pyodide]", "needs: [wheels]", 1),
    }


def self_test() -> list[str]:
    """Return problems: the current files must pass, and each bad variant must fail."""
    good = WORKFLOW.read_text(encoding="utf-8")
    shared = PLATFORM.read_text(encoding="utf-8")
    problems = check(good) + check_platform(shared)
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
            "    uses: ./.github/workflows/platform-wheels.yml\n",
            "    uses: ./.github/workflows/platform-wheels.yml\n"
            "    permissions:\n"
            "      id-token: write\n",
            1,
        ),
        "publish without needs": good.replace("    needs: [wheels, pyodide]\n", "", 1),
        "wrong environment url": good.replace(
            "https://pypi.org/p/pyrmathbeams", "https://pypi.org/p/other", 1
        ),
        "no version check": good.replace("GITHUB_REF_NAME#py-v", "GITHUB_REF_NAME", 1),
    }
    failures = [
        "the mutation did not apply: " + label
        if bad == good else "the check did not fail on: " + label
        for label, bad in cuts.items()
        if bad == good or not check(bad)
    ]
    cuts.update(self_test_auxiliary(good))
    shared_cuts = {
        "retired x86_64 macOS runner": shared.replace("os: macos-15-intel", "os: macos-13", 1),
        "retired arm64 macOS runner": shared.replace("os: macos-15,", "os: macos-14,", 1),
        "id-token in a shared job": shared.replace(
            "  native:\n", "  native:\n    permissions:\n      id-token: write\n", 1
        ),
    }
    failures.extend(
        "the check did not fail on: " + label
        for label, bad in shared_cuts.items()
        if not check_platform(bad)
    )
    if not check_runners("other.yml", "runs-on: macos-13\n"):
        failures.append("a retired runner in another workflow file is not rejected")
    if check_runners("other.yml", "runs-on: macos-15\n"):
        failures.append("a current runner in another workflow file is rejected")
    return failures + self_test_manylinux(shared)


def main(argv: list[str]) -> int:
    """Run the check on a file, or the self-test."""
    if argv[1:2] == ["--self-test"]:
        errors = self_test()
    else:
        path = Path(argv[1]) if len(argv) > 1 else WORKFLOW
        errors = check(path.read_text(encoding="utf-8"))
        if PLATFORM.exists():
            errors.extend(check_platform(PLATFORM.read_text(encoding="utf-8")))
        for other in sorted(WORKFLOWS.glob("*.yml")):
            if other.resolve() not in (path.resolve(), PLATFORM.resolve()):
                errors.extend(check_runners(str(other), other.read_text(encoding="utf-8")))
    for error in errors:
        print("gate: ERROR: wheels publish: " + error, file=sys.stderr)
    if errors:
        return 1
    print("wheels publish check: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
