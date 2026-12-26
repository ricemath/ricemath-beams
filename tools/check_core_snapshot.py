#!/usr/bin/env python3
"""Check the checked copy of the shared number crate against its SNAPSHOT file.

Usage: python3 -I tools/check_core_snapshot.py [folder]
       python3 -I tools/check_core_snapshot.py --self-test

The folder defaults to vendor/generated/num-core. Each `file <sha256> <path>` line of SNAPSHOT
names one file. The check refuses a missing file, an extra file, a changed file and a linked file
(a symbolic link, or a path that leaves the folder). Offline; Python standard library only.
"""

import hashlib
import os
import shutil
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DEFAULT = ROOT / "vendor" / "generated" / "num-core"


def sha256_of(path):
    digest = hashlib.sha256()
    with open(path, "rb") as handle:
        for block in iter(lambda: handle.read(1 << 16), b""):
            digest.update(block)
    return digest.hexdigest()


def check(folder):
    """Return a list of problem texts; an empty list means the folder matches SNAPSHOT."""
    folder = Path(folder)
    snapshot = folder / "SNAPSHOT"
    if snapshot.is_symlink() or not snapshot.is_file():
        return [f"{snapshot}: SNAPSHOT is missing or linked"]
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
    base = os.path.realpath(folder)
    for name, want in sorted(listed.items()):
        path = folder / name
        if os.path.islink(path) or os.path.commonpath([base, os.path.realpath(path)]) != base:
            problems.append(f"{name}: linked file")
        elif not path.is_file():
            problems.append(f"{name}: missing file")
        elif sha256_of(path) != want:
            problems.append(f"{name}: changed file")
    for current, directories, files in os.walk(folder):
        for entry in directories + files:
            path = Path(current) / entry
            name = path.relative_to(folder).as_posix()
            if os.path.islink(path) and name not in listed:
                problems.append(f"{name}: linked file")
            elif path.is_file() and name not in listed and name != "SNAPSHOT":
                problems.append(f"{name}: extra file")
    return problems


def self_test():
    scratch = ROOT / "target" / "check_core_snapshot_selftest"
    if scratch.exists():
        shutil.rmtree(scratch)
    scratch.mkdir(parents=True)
    try:
        failures = []

        def fresh(label):
            copy = scratch / label
            shutil.copytree(DEFAULT, copy)
            return copy

        def expect(label, mutate, text):
            copy = fresh(label)
            mutate(copy)
            problems = check(copy)
            if not any(text in problem for problem in problems):
                failures.append(f"{label}: expected `{text}`, got {problems}")

        clean = fresh("clean")
        if check(clean):
            failures.append(f"clean copy gives problems: {check(clean)}")

        def change(copy):
            with open(copy / "src" / "measured.rs", "ab") as handle:
                handle.write(b"\n")

        def remove(copy):
            (copy / "src" / "rules.rs").unlink()

        def add(copy):
            (copy / "src" / "extra.rs").write_text("// extra\n", encoding="utf-8")

        def link(copy):
            target = copy / "src" / "lib.rs"
            target.unlink()
            target.symlink_to(copy / "src" / "rules.rs")

        expect("changed", change, "src/measured.rs: changed file")
        expect("missing", remove, "src/rules.rs: missing file")
        expect("extra", add, "src/extra.rs: extra file")
        expect("linked", link, "src/lib.rs: linked file")
        if failures:
            for failure in failures:
                print(f"check_core_snapshot self-test: {failure}", file=sys.stderr)
            return 1
        print("check_core_snapshot self-test: ok")
        return 0
    finally:
        shutil.rmtree(scratch, ignore_errors=True)


def main(argv):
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
