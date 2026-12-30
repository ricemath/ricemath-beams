"""Check that every named bench, test and example of Cargo.toml is in the crate package.

Standard library only (tomllib). The packed paths are the lines that
`cargo package --list --allow-dirty --offline` prints. Run with --self-test to check
that a copy of the include list without "/benches/**" is rejected.
"""

import subprocess
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
FOLDERS = {"bench": "benches", "test": "tests", "example": "examples"}


def target_paths(manifest: dict) -> list[str]:
    """Return the file path of each named [[bench]], [[test]] and [[example]] entry."""
    paths = []
    for section, folder in FOLDERS.items():
        for entry in manifest.get(section, []):
            name = entry.get("name")
            if not name:
                continue
            paths.append(entry.get("path", f"{folder}/{name}.rs"))
    return paths


def packed_by_include(include: list[str], files: list[str]) -> list[str]:
    """Return the files that an include list packs: "/dir/**" is a folder, "/x" a file."""
    packed = []
    for path in files:
        for pattern in include:
            if pattern.startswith("!"):
                continue
            rule = pattern.lstrip("/")
            if rule.endswith("/**") and path.startswith(rule[:-2]):
                packed.append(path)
                break
            if path == rule:
                packed.append(path)
                break
    return packed


def compare(manifest_text: str, packed: list[str]) -> list[str]:
    """Return one error per named target whose file is not in the packed list."""
    manifest = tomllib.loads(manifest_text)
    listed = set(packed)
    return [
        f"manifest names {path} but cargo package does not pack it"
        for path in target_paths(manifest)
        if path not in listed
    ]


def self_test() -> None:
    """Check that the real include list packs the benches, and that a list without them fails."""
    manifest_text = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
    manifest = tomllib.loads(manifest_text)
    include = list(manifest["package"]["include"])
    files = sorted(target_paths(manifest))
    with_benches = packed_by_include(include, files)
    if compare(manifest_text, with_benches):
        message = "check_package_files self-test: real include list fails"
        raise SystemExit(message)
    copy = [item for item in include if item != "/benches/**"]
    if len(copy) == len(include):
        message = "check_package_files self-test: /benches/** not in include list"
        raise SystemExit(message)
    errors = compare(manifest_text, packed_by_include(copy, files))
    if not any("benches/" in error for error in errors):
        message = "check_package_files self-test: list without /benches/** passed"
        raise SystemExit(message)
    print("check_package_files self-test: ok")


def cargo_packed() -> list[str]:
    """Return the paths that cargo package --list prints."""
    result = subprocess.run(
        ["/usr/bin/env", "cargo", "package", "--list", "--allow-dirty", "--offline"],
        capture_output=True, text=True, check=False, cwd=ROOT,
    )
    if result.returncode != 0:
        message = "check_package_files: cargo package --list failed: " + result.stderr.strip()
        raise SystemExit(message)
    return [line.strip() for line in result.stdout.splitlines() if line.strip()]


def main() -> int:
    """Run the self-test, or compare the manifest with the cargo package file list."""
    if "--self-test" in sys.argv[1:]:
        self_test()
        return 0
    manifest_text = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
    errors = compare(manifest_text, cargo_packed())
    for error in errors:
        print("check_package_files: " + error, file=sys.stderr)
    if errors:
        return 1
    print("check_package_files: every bench, test and example of Cargo.toml is packed")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
