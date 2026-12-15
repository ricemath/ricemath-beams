"""Check lint standard v1 without third-party Python dependencies."""

from __future__ import annotations

import argparse
import io
import json
import re
import shutil
import subprocess
import tempfile
import tokenize
import tomllib
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Callable, Iterator

RUST_TABLE = (
    'rust_2018_idioms = { level = "deny", priority = -1 }\n'
    'missing_docs = "deny"\n'
    'missing_debug_implementations = "deny"\n'
    'unreachable_pub = "deny"\n'
    'trivial_casts = "deny"\n'
    'trivial_numeric_casts = "deny"\n'
    'unused_qualifications = "deny"\n'
    'unsafe_op_in_unsafe_fn = "deny"\n'
)
CLIPPY_TABLE = (
    'all = { level = "deny", priority = -1 }\n'
    'pedantic = { level = "deny", priority = -1 }\n'
    'many_single_char_names = "allow"\n'
    'allow_attributes = "deny"\n'
    'allow_attributes_without_reason = "deny"\n'
    'cognitive_complexity = "deny"\n'
    'dbg_macro = "deny"\n'
    'expect_used = "deny"\n'
    'float_cmp_const = "deny"\n'
    'indexing_slicing = "deny"\n'
    'lossy_float_literal = "deny"\n'
    'multiple_unsafe_ops_per_block = "deny"\n'
    'panic = "deny"\n'
    'print_stderr = "deny"\n'
    'print_stdout = "deny"\n'
    'std_instead_of_core = "deny"\n'
    'todo = "deny"\n'
    'undocumented_unsafe_blocks = "deny"\n'
    'unimplemented = "deny"\n'
    'unreachable = "deny"\n'
    'unwrap_used = "deny"\n'
)
CONFIGS = {
    ".cargo/config.toml": ('[env]\nCLIPPY_CONF_DIR = { value = "tools/lint", relative = true }\n'),
    "tools/lint/clippy.toml": (
        "cognitive-complexity-threshold = 20\n"
        "too-many-lines-threshold = 80\n"
        "too-many-arguments-threshold = 8\n"
        "allow-unwrap-in-tests = true\n"
        "allow-expect-in-tests = true\n"
        "allow-panic-in-tests = true\n"
        "allow-indexing-slicing-in-tests = true\n"
        "allow-print-in-tests = true\n"
    ),
    "tools/lint/ruff.toml": (
        "line-length = 100\n"
        "\n"
        "[lint]\n"
        'select = ["ALL"]\n'
        'ignore = ["D203", "D213", "COM812", "ISC001", "N802", "N803", "N806", "PLR2004"'
        ', "CPY001", "INP001", "S101", "T201"]\n'
    ),
    "tools/lint/tsconfig.lint.json": (
        '{"compilerOptions":{"strict":true,"allowJs":true,"checkJs":true,"noEmit":true'
        ',"noUnusedLocals":true,"noUnusedParameters":true,"noImplicitReturns":true'
        ',"noFallthroughCasesInSwitch":true,"exactOptionalPropertyTypes":true'
        ',"noImplicitOverride":true,"target":"es2022","lib":["es2022","dom"]'
        ',"module":"nodenext","moduleResolution":"nodenext","types":[]},\n'
        '"include":["../../wasm/js/*.js","../../wasm/js/*.d.ts"]}\n'
    ),
    "tools/lint/clang-tidy.yaml": (
        "Checks: '-*,bugprone-*,cert-*,clang-analyzer-*,performance-*,portability-*"
        ",readability-*,-bugprone-easily-swappable-parameters,-readability-identifier-length"
        ",-readability-magic-numbers,-readability-math-missing-parentheses"
        ",-readability-uppercase-literal-suffix,-cert-err33-c"
        ",-clang-analyzer-security.insecureAPI.DeprecatedOrUnsafeBufferHandling'\n"
        "WarningsAsErrors: '*'\n"
        "HeaderFilterRegex: 'capi/'\n"
        "CheckOptions:\n"
        "  readability-function-cognitive-complexity.Threshold: 20\n"
        "  readability-function-size.LineThreshold: 80\n"
    ),
}
ROOT = Path(__file__).resolve().parents[2]
SKIP = {"target", ".git", "node_modules", ".codegraph", ".aws", ".codex", ".agents"}
EXPECT = re.compile(r"\bexpect\s*\((.*?)\)", re.DOTALL)
ATTRIBUTE = re.compile(r"#!?\s*\[(.*?)]", re.DOTALL)
MARKER = re.compile(r"\b(?:NOLINTNEXTLINE|NOLINT)\b|cppcheck-suppress|//\s*nolint:")


def files(root: Path) -> Iterator[Path]:
    """Walk source files without build or vendor directories."""
    for child in sorted(root.iterdir()):
        if child.is_symlink() or child.name in SKIP:
            continue
        if child.is_dir():
            yield from files(child)
        elif child.is_file():
            yield child


def normalized(text: str) -> list[str]:
    """Ignore blank lines and full-line comments in fixed policy texts."""
    return [
        line.strip()
        for line in text.splitlines()
        if line.strip() and not line.lstrip().startswith("#")
    ]


def rust_exceptions(text: str, fault: Callable[[str | Path, str], None], rel: str) -> int:
    """Check attributes, including cfg_attr, and count expected lint names."""
    count = 0
    for attribute in ATTRIBUTE.findall(text):
        if re.search(r"\ballow\s*\(", attribute):
            fault(rel, "allow attribute is forbidden")
        for body in EXPECT.findall(attribute):
            names, _, reason = body.partition("reason")
            if not re.match(r'\s*=\s*"', reason):
                fault(rel, "expect attribute needs a quoted reason")
            count += len([name for name in names.split(",") if name.strip()])
    return count


UNSAFE_LINES = (
    '#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]',
    '#![cfg_attr(feature = "simd", deny(unsafe_code))]',
)
UNSAFE_MOD = re.compile(
    r'#\[cfg\(feature = "simd"\)\]\s*#\[cfg_attr\([^\]]*?expect\(unsafe_code,[^\]]*\]\s*mod simd;'
)


def check_unsafe_policy(root: Path, fault: Callable[[str | Path, str], None]) -> None:
    """Require the two unsafe_code lines and one expect on `mod simd;` in src/lib.rs."""
    text = (root / "src/lib.rs").read_text(encoding="utf-8")
    lines = [line.strip() for line in text.splitlines()]
    for wanted in UNSAFE_LINES:
        if wanted not in lines:
            fault("src/lib.rs", f"missing {wanted}")
    if "#![deny(unsafe_code)]" in lines:
        fault("src/lib.rs", "unconditional deny(unsafe_code) is forbidden")
    if len(UNSAFE_MOD.findall(text)) != 1:
        fault("src/lib.rs", "need one unsafe_code expect on mod simd; after cfg(feature)")
    total = 0
    for path in (root / "src").rglob("*.rs"):
        total += len(re.findall(r"expect\(\s*unsafe_code\b", path.read_text(encoding="utf-8")))
    if total != 1:
        fault("src", f"need exactly one unsafe_code expect, found {total}")


def check_baseline(root: Path, counts: dict, fault: Callable[[str | Path, str], None]) -> None:
    """Require exact per-file exception counts, with no duplicate paths."""
    rel = "tools/lint/baseline.txt"
    baseline = {}
    for line in (root / rel).read_text(encoding="utf-8").splitlines():
        if not line.strip() or line.lstrip().startswith("#"):
            continue
        try:
            name, number = line.split()
            number = int(number)
        except ValueError:
            fault(rel, f"invalid baseline line: {line}")
            continue
        if name in baseline or number <= 0:
            fault(rel, f"invalid baseline line: {line}")
        else:
            baseline[name] = number
    if baseline != counts:
        for name in sorted(baseline.keys() | counts.keys()):
            if baseline.get(name, 0) != counts.get(name, 0):
                fault(name, f"exceptions {counts.get(name, 0)}, baseline {baseline.get(name, 0)}")


def check_ruff(root: Path, fault: Callable[[str | Path, str], None]) -> None:
    """Require the Ruff baseline to describe exactly the current findings."""
    rel = "tools/lint/ruff-baseline.toml"
    data = tomllib.loads((root / rel).read_text(encoding="utf-8"))
    lint = data.get("lint", {})
    ignores = lint.get("extend-per-file-ignores", {})
    if (
        set(data) != {"extend", "lint"}
        or data["extend"] != "ruff.toml"
        or set(lint) != {"extend-per-file-ignores"}
        or not isinstance(ignores, dict)
    ):
        fault(rel, "expected only extend and lint.extend-per-file-ignores")
        return
    pairs = set()
    for name, codes in ignores.items():
        if not isinstance(codes, list) or not all(isinstance(code, str) for code in codes):
            fault(rel, f"invalid codes for {name}")
            continue
        relpath = name
        pairs.update((relpath, code) for code in codes)
        if len(set(codes)) != len(codes):
            fault(rel, f"duplicate codes for {name}")
    if not shutil.which("ruff"):
        return
    result = subprocess.run(
        args=[
            "/usr/bin/env",
            "ruff",
            "check",
            "--config",
            "tools/lint/ruff.toml",
            "--output-format",
            "json",
            "--no-respect-gitignore",
            "--config",
            "include = ['*.py']",
            "--config",
            (
                "exclude = ['target', '.git', 'node_modules', '.codegraph', "
                "'.aws', '.codex', '.agents']"
            ),
            "tools",
            "tests",
        ],
        cwd=root,
        capture_output=True,
        text=True,
        check=False,
    )
    if result.returncode not in (0, 1):
        message = f"ruff failed: {result.stderr.strip()}"
        raise ValueError(message)
    actual = {
        (Path(item["filename"]).relative_to(root).as_posix(), item["code"])
        for item in json.loads(result.stdout)
    }
    if pairs != actual:
        fault(rel, "file/code pairs differ from strict Ruff findings")


def source_counts(root: Path, fault: Callable[[str | Path, str], None]) -> dict[str, int]:
    """Check source suppressions and count exceptions for each file."""
    counts = {}
    for path in files(root):
        rel = path.relative_to(root).as_posix()
        if path.suffix not in {
            ".rs",
            ".py",
            ".c",
            ".h",
            ".cpp",
            ".hpp",
            ".js",
            ".mjs",
            ".ts",
            ".go",
            ".sh",
        }:
            continue
        text = path.read_text(encoding="utf-8")
        count = rust_exceptions(text, fault, rel) if path.suffix == ".rs" else 0
        # Only source comments carry suppression markers; Python strings documenting
        # these markers (including this checker) are not suppressions.
        if path.suffix == ".py":
            comments = (
                token.string
                for token in tokenize.generate_tokens(io.StringIO(text).readline)
                if token.type == tokenize.COMMENT
            )
            count += sum(len(MARKER.findall(comment)) for comment in comments)
        else:
            count += len(MARKER.findall(text))
        if path.suffix == ".py" and re.search(r"#\s*noqa\b", text):
            fault(rel, "noqa comment is forbidden")
        if count:
            counts[rel] = count
    return counts


def check_workspace(root: Path, fault: Callable[[str | Path, str], None]) -> None:
    """Require each resolved workspace member to inherit the lint tables."""
    # Cargo metadata resolves workspace membership, including globs and exclusions.
    metadata = subprocess.run(
        args=[
            "/usr/bin/env",
            "cargo",
            "metadata",
            "--offline",
            "--locked",
            "--no-deps",
            "--format-version",
            "1",
        ],
        cwd=root,
        capture_output=True,
        text=True,
        check=False,
    )
    if metadata.returncode:
        fault("Cargo.toml", "cannot resolve workspace metadata")
    else:
        data = json.loads(metadata.stdout)
        members = set(data["workspace_members"])
        for package in data["packages"]:
            if package["id"] in members:
                manifest = Path(package["manifest_path"])
                lints = tomllib.loads(manifest.read_text(encoding="utf-8")).get("lints")
                if lints != {"workspace": True}:
                    fault(manifest.relative_to(root), "expected [lints] workspace = true")


def check(root: Path, *, quiet: bool = False) -> bool:
    """Validate tables, fixed configurations, attributes, and both baselines."""
    faults = []

    def fault(path: str | Path, message: str) -> None:
        faults.append(f"check_lints: {path}: {message}")

    counts = {}
    try:
        cargo = tomllib.loads((root / "Cargo.toml").read_text(encoding="utf-8"))
        expected = tomllib.loads("[rust]\n" + RUST_TABLE + "\n[clippy]\n" + CLIPPY_TABLE)
        if cargo.get("workspace", {}).get("lints") != expected:
            fault("Cargo.toml", "workspace lint tables differ from standard v1")
        for rel, wanted in CONFIGS.items():
            actual = (root / rel).read_text(encoding="utf-8")
            equal = (
                json.loads(actual) == json.loads(wanted)
                if rel.endswith(".json")
                else normalized(actual) == normalized(wanted)
            )
            if not equal:
                fault(rel, "configuration differs from standard v1")
        check_unsafe_policy(root, fault)
        check_workspace(root, fault)
        counts = source_counts(root, fault)
        check_baseline(root, counts, fault)
        check_ruff(root, fault)
    except (OSError, ValueError, TypeError, KeyError) as error:
        fault("policy", str(error))
    if not quiet:
        for message in faults:
            print(message)
        if not faults:
            print(f"lint standard v1: ok, {sum(counts.values())} baseline exceptions")
    return not faults


def self_test(root: Path) -> bool:
    """Given a valid copy, reject each independent policy mutation."""
    with tempfile.TemporaryDirectory(prefix="beams-lints-") as directory:
        copy = Path(directory) / "repo"
        shutil.copytree(
            root, copy, ignore=shutil.ignore_patterns(*SKIP, ".ruff_cache", "__pycache__")
        )
        if not check(copy, quiet=True):
            print("check_lints: self-test: clean copy failed")
            return False
        mutations = [
            ("src/lib.rs", lambda text: text + "\n#[allow(dead_code)]\nfn lint_probe() {}\n"),
            (
                "Cargo.toml",
                lambda text: text.replace(
                    'pedantic = { level = "deny", priority = -1 }', 'pedantic = "warn"'
                ),
            ),
            (
                "src/lib.rs",
                lambda text: (
                    text + '\n#[expect(clippy::unwrap_used, reason = "x")]\nfn lint_probe() {}\n'
                ),
            ),
            (
                "src/lib.rs",
                lambda text: text + "\n#[cfg_attr(any(), allow(dead_code))]\nfn lint_probe() {}\n",
            ),
            (
                "src/lib.rs",
                lambda text: text + "\n#[expect(dead_code)]\nfn lint_probe() {}\n",
            ),
            ("tools/lint/clippy.toml", lambda text: text.replace("= 20", "= 21")),
            ("tools/lint/baseline.txt", lambda text: text + "src/lib.rs 1\n"),
            ("tools/lint/ruff-baseline.toml", lambda text: text + '\n"extra.py" = ["E501"]\n'),
            (
                "src/float.rs",
                lambda text: text + '\n#[expect(unsafe_code, reason = "x")]\nfn probe() {}\n',
            ),
            (
                "src/lib.rs",
                lambda text: text.replace(
                    '#![cfg_attr(feature = "simd", deny(unsafe_code))]', "#![deny(unsafe_code)]"
                ),
            ),
            (
                "src/lib.rs",
                lambda text: text.replace(
                    '#[cfg(feature = "simd")]\n#[cfg_attr(any', "#[cfg_attr(any"
                ),
            ),
            (
                "src/lib.rs",
                lambda text: text.replace(UNSAFE_LINES[1] + "\n", ""),
            ),
            ("src/lib.rs", lambda text: text + "\n// NOLINTNEXTLINE\n"),
            ("src/lib.rs", lambda text: text + "\n// NOLINT\n"),
            ("src/lib.rs", lambda text: text + "\n// cppcheck-suppress example\n"),
            ("src/lib.rs", lambda text: text + "\n//nolint:example\n"),
        ]
        for rel, mutate in mutations:
            path = copy / rel
            original = path.read_text(encoding="utf-8")
            path.write_text(mutate(original), encoding="utf-8")
            rejected = not check(copy, quiet=True)
            path.write_text(original, encoding="utf-8")
            if not rejected:
                print(f"check_lints: self-test: accepted mutation in {rel}")
                return False
    print(f"check_lints: self-test: ok (clean copy and {len(mutations)} rejected mutations)")
    return True


def main() -> int:
    """Run policy checks and, when requested, mutation tests."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if not check(ROOT):
        return 1
    return int(args.self_test and not self_test(ROOT))


if __name__ == "__main__":
    raise SystemExit(main())
