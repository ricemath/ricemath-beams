"""Check the checked copy of the shared number crate against its SNAPSHOT file.

Usage: python3 -I tools/check_core_snapshot.py [folder]
       python3 -I tools/check_core_snapshot.py --self-test

The folder defaults to vendor/generated/num-core. Each `file <sha256> <path>` line of SNAPSHOT
names one file. The check refuses a missing file, an extra file, a changed file and a linked file
(a symbolic link, or a path that leaves the folder). Offline; Python standard library only.
"""

from __future__ import annotations

import hashlib
import os
import shutil
import sys
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Callable

ROOT = Path(__file__).resolve().parent.parent
DEFAULT = ROOT / "vendor" / "generated" / "num-core"


def sha256_of(path: Path) -> str:
    """Return the SHA-256 digest of a file read in bounded blocks."""
    digest = hashlib.sha256()
    with path.open("rb") as handle:
        for block in iter(lambda: handle.read(1 << 16), b""):
            digest.update(block)
    return digest.hexdigest()


def parse_snapshot(snapshot: Path) -> tuple[dict[str, str], list[str]]:
    """Return (listed, problems) from the SNAPSHOT file."""
    problems = []
    listed = {}
    for number, line in enumerate(snapshot.read_text(encoding="utf-8").splitlines(), 1):
        parts = line.split(" ", 2)
        if parts[0] != "file":
            continue
        if len(parts) != 3 or len(parts[1]) != 64:
            problems.append(f"SNAPSHOT line {number}: not `file <sha256> <path>`")
            continue
        listed[parts[2]] = parts[1]
    if not listed:
        problems.append("SNAPSHOT lists no file")
    return listed, problems


def file_problem(folder: Path, base: str, name: str, want: str) -> str | None:
    """Return the problem text of one listed file, or None."""
    path = folder / name
    if path.is_symlink() or os.path.commonpath([base, os.path.realpath(path)]) != base:
        return f"{name}: linked file"
    if not path.is_file():
        return f"{name}: missing file"
    if sha256_of(path) != want:
        return f"{name}: changed file"
    return None


def extra_problem(path: Path, name: str, listed: dict[str, str]) -> str | None:
    """Return the problem text of one unlisted entry, or None."""
    if name in listed:
        return None
    if path.is_symlink():
        return f"{name}: linked file"
    if path.is_file() and name != "SNAPSHOT":
        return f"{name}: extra file"
    return None


def check(folder: str | Path) -> list[str]:
    """Return a list of problem texts; an empty list means the folder matches SNAPSHOT."""
    folder = Path(folder)
    snapshot = folder / "SNAPSHOT"
    if snapshot.is_symlink() or not snapshot.is_file():
        return [f"{snapshot}: SNAPSHOT is missing or linked"]
    listed, problems = parse_snapshot(snapshot)
    base = os.path.realpath(folder)
    found = [file_problem(folder, base, n, w) for n, w in sorted(listed.items())]
    for current, directories, files in os.walk(folder):
        for entry in directories + files:
            path = Path(current) / entry
            found.append(extra_problem(path, path.relative_to(folder).as_posix(), listed))
    return problems + [text for text in found if text]


def change(copy: Path) -> None:
    """Append a byte to a listed file for the changed-file case."""
    with (copy / "src" / "measured.rs").open("ab") as handle:
        handle.write(b"\n")


def remove(copy: Path) -> None:
    """Delete a listed file for the missing-file case."""
    (copy / "src" / "rules.rs").unlink()


def add(copy: Path) -> None:
    """Create an unlisted file for the extra-file case."""
    (copy / "src" / "extra.rs").write_text("// extra\n", encoding="utf-8")


def link(copy: Path) -> None:
    """Replace a listed file with a symlink for the linked-file case."""
    target = copy / "src" / "lib.rs"
    target.unlink()
    target.symlink_to(copy / "src" / "rules.rs")


CASES = [
    ("changed", change, "src/measured.rs: changed file"),
    ("missing", remove, "src/rules.rs: missing file"),
    ("extra", add, "src/extra.rs: extra file"),
    ("linked", link, "src/lib.rs: linked file"),
]


def run_case(
    scratch: Path, label: str, mutate: Callable[[Path], None] | None, text: str
) -> str | None:
    """Return a failure text, or None when the mutated copy gives the expected problem."""
    copy = scratch / label
    shutil.copytree(DEFAULT, copy)
    if mutate:
        mutate(copy)
    problems = check(copy)
    if mutate is None:
        return f"clean copy gives problems: {problems}" if problems else None
    if not any(text in problem for problem in problems):
        return f"{label}: expected `{text}`, got {problems}"
    return None


def self_test() -> int:
    """Check clean, changed, missing, extra and linked copies of the snapshot."""
    scratch = ROOT / "target" / "check_core_snapshot_selftest"
    if scratch.exists():
        shutil.rmtree(scratch)
    scratch.mkdir(parents=True)
    try:
        results = [run_case(scratch, "clean", None, "")]
        results += [run_case(scratch, *case) for case in CASES]
        failures = [text for text in results if text]
        if failures:
            for failure in failures:
                print(f"check_core_snapshot self-test: {failure}", file=sys.stderr)
            return 1
        print("check_core_snapshot self-test: ok")
        return 0
    finally:
        shutil.rmtree(scratch, ignore_errors=True)


def main(argv: list[str]) -> int:
    """Run the requested check and return its exit status."""
    if argv == ["--self-test"]:
        return self_test()
    if len(argv) > 1:
        print("usage: check_core_snapshot.py [folder | --self-test]", file=sys.stderr)
        return 2
    folder = Path(argv[0]) if argv else DEFAULT
    problems = check(folder)
    for problem in problems:
        print(f"check_core_snapshot: {problem}", file=sys.stderr)
    if problems:
        return 1
    print(f"check_core_snapshot: {folder} matches SNAPSHOT")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
