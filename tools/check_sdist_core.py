"""Fail when a Python source package does not hold vendor/generated/num-core.

Usage:
    python3 -I tools/check_sdist_core.py PATH.tar.gz
    python3 -I tools/check_sdist_core.py --self-test
Standard library only. A member path contains the folder when it has the prefix below.
"""

import io
import sys
import tarfile
import tempfile
from pathlib import Path

MARKER = "vendor/generated/num-core/"


def holds_core(names: list[str]) -> bool:
    """Return True when one archive member is inside vendor/generated/num-core."""
    return any(MARKER in name.replace("\\", "/") for name in names)


def member_names(path: Path) -> list[str]:
    """Return the member names of a tar archive."""
    with tarfile.open(path) as archive:
        return [member.name for member in archive.getmembers()]


def check_names(names: list[str]) -> list[str]:
    """Return one error when the folder is absent."""
    if holds_core(names):
        return []
    return ["the source package lacks vendor/generated/num-core"]


def write_tar(path: Path, names: list[str]) -> None:
    """Write a tar.gz whose members are the given names (empty files)."""
    with tarfile.open(path, "w:gz") as archive:
        for name in names:
            data = b"x"
            info = tarfile.TarInfo(name)
            info.size = len(data)
            archive.addfile(info, io.BytesIO(data))


def self_test() -> list[str]:
    """Return problems: a tar without the folder fails, and one with the folder passes."""
    problems = []
    if check_names(["pyrmathbeams-0.2.0/src/lib.rs"]):
        pass
    else:
        problems.append("a package without the folder was accepted")
    if check_names([f"pyrmathbeams-0.2.0/{MARKER}Cargo.toml"]):
        problems.append("a package with the folder was rejected")
    with tempfile.TemporaryDirectory() as directory:
        root = Path(directory)
        missing = root / "missing.tar.gz"
        present = root / "present.tar.gz"
        write_tar(missing, ["pkg/Cargo.toml"])
        write_tar(present, [f"pkg/{MARKER}src/lib.rs"])
        if not check_names(member_names(missing)):
            problems.append("the tar without the folder was accepted")
        if check_names(member_names(present)):
            problems.append("the tar with the folder was rejected")
    return problems


def main(argv: list[str]) -> int:
    """Run the self-test or check one archive. Return the exit code."""
    if argv[1:2] == ["--self-test"]:
        errors = self_test()
    elif len(argv) == 2:
        errors = check_names(member_names(Path(argv[1])))
    else:
        print("usage: check_sdist_core.py PATH.tar.gz | --self-test", file=sys.stderr)
        return 2
    for error in errors:
        print("gate: ERROR: source package: " + error, file=sys.stderr)
    if errors:
        return 1
    print("source package core check: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
