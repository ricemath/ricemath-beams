"""Check or write the bibliography of the public functions (see docs/bibliography/README.md).

    python3 -I tools/bibliography.py --check [--root DIR] [--scope a.rs,b.rs]
    python3 -I tools/bibliography.py --write [--root DIR] [--scope a.rs,b.rs]

Standard library only. `--check` prints one line per fault, with the name and what to write, and
exits 1 when there is a fault. `--write` makes the generated files; `--check` fails when a written
file
differs from what `--write` gives.
"""

from __future__ import annotations

import argparse
import re
import sys
import tomllib
from dataclasses import dataclass
from pathlib import Path

SCOPE = [
    "src/batch.rs",
    "src/cantilever.rs",
    "src/continuous.rs",
    "src/influence.rs",
    "src/moving.rs",
    "src/search.rs",
    "src/stiffness.rs",
    "src/superposition.rs",
    "src/uncertain.rs",
    "src/uncertain/end_moments.rs",
    "src/whole_task.rs",
]
KINDS = {"published", "textbook", "derived", "definition", "algorithm", "constants", "same-as"}
READS = {"direct", "via", "none"}
ROLES = {"formula", "algorithm", "constants", "range", "see-also"}
RANK = {"none": 0, "via": 1, "direct": 2}
WORD = {
    "direct": "read directly",
    "via": "read through another work",
    "none": "not read; the name is given for the reader",
}
BIB = "docs/bibliography"
COMPLETE: dict[str, bool] = {}
NOT_IN_GIT = {f"{BIB}/works.bib", "docs/pages/bibliography.md"}

PUB = re.compile(r"^(\s*)pub (?:const )?fn (\w+)")
IMPL = re.compile(r"^impl(?:<[^>]*>)?\s+(\w+)")
MODT = re.compile(r"^mod (tests|mutant_tests)\b")


@dataclass
class _Register:
    """Keep the root and its two bibliography tables together during validation."""

    root: Path
    works: dict
    funcs: dict


def discover(root: Path, scope: list[str]) -> dict[str, tuple[str, int]]:
    """Map each public function name to (file, line index) from the source text."""
    found: dict[str, tuple[str, int]] = {}
    for rel in scope:
        cur: str | None = None
        skip = False
        for i, line in enumerate((root / rel).read_text().splitlines()):
            if skip:
                skip = not line.startswith("}")
                continue
            if MODT.match(line):
                skip = True
                continue
            m = IMPL.match(line)
            if m:
                cur = None if " for " in line.split("{")[0] else m.group(1)
                continue
            if line.startswith("}"):
                cur = None
            m = PUB.match(line)
            if m:
                indent, name = m.groups()
                found[f"{cur}::{name}" if cur and indent else name] = (rel, i)
    return found


def load(root: Path) -> tuple[dict, dict, dict[str, str], set[str]]:
    """Load works, function entries and the current and original citation gaps."""

    def toml(p: str) -> dict:
        f = root / p
        return tomllib.loads(f.read_text()) if f.exists() else {}

    works = toml(f"{BIB}/works.toml")
    funcs = toml(f"{BIB}/functions.toml")
    gaps: dict[str, str] = {}
    f = root / "docs/missing-citations.txt"
    if f.exists():
        for line in f.read_text().splitlines():
            if line.strip():
                name, _, reason = line.partition("\t")
                gaps[name] = reason
    f = root / f"{BIB}/first-gaps.txt"
    first = set(f.read_text().split()) if f.exists() else set()
    return works, funcs, gaps, first


def slug(heading: str) -> str:
    """Turn a heading into its Markdown anchor."""
    return re.sub(r"[^a-z0-9_ -]", "", heading.lower()).replace(" ", "-")


def sections(root: Path, rel: str) -> dict[str, str]:
    """Map the slug of each `##` heading of a method file to its body."""
    f = root / rel
    out: dict[str, str] = {}
    if not f.exists():
        return out
    parts = re.split(r"^## (.+)$", f.read_text(), flags=re.MULTILINE)
    for h, body in zip(parts[1::2], parts[2::2], strict=False):
        out[slug(h.strip())] = body
    return out


def lookup(funcs: dict, name: str) -> dict | None:
    """Find a function entry or the wildcard entry for its type."""
    if name in funcs:
        return funcs[name]
    if "::" in name:
        return funcs.get(name.split("::", 1)[0] + "::*")
    return None


def ref_faults(name: str, r: dict, works: dict) -> tuple[list[str], bool]:
    """Return (faults, counts as a source) for one ref."""
    w, read = r.get("work"), r.get("read")
    if w not in works:
        return [f"{name}: ref names work {w!r}, which is not in works.toml"], False
    if read not in READS:
        return [f"{name}: ref {w}: read must be direct, via or none"], False
    faults: list[str] = []
    if r.get("role") not in ROLES:
        faults.append(f"{name}: ref {w}: role must be one of {sorted(ROLES)}")
    if read == "via" and r.get("via") not in works:
        faults.append(
            f"{name}: ref {w}: read is via; write via = the key of the work that was read"
        )
    loc = str(r.get("locator", "")).strip()
    good = False
    if read in ("direct", "via"):
        if not loc or loc == "missing":
            faults.append(
                f"{name}: ref {w}: a {read} ref needs a locator (page, section or equation)"
            )
        else:
            good = r.get("role") != "see-also"
    elif loc != "missing":
        faults.append(f'{name}: ref {w}: read none needs locator = "missing"')
    return faults, good


def same_as(
    register: _Register, name: str, e: dict, memo: dict[str, bool]
) -> tuple[list[str], bool]:
    """Check a same-as entry and resolve its target with cycle detection."""
    of = e.get("of")
    target = lookup(register.funcs, of) if of else None
    if not of or target is None:
        return [f"{name}: same-as needs `of` = a function that has an entry"], False
    faults = [f"{name}: a same-as entry has no refs"] if e.get("refs") else []
    if name in memo:
        return faults, False
    memo[name] = False
    _, done = entry_faults(register, of, target, memo)
    memo.pop(name)
    return faults, done


def entry_faults(
    register: _Register, name: str, e: dict, memo: dict[str, bool]
) -> tuple[list[str], bool]:
    """Return (faults, complete) for one entry."""
    root, works = register.root, register.works
    faults: list[str] = []
    kind = e.get("kind")
    if kind not in KINDS:
        return [f"{name}: kind must be one of {sorted(KINDS)}"], False
    if kind == "same-as":
        return same_as(register, name, e, memo)
    method = e.get("method", "")
    body = None
    if not re.fullmatch(r"docs/methods/[\w-]+\.md#\S+", method):
        faults.append(f'{name}: write method = "docs/methods/<module>.md#<heading>"')
    else:
        path, _, anchor = method.partition("#")
        body = sections(root, path).get(anchor)
        if body is None:
            faults.append(f"{name}: heading {anchor} is missing in {path}; write the section")
    good = False
    for r in e.get("refs", []):
        sub, ok = ref_faults(name, r, works)
        faults += sub
        good = good or ok
    complete = good
    if kind in ("derived", "definition"):
        word = "Derivation" if kind == "derived" else "Definition"
        complete = bool(body and re.search(rf"^#+ {word}\b", body, flags=re.MULTILINE))
    return faults, complete


def check_specs(root: Path, works: dict, funcs: dict) -> list[str]:
    """Check spec citations name a work and do not claim more than the register."""
    best: dict[str, int] = {}
    for e in funcs.values():
        for r in e.get("refs", []):
            best[r.get("work")] = max(best.get(r.get("work"), 0), RANK.get(r.get("read"), 0))
    faults = []
    for f in sorted((root / "spec").glob("*.yaml")) if (root / "spec").is_dir() else []:
        work = None
        for line in f.read_text().splitlines():
            m = re.match(r"^\s+work:\s*(\S+)", line)
            if m:
                work = m.group(1).strip("\"'")
                if work not in works:
                    faults.append(
                        f"{f.name}: citation names work {work!r}, which is not in works.toml"
                    )
                    work = None
                continue
            m = re.match(r"^\s+read:\s*(\w+)", line)
            if m and work:
                if RANK.get(m.group(1), 0) > best.get(work, 0):
                    faults.append(
                        f"{f.name}: read {m.group(1)} for {work} is more than the register says"
                    )
                work = None
    return faults


def all_state(
    root: Path, scope: list[str]
) -> tuple[dict[str, tuple[str, int]], dict, dict, dict[str, str], dict[str, bool], list[str]]:
    """Discover functions and collect bibliography state and validation faults."""
    found = discover(root, scope)
    works, funcs, gaps, first = load(root)
    faults: list[str] = []
    complete: dict[str, bool] = {}
    for name in found:
        e = lookup(funcs, name)
        if e is None:
            complete[name] = False
            if name not in gaps:
                faults.append(
                    f"{name}: no entry. Write one in {BIB}/functions.toml and a method section, "
                    f"or add `{name}<TAB>reason` to docs/missing-citations.txt"
                )
            continue
        sub, done = entry_faults(_Register(root, works, funcs), name, e, {})
        faults += sub
        complete[name] = done
    for name in funcs:
        base = name.split("::", 1)[0] + "::"
        if not (name in found or (name.endswith("::*") and any(k.startswith(base) for k in found))):
            faults.append(f"{name}: the entry names no public function in src/; remove it")
    faults += gap_faults(gaps, first, found, complete)
    faults += check_specs(root, works, funcs)
    return found, works, funcs, gaps, complete, faults


def gap_faults(gaps: dict, first: set, found: dict, complete: dict) -> list[str]:
    """Check gap names, completeness, original membership and reasons."""
    faults: list[str] = []
    for name, reason in gaps.items():
        if name not in found:
            faults.append(
                f"{name}: in the gap list but no such public function in src/; remove the line"
            )
        elif complete.get(name):
            faults.append(f"{name}: is complete; remove it from docs/missing-citations.txt")
        if name not in first:
            faults.append(f"{name}: not in {BIB}/first-gaps.txt; the gap list may only get shorter")
        if not reason.strip():
            faults.append(f"{name}: write a reason after the TAB in docs/missing-citations.txt")
    return faults


def bib_text(works: dict) -> str:
    """Render the work register as BibTeX."""
    out = [
        (
            "% Generated by tools/bibliography.py --write from "
            "docs/bibliography/works.toml. Do not edit.\n"
        )
    ]
    for key in sorted(works):
        w = works[key]
        typ = {
            "paper": "article",
            "book": "book",
            "report": "techreport",
            "standard": "misc",
            "dataset": "misc",
            "web": "misc",
            "code": "misc",
        }.get(w.get("kind"), "misc")
        out.extend((f"@{typ}{{{key},", "  author = {" + " and ".join(w.get("authors", [])) + "},"))
        for k, b in (
            ("title", "title"),
            ("year", "year"),
            ("container", "journal"),
            ("volume", "volume"),
            ("issue", "number"),
            ("pages", "pages"),
            ("publisher", "publisher"),
            ("edition", "edition"),
            ("doi", "doi"),
            ("url", "url"),
        ):
            if k in w:
                out.append(f"  {b} = {{{w[k]}}},")
        out.append("}\n")
    return "\n".join(out)


def users(funcs: dict) -> dict[str, list[tuple[str, dict]]]:
    """Map each work to the functions and references that use it."""
    out: dict[str, list] = {}
    for name in sorted(funcs):
        for r in funcs[name].get("refs", []):
            out.setdefault(r.get("work"), []).append((name, r))
    return out


def page_text(works: dict, funcs: dict) -> str:
    """Render the bibliography page with references grouped by work."""
    out = [
        "# Bibliography",
        "",
        (
            "Generated by `tools/bibliography.py --write`. Each work, the "
            "functions that use it and what was read."
        ),
        "",
    ]
    use = users(funcs)
    for key in sorted(works):
        w = works[key]
        out += [
            f"## {key}",
            "",
            f"{', '.join(w.get('authors', []))} ({w.get('year', '?')}). {w.get('title', '')}.",
            f"Checked: {w.get('checked', 'no')}.",
            "",
        ]
        for name, r in use.get(key, []):
            out.append(
                f"- `{name}`: {r.get('role')}, locator {r.get('locator')}: "
                f"{WORD.get(str(r.get('read')), '')}."
            )
        if not use.get(key):
            out.append("- No function uses this work yet.")
        out.append("")
    return "\n".join(out)


def ref_lines(name: str, e: dict, works: dict) -> list[str]:
    """Render a function entry as source reference lines."""
    if e.get("kind") == "same-as":
        return [f"Same method as `{e['of']}`."]
    out = [f"Method: `{e.get('method')}`."]
    for r in e.get("refs", []):
        w = works.get(r.get("work"), {})
        out.append(
            f"Source `{r['work']}` ({', '.join(w.get('authors', []))}, {w.get('year', '?')}), "
            f"locator {r.get('locator')}: {WORD.get(str(r.get('read')), '')}."
        )
    if not e.get("refs"):
        if COMPLETE.get(name):
            out.append("Source: derived in this repository, see the method section.")
        else:
            out.append("Source: not complete yet; the function is in docs/missing-citations.txt.")
    return out


def render_src(lines: list[str], edits: dict[int, list[str]]) -> list[str]:
    """Insert or replace the `# References` doc section above each fn line in `edits`."""
    for idx in sorted(edits, reverse=True):
        top = idx
        while top > 0 and lines[top - 1].lstrip().startswith("#["):
            top -= 1
        end = top
        start = end
        while start > 0 and lines[start - 1].lstrip().startswith("///"):
            start -= 1
        if start == end:
            continue
        pad = lines[end - 1][: len(lines[end - 1]) - len(lines[end - 1].lstrip())]
        block = lines[start:end]
        for j, b in enumerate(block):
            if b.strip() == "/// # References":
                block = block[: j - 1] if j and block[j - 1].strip() == "///" else block[:j]
                break
        block += [f"{pad}///", f"{pad}/// # References", f"{pad}///"] + [
            f"{pad}/// {t}" for t in edits[idx]
        ]
        lines[start:end] = block
    return lines


def functions_md(text: str, found: dict, funcs: dict, works: dict) -> str:
    """Update source lines under each discovered function heading."""
    out: list[str] = []
    chunks = re.split(r"(?m)^(?=#{2,3} )", text)
    for chunk in chunks:
        m = re.match(r"### (\w+)\n", chunk)
        c = re.sub(r"(?m)^\*\*Sources:\*\* .*\n\n?", "", chunk)
        e = lookup(funcs, m.group(1)) if m and m.group(1) in found else None
        if m and e:
            line = "**Sources:** " + " ".join(ref_lines(m.group(1), e, works))
            c = c.rstrip("\n") + "\n\n" + line + "\n\n"
        out.append(c)
    return "".join(out)


def generated(
    register: _Register,
    scope: list[str],
    found: dict[str, tuple[str, int]],
    complete: dict[str, bool],
) -> dict[str, str]:
    """Render the bibliography, function page and source references."""
    root, works, funcs = register.root, register.works, register.funcs
    COMPLETE.clear()
    COMPLETE.update(complete)
    files = {
        f"{BIB}/works.bib": bib_text(works),
        "docs/pages/bibliography.md": page_text(works, funcs),
    }
    edits: dict[str, dict[int, list[str]]] = {}
    for name, (rel, i) in found.items():
        e = lookup(funcs, name)
        if e:
            edits.setdefault(rel, {})[i] = ref_lines(name, e, works)
    for rel in scope:
        src = (root / rel).read_text()
        new = "\n".join(render_src(src.split("\n"), edits.get(rel, {})))
        if new != src:
            files[rel] = new
    p = root / "docs/pages/functions.md"
    if p.exists():
        files["docs/pages/functions.md"] = functions_md(p.read_text(), found, funcs, works)
    return files


def main(argv: list[str]) -> int:
    """Write or check generated references and report bibliography faults."""
    ap = argparse.ArgumentParser()
    g = ap.add_mutually_exclusive_group(required=True)
    g.add_argument("--check", action="store_true")
    g.add_argument("--write", action="store_true")
    ap.add_argument("--root", default=str(Path(__file__).resolve().parent.parent))
    ap.add_argument("--scope", default=",".join(SCOPE))
    a = ap.parse_args(argv)
    root, scope = Path(a.root), [s for s in a.scope.split(",") if s]
    found, works, funcs, gaps, complete, faults = all_state(root, scope)
    files = generated(_Register(root, works, funcs), scope, found, complete)
    for rel, text in files.items():
        if a.write or rel in NOT_IN_GIT:
            (root / rel).parent.mkdir(parents=True, exist_ok=True)
            if not (root / rel).exists() or (root / rel).read_text() != text:
                (root / rel).write_text(text)
    if a.write:
        return 0
    for rel, text in files.items():
        if rel in NOT_IN_GIT:
            continue
        f = root / rel
        if not f.exists() or f.read_text() != text:
            faults.append(
                f"{rel}: differs from what --write gives; "
                "run python3 -I tools/bibliography.py --write"
            )
    for x in faults:
        print(f"bibliography: {x}")
    if faults:
        return 1
    print(
        f"bibliography: ok ({len(found)} functions, {sum(complete.values())} complete, "
        f"{len(gaps)} in the gap list)"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
