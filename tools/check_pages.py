#!/usr/bin/env python3
"""Check the user pages of ricemath-beams (standard library only).

docs/pages/functions.md holds the plain words of every public function. Each page that has the line
`<!-- user-page -->` must have the Languages line, the footer and `## Release notes`, must hold no banned
text outside a last `## Technical notes` section, and must copy the plain words of each function it
documents. Run `python3 tools/check_pages.py --self-test` for the tests of this check.
"""
import re
import sys
from pathlib import Path

BASE = "https://github.com/ricemath/ricemath-beams/blob/main/"
UC = "docs/pages/under-construction.md#"
LANGS = [
    ("Rust", "README.md"), ("Go", "go/README.md"), ("Python", "python/README.md"),
    ("JavaScript and TypeScript", "wasm/js/README.md"), ("C", "docs/c-api.md"),
    ("R (under construction)", UC + "r"), ("Perl", "docs/perl.md"),
    ("Java (under construction)", UC + "java"), ("Ada (under construction)", UC + "ada"),
    ("Kotlin (under construction)", UC + "kotlin"), ("Fortran (under construction)", UC + "fortran"),
    ("MATLAB and Octave", "docs/matlab.md"), ("C# and .NET (under construction)", UC + "csharp"),
    ("Excel", "docs/excel.md"), ("PHP (under construction)", UC + "php"),
    ("Swift (under construction)", UC + "swift"), ("Visual Basic (under construction)", UC + "vb"),
]
LANGUAGES = "**Languages:** " + " | ".join(f"[{n}]({BASE}{p})" for n, p in LANGS)
FOOTER = (
    "---\n"
    "**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the "
    f"[MIT licence]({BASE}LICENSE-MIT) or the [Apache Licence 2.0]({BASE}LICENSE-APACHE), at your option.\n\n"
    "<!-- user-page -->"
)
MARK = "<!-- user-page -->"
BANNED = ["factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture", "route O",
          "route X", "not yet published", "names no overlap"]
TECH = "## Technical notes"
NOT_IN = re.compile(r"^Not in this language:\s*(.+)$", re.M)
TYPE_MODULES = {"float", "input", "types"}
PAGES = ["README.md", "python/README.md", "wasm/js/README.md", "go/README.md", "docs/*.md", "docs/pages/*.md"]
SOURCE_PAGES = {"docs/pages/functions.md", "docs/pages/under-construction.md"}


def norm(name):
    return re.sub(r"[^a-z0-9]", "", name.lower())


def root_functions(lib):
    """Names that src/lib.rs re-exports from a function module (types and errors are left out)."""
    names = []
    for module, group in re.findall(r"pub use (\w+)::(\{[^}]*\}|\w+);", lib):
        if module not in TYPE_MODULES:
            names += re.findall(r"\w+", group)
    return names


def sections(text):
    """Map each `###` or `####` header name to its plain-words paragraph (None when absent)."""
    out = {}
    for m in re.finditer(r"^#{3,4} +`?([A-Za-z0-9_]+)`?.*?$(.*?)(?=^#{1,4} |\Z)", text, re.M | re.S):
        p = re.search(r"\*\*In plain words:\*\*[ \t]*(.+?)(?:\n\s*\n|\Z)", m.group(2), re.S)
        out[m.group(1)] = p.group(0).strip() if p else None
    return out


def check_functions(text, names):
    found = sections(text)
    faults = []
    for n in names:
        if n not in found:
            faults.append(f"no ### header for function {n}")
        elif not found[n]:
            faults.append(f"function {n} has no In plain words paragraph")
    return faults


def check_page(text, source, funcs, is_source=False):
    """Faults of one user page. `source` is functions.md, `funcs` the names of its sections."""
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
    if is_source:
        return faults
    ref = sections(source)
    mine = {norm(k): v for k, v in sections(text).items()}
    left_out = set()
    for line in NOT_IN.findall(text):
        left_out |= {norm(x) for x in re.split(r"[,\s]+", line.replace("`", "")) if x}
    for f in funcs:
        key = next((k for k in (norm(f), "new" + norm(f)) if k in mine), None)
        if key is None:
            if norm(f) not in left_out:
                faults.append(f"function {f} is neither documented nor named in a Not in this language line")
        elif mine[key] != ref.get(f):
            faults.append(f"function {f}: the In plain words paragraph differs from functions.md")
    return faults


def run(root):
    src = (root / "docs/pages/functions.md").read_text()
    names = root_functions((root / "src/lib.rs").read_text())
    faults = [("docs/pages/functions.md", f) for f in check_functions(src, names)]
    funcs = list(sections(src))
    seen = set()
    for pattern in PAGES:
        for path in sorted(root.glob(pattern)):
            rel = path.relative_to(root).as_posix()
            text = path.read_text()
            if rel in seen or MARK not in text.splitlines():
                continue
            seen.add(rel)
            faults += [(rel, f) for f in check_page(text, src, funcs, rel in SOURCE_PAGES)]
    for rel, f in faults:
        print(f"check_pages: {rel}: {f}")
    return 1 if faults else 0


def self_test():
    para = "**In plain words:** It tells you a thing."
    src = f"# t\n\n## G\n\n### rafter_length\n\n{para}\n\n**Inputs:** x\n\n### other\n\n{para} Other.\n"
    good = f"# t\n\n{LANGUAGES}\n\n### RafterLength\n\n{para}\n\nNot in this language: other\n\n## Release notes\n\n{FOOTER}\n"
    funcs = list(sections(src))
    cases = [
        ("good page", good, [], 0),
        ("Go New prefix", good.replace("### RafterLength", "### NewRafterLength"), [], 0),
        ("missing section", good.replace("### RafterLength", "### Nothing"), ["neither documented"], 1),
        ("changed words", good.replace("a thing", "a stuff"), ["differs"], 1),
        ("missing footer", good.replace(FOOTER, ""), ["footer"], 1),
        ("missing languages", good.replace(LANGUAGES, ""), ["Languages"], 1),
        ("missing release notes", good.replace("## Release notes", "## Other"), ["Release notes"], 1),
        ("banned text", good + "\nSee PLAN.md\n", ["banned text: PLAN.md"], 1),
        ("banned text in technical notes", good + f"\n{TECH}\n\nSee PLAN.md\n", [], 0),
        ("not named", good.replace("Not in this language: other", ""), ["other"], 1),
    ]
    bad = 0
    for label, text, want, count in cases:
        got = check_page(text, src, funcs)
        ok = (len(got) == 0) == (count == 0) and all(any(w in g for g in got) for w in want)
        bad += not ok
        print(("ok   " if ok else "FAIL ") + label)
    for label, text, names in [("no header", "### a\n\n**In plain words:** x\n", ["a", "b"]),
                               ("no paragraph", "### a\n\n**Inputs:** x\n", ["a"])]:
        ok = bool(check_functions(text, names))
        bad += not ok
        print(("ok   " if ok else "FAIL ") + label)
    ok = not check_functions(src, ["rafter_length", "other"])
    bad += not ok
    print(("ok   " if ok else "FAIL ") + "functions.md good")
    return 1 if bad else 0


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        sys.exit(self_test())
    sys.exit(run(Path(__file__).resolve().parent.parent))
