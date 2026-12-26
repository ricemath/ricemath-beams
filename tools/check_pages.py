"""Check the user pages of ricemath-beams (standard library only).

docs/pages/functions.md holds the plain words of every public function. Each page that has the
line `<!-- user-page -->` must have the Languages line, the footer and `## Release notes`, must
hold no banned text outside a last `## Technical notes` section, and must copy the plain words.
Run `python3 tools/check_pages.py --self-test` for the self-test.
"""

import re
import sys
from pathlib import Path

BASE = "https://github.com/ricemath/ricemath-beams/blob/main/"
UC = "docs/pages/under-construction.md#"
LANGS = [
    ("Rust", "README.md"),
    ("Go", "go/README.md"),
    ("Python", "python/README.md"),
    ("JavaScript and TypeScript", "wasm/js/README.md"),
    ("C", "docs/c-api.md"),
    ("R", "r/README.md"),
    ("Perl", "docs/perl.md"),
    ("Java", "java/README.md"),
    ("Ada", "docs/ada.md"),
    ("Kotlin", "kotlin/README.md"),
    ("Fortran", "fortran/README.md"),
    ("MATLAB and Octave", "docs/matlab.md"),
    ("C# and .NET", "csharp/README.md"),
    ("Excel", "docs/excel.md"),
    ("PHP", "php/README.md"),
    ("Swift", "swift/README.md"),
    ("Visual Basic", "vb/README.md"),
    ("COBOL", "cobol/README.md"),
]
LANGUAGES = "**Languages:** " + " | ".join(f"[{n}]({BASE}{p})" for n, p in LANGS)
FOOTER = (
    "---\n"
    "**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, "
    "who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the "
    f"[MIT licence]({BASE}LICENSE-MIT) or the "
    f"[Apache Licence 2.0]({BASE}LICENSE-APACHE), at your option.\n\n"
    "<!-- user-page -->"
)
MARK = "<!-- user-page -->"
BANNED = re.split(
    r"\|",
    "factory-progress|dev-0|PLAN.md|mutants|lint standard|fixture|route O|route X|"
    "not yet published|names no overlap",
)
TECH = "## Technical notes"
NOT_IN = re.compile(r"^Not in this language:\s*(.+)$", re.MULTILINE)
HEADER = re.compile(
    r"^#{3,4} +`?([A-Za-z0-9_]+)`?.*?$(.*?)(?=^#{1,4} |\Z)", re.MULTILINE | re.DOTALL
)
PLAIN = re.compile(r"\*\*In plain words:\*\*[ \t]*(.+?)(?:\n\s*\n|\Z)", re.DOTALL)
TYPE_MODULES = {"float", "input", "types"}
PAGES = [
    "README.md",
    "python/README.md",
    "java/README.md",
    "kotlin/README.md",
    "php/README.md",
    "swift/README.md",
    "vb/README.md",
    "csharp/README.md",
    "wasm/js/README.md",
    "go/README.md",
    "r/README.md",
    "fortran/README.md",
    "cobol/README.md",
    "docs/*.md",
    "docs/pages/*.md",
]
REQUIRED = ["docs/pages/functions.md", "python/README.md", "r/README.md"]
SOURCE_PAGES = {"docs/pages/functions.md", "docs/pages/under-construction.md"}


def norm(name: str) -> str:
    """Compare names without case and without underscores."""
    return re.sub(r"[^a-z0-9]", "", name.lower())


def root_functions(lib: str) -> list[str]:
    """Return the names that src/lib.rs re-exports from a function module."""
    names: list[str] = []
    for module, group in re.findall(r"pub use (\w+)::(\{[^}]*\}|\w+);", lib):
        if module not in TYPE_MODULES:
            names += re.findall(r"\w+", group)
    return names


def sections(text: str) -> dict[str, str | None]:
    """Map each `###` header name to its plain-words paragraph (None when absent)."""
    out: dict[str, str | None] = {}
    for m in HEADER.finditer(text):
        p = PLAIN.search(m.group(2))
        out[m.group(1)] = p.group(0).strip() if p else None
    return out


def check_functions(text: str, names: list[str]) -> list[str]:
    """Check that each name has a header and a plain-words paragraph."""
    found = sections(text)
    faults = []
    for n in names:
        if n not in found:
            faults.append(f"no ### header for function {n}")
        elif not found[n]:
            faults.append(f"function {n} has no In plain words paragraph")
    return faults


def check_layout(text: str, *, is_source: bool) -> list[str]:
    """Check the Languages line, footer, release notes and banned text of one page."""
    faults = []
    if LANGUAGES not in text:
        faults.append("the Languages line is missing or changed")
    if FOOTER not in text:
        faults.append("the footer is missing or changed")
    if not is_source and "## Release notes" not in text:
        faults.append("## Release notes is missing")
    body = text
    if TECH in text and "\n## " not in text.split(TECH, 1)[1]:
        body = text.split(TECH, 1)[0]
    faults += [f"banned text: {b}" for b in BANNED if b in body]
    return faults


def check_copies(text: str, source: str, funcs: list[str]) -> list[str]:
    """Check that the page copies the plain words of each function that it documents."""
    ref = sections(source)
    mine = {norm(k): v for k, v in sections(text).items()}
    left_out: set[str] = set()
    for line in NOT_IN.findall(text):
        left_out |= {norm(x) for x in re.split(r"[,\s]+", line.replace("`", "")) if x}
    faults = []
    for f in funcs:
        key = next((k for k in (norm(f), "new" + norm(f)) if k in mine), None)
        if key is None and norm(f) not in left_out:
            faults.append(f"function {f} is neither documented nor named in a Not in this language")
        elif key is not None and mine[key] != ref.get(f):
            faults.append(f"function {f}: the In plain words paragraph differs from functions.md")
    return faults


def check_page(text: str, source: str, funcs: list[str], *, is_source: bool = False) -> list[str]:
    """Return the faults of one user page."""
    faults = check_layout(text, is_source=is_source)
    if not is_source:
        faults += check_copies(text, source, funcs)
    return faults


def run(root: Path) -> int:
    """Check functions.md and every user page under root. Return the exit code."""
    src = (root / "docs/pages/functions.md").read_text()
    names = root_functions((root / "src/lib.rs").read_text())
    faults = [("docs/pages/functions.md", f) for f in check_functions(src, names)]
    funcs = list(sections(src))
    seen: set[str] = set()
    for pattern in PAGES:
        for path in sorted(root.glob(pattern)):
            rel = path.relative_to(root).as_posix()
            text = path.read_text()
            if rel in seen or MARK not in text.splitlines():
                continue
            seen.add(rel)
            faults += [
                (rel, f) for f in check_page(text, src, funcs, is_source=rel in SOURCE_PAGES)
            ]
    faults += [(r, "the user-page line is missing") for r in REQUIRED if r not in seen]
    for rel, f in faults:
        print(f"check_pages: {rel}: {f}")
    return 1 if faults else 0


def self_test() -> int:
    """Run each fault case on small pages. Return the number of failed cases."""
    para = "**In plain words:** It tells you a thing."
    src = f"# t\n\n### rafter_length\n\n{para}\n\n**Inputs:** x\n\n### other\n\n{para} Other.\n"
    notin = "Not in this language: other"
    tail = f"{notin}\n\n## Release notes\n\n{FOOTER}\n"
    good = f"# t\n\n{LANGUAGES}\n\n### RafterLength\n\n{para}\n\n{tail}"
    funcs = list(sections(src))
    cases = [
        ("good page", good, ""),
        ("Go New prefix", good.replace("### Rafter", "### NewRafter"), ""),
        ("missing section", good.replace("### RafterLength", "### Nothing"), "neither"),
        ("changed words", good.replace("a thing", "a stuff"), "differs"),
        ("missing footer", good.replace(FOOTER, ""), "footer"),
        ("missing languages", good.replace(LANGUAGES, ""), "Languages"),
        ("missing release notes", good.replace("## Release notes", "## Other"), "Release notes"),
        ("banned text", good + "\nSee PLAN.md\n", "banned text: PLAN.md"),
        ("banned in technical notes", good + f"\n{TECH}\n\nSee PLAN.md\n", ""),
        ("not named", good.replace(notin, "x"), "other"),
        ("backtick snake header", good.replace("### RafterLength", "### `rafter_length`"), ""),
        (
            "not named, section only for one",
            good.replace(notin, "Not in this language: nothing"),
            "other",
        ),
    ]
    bad = 0
    for label, text, want in cases:
        got = check_page(text, src, funcs)
        ok = (not got) if not want else any(want in g for g in got)
        bad += not ok
        print(("ok   " if ok else "FAIL ") + label)
    pages = [
        ("no header", "### a\n\n**In plain words:** x\n", ["a", "b"]),
        ("no paragraph", "### a\n\n**Inputs:** x\n", ["a"]),
    ]
    for label, text, names in pages:
        ok = bool(check_functions(text, names))
        bad += not ok
        print(("ok   " if ok else "FAIL ") + label)
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(
        self_test() if "--self-test" in sys.argv else run(Path(__file__).resolve().parent.parent)
    )
