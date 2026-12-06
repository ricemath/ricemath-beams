"""Gate check of spec/*.yaml (standard library only): python3 -I tools/check_specs.py.

Each spec names an existing function module declared in src/lib.rs, has the keys below, a
`read:` value for each citation (and a `via:` line for each `read: via`), the routes O, S and
P (X where the spec has it), each with a test file, and a fixture name that has rows in
tests/fixtures/beams.tsv. The spec field `item` is the start of the Rust item that the spec
describes (for example `pub struct SimplePoint<` or `pub fn influence_moment<`). A spec has
status `implemented` exactly when its item is in the code of its module (comment lines do not
count), and then its test files exist. Each public item at the start of a line of a function
module (`pub fn`, `pub struct`, `pub enum`, `pub trait`) has a spec.
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
MODULES = [
    "simple",
    "simple_distributed",
    "simple_moments",
    "cantilever",
    "cantilever_couple",
    "cantilever_distributed",
    "fixed",
    "propped",
    "overhang",
    "superposition",
    "influence",
    "moving",
    "continuous",
    "search",
]
KEYS = [
    "name",
    "module",
    "status",
    "row",
    "item",
    "signature",
    "summary",
    "case",
    "args",
    "fixture",
    "formula",
    "rules",
    "extremes",
    "k_min",
    "citations",
    "validation",
    "types",
]
READ = {"direct", "via", "none"}
ITEM = re.compile(r"^pub (?:fn|struct|enum|trait) (\w+)")


def code_of(path: pathlib.Path) -> str:
    """Return the lines of a Rust file that are not comment lines."""
    lines = path.read_text(encoding="utf-8").splitlines()
    return "\n".join(ln for ln in lines if not ln.lstrip().startswith("//"))


def module_code(errors: list[str]) -> tuple[dict[str, str], dict[tuple[str, str], bool]]:
    """Read declared modules and collect their public items."""
    lib = (ROOT / "src" / "lib.rs").read_text(encoding="utf-8")
    code, declared = {}, {}
    for mod in MODULES:
        path = ROOT / "src" / f"{mod}.rs"
        if not path.is_file() or f"pub mod {mod};" not in lib:
            errors.append(f"module {mod}: src/{mod}.rs missing or not declared in src/lib.rs")
            continue
        code[mod] = code_of(path)
        for line in code[mod].splitlines():
            m = ITEM.match(line)
            if m:
                declared[(mod, m.group(1))] = False
    return code, declared


def check_content(
    top: dict[str, str],
    text: str,
    where: pathlib.Path,
    fixture_names: set[str],
    errors: list[str],
) -> list[str]:
    """Check item syntax, fixture membership, citations, and validation routes."""
    item = top["item"].strip('"')
    if not re.match(r"pub (fn|struct|enum|trait) \w+[<(]$", item):
        errors.append(
            f"{where}: item must be the start of a public item, for example 'pub fn name<'"
        )
    if top["fixture"] not in fixture_names:
        errors.append(f"{where}: fixture {top['fixture']} has no rows in tests/fixtures/beams.tsv")
    reads = re.findall(r"^\s+read:\s*(\S+)", text, re.MULTILINE)
    if not reads or any(r not in READ for r in reads):
        errors.append(f"{where}: each citation needs read: direct, via or none")
    if len(re.findall(r"^\s+read:\s*via\b", text, re.MULTILINE)) != len(
        re.findall(r"^\s+via:", text, re.MULTILINE)
    ):
        errors.append(f"{where}: each citation with read: via needs a via: line")
    routes = re.findall(r"^\s+- route:\s*(\S+)", text, re.MULTILINE)
    tests = re.findall(r"^\s+test:\s*(\S+)", text, re.MULTILINE)
    if (
        sorted(set(routes) - {"X"}) != ["O", "P", "S"]
        or len(routes) != len(set(routes))
        or len(tests) != len(routes)
    ):
        errors.append(
            f"{where}: needs the routes O, S and P (and X at most once), each with a test"
        )
    return tests


def check_status(
    top: dict[str, str],
    code: str,
    declared: dict[tuple[str, str], bool],
    tests: list[str],
    *,
    where: pathlib.Path,
    errors: list[str],
) -> int:
    """Check implementation status and test paths, and mark the declared item."""
    item, mod, status = top["item"].strip('"'), top["module"], top["status"]
    exists = item in code
    m = ITEM.match(item)
    if m and (mod, m.group(1)) in declared:
        declared[(mod, m.group(1))] = True
    if status not in ("planned", "implemented"):
        errors.append(f"{where}: status must be planned or implemented")
    elif exists != (status == "implemented"):
        errors.append(
            f"{where}: status {status}, but the item '{item}' in src/{mod}.rs exists: {exists}"
        )
    elif status == "implemented":
        errors += [f"{where}: test file {t} missing" for t in tests if not (ROOT / t).is_file()]
        return 1
    return 0


def main() -> None:
    """Report inconsistent specs and exit with a failure if any exist."""
    errors = []
    fixture = (ROOT / "tests" / "fixtures" / "beams.tsv").read_text(encoding="utf-8")
    fixture_names = {
        line.split("\t", 1)[0] for line in fixture.splitlines() if not line.startswith("#")
    }
    code, declared = module_code(errors)
    seen, implemented = set(), 0
    for spec in sorted((ROOT / "spec").glob("*.yaml")):
        text = spec.read_text(encoding="utf-8")
        top = dict(re.findall(r"^(\w+):\s*(.*)$", text, re.MULTILINE))
        where = spec.relative_to(ROOT)
        missing = [k for k in KEYS if k not in top]
        if missing:
            errors.append(f"{where}: missing keys {missing}")
            continue
        name, mod = top["name"], top["module"]
        seen.add(name)
        if spec.stem != name:
            errors.append(f"{where}: file name differs from name {name}")
        if mod not in code:
            errors.append(f"{where}: module {mod} is not a function module")
            continue
        tests = check_content(top, text, where, fixture_names, errors)
        implemented += check_status(top, code[mod], declared, tests, where=where, errors=errors)
    errors += [
        f"src/{mod}.rs: the public item {n} has no spec"
        for (mod, n), ok in declared.items()
        if not ok
    ]
    for e in errors:
        print(f"check_specs: {e}", file=sys.stderr)
    if errors:
        sys.exit(1)
    print(f"check_specs: {len(seen)} specs, {implemented} implemented, all consistent")


if __name__ == "__main__":
    main()
