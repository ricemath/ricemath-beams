"""Gate check of .github/workflows/wheels.yml: the publish job, the triggers and the pins.

Standard library only. Usage:
    python3 -I tools/check_wheels_publish.py [path]     check a workflow file (default: wheels.yml)
    python3 -I tools/check_wheels_publish.py --self-test  check that the checks fail on bad files
"""

import re
import sys
from pathlib import Path

WORKFLOW = Path(".github/workflows/wheels.yml")
USES_PIN = re.compile(r"uses: [\w.-]+/[\w.-]+(?:/[\w./-]+)?@[0-9a-f]{40} # v\S+$")


def jobs_of(text):
    """Map each top-level job name to the text of its block."""
    if "\njobs:\n" not in text:
        return {}
    body = text.split("\njobs:\n", 1)[1]
    blocks = {}
    current = None
    for line in body.splitlines():
        match = re.match(r"^  ([A-Za-z_][\w-]*):\s*$", line)
        if match:
            current = match.group(1)
            blocks[current] = []
        elif current is not None:
            blocks[current].append(line)
    return {name: "\n".join(lines) for name, lines in blocks.items()}


def check(text):
    """Return the list of problems; an empty list means the file passes."""
    errors = []

    # Triggers: a py-v* tag and workflow_dispatch only; no v* tag trigger.
    tag_lines = [line.strip() for line in text.splitlines() if re.match(r"^\s*tags:", line)]
    if tag_lines != ['tags: ["py-v*"]']:
        errors.append("the only tag trigger must be py-v*, found: " + repr(tag_lines))
    if not re.search(r"^  workflow_dispatch:\s*$", text, re.M):
        errors.append("workflow_dispatch trigger is missing")

    blocks = jobs_of(text)
    if "publish" not in blocks:
        errors.append("the job publish is missing")
        publish = ""
    else:
        publish = blocks["publish"]
    build_jobs = [name for name in blocks if name != "publish"]
    if not build_jobs:
        errors.append("no build job")

    needs = re.search(r"^    needs:\s*\[?([^\]\n]*)\]?\s*$", publish, re.M)
    needed = set(re.findall(r"[\w-]+", needs.group(1))) if needs else set()
    for name in build_jobs:
        if name not in needed:
            errors.append("publish does not need the build job " + name)
    if not re.search(r"^    if: startsWith\(github\.ref, 'refs/tags/py-v'\)\s*$", publish, re.M):
        errors.append("publish does not run only on refs/tags/py-v")
    if not re.search(r"^    runs-on: ubuntu-24\.04\s*$", publish, re.M):
        errors.append("publish does not run on ubuntu-24.04")
    if not re.search(r"^    environment:\n      name: pypi\n      url: https://pypi\.org/p/pyrmathbeams\s*$",
                     publish, re.M):
        errors.append("publish environment is not pypi with url https://pypi.org/p/pyrmathbeams")
    if not re.search(r"^    permissions:\n      id-token: write\n      contents: read\s*$", publish, re.M):
        errors.append("publish permissions are not id-token: write and contents: read")

    # id-token: write only in publish.
    for name, block in blocks.items():
        if name != "publish" and "id-token" in block:
            errors.append("job " + name + " must not have id-token")
    if "id-token" in text.split("\njobs:\n", 1)[0]:
        errors.append("id-token must not be set at the top level")

    # Steps of publish: download, version check, file names, PyPI action.
    if "pattern: wheels-*" not in publish or "merge-multiple: true" not in publish \
            or "path: dist" not in publish:
        errors.append("publish does not download the wheels-* artifacts into dist")
    if "GITHUB_REF_NAME#py-v" not in publish or "python/pyproject.toml" not in publish:
        errors.append("publish has no version check of python/pyproject.toml against the tag")
    if "pyrmathbeams-*" not in publish:
        errors.append("publish has no file-name check for dist")
    if not re.search(r"uses: pypa/gh-action-pypi-publish@[0-9a-f]{40} # v\S+\s*\n\s+with:\n\s+packages-dir: dist\s*$",
                     publish, re.M):
        errors.append("publish does not publish dist with pypa/gh-action-pypi-publish")

    # Every uses line is pinned to a full commit with a version comment.
    for line in text.splitlines():
        if re.match(r"^\s*(?:-\s*)?uses\s*:", line) and not USES_PIN.search(line.strip()):
            errors.append("unpinned action: " + line.strip())
    return errors


GOOD = None


def self_test():
    good = WORKFLOW.read_text(encoding="utf-8")
    problems = check(good)
    if problems:
        return ["the current workflow fails its own check: " + "; ".join(problems)]
    cuts = {
        "no publish job": good.split("\n  publish:\n", 1)[0] + "\n",
        "unpinned action": good.replace(
            "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1",
            "actions/checkout@v4", 1),
        "v* tag trigger": good.replace('tags: ["py-v*"]', 'tags: ["v*"]', 1),
        "id-token in a build job": good.replace(
            "    runs-on: ${{ matrix.os }}\n", "    runs-on: ${{ matrix.os }}\n    permissions:\n      id-token: write\n", 1),
        "publish without needs": good.replace("    needs: [wheels]\n", "", 1),
        "wrong environment url": good.replace("https://pypi.org/p/pyrmathbeams", "https://pypi.org/p/other", 1),
        "no version check": good.replace("GITHUB_REF_NAME#py-v", "GITHUB_REF_NAME", 1),
    }
    errors = []
    for label, bad in cuts.items():
        if not check(bad):
            errors.append("the check did not fail on: " + label)
    return errors


def main(argv):
    if argv[1:2] == ["--self-test"]:
        errors = self_test()
    else:
        path = Path(argv[1]) if len(argv) > 1 else WORKFLOW
        errors = check(path.read_text(encoding="utf-8"))
    if errors:
        for error in errors:
            print("gate: ERROR: wheels publish: " + error, file=sys.stderr)
        return 1
    print("wheels publish check: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
