"""Write python/pyo3/src/keep.rs so the linker keeps every exported C function.

The extension then holds the C library. An install from the source package, which has no
compiled library of its own, loads that file with ctypes.

Use: python3 tools/gen_keep.py          write the file
     python3 tools/gen_keep.py --check  fail when the file is not equal to the generated text
Standard library only. Names come from the C headers, in header order, with no duplicate.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
# The plain header's functions are crate-root items. The uncertain header's functions
# live in ricemath_beams_capi::uncertain (capi/src/uncertain.rs).
HEADERS = [
    (ROOT / "capi/include/ricemath_beams.h", ""),
    (ROOT / "capi/include/ricemath_beams_uncertain.h", "uncertain::"),
]
OUT = ROOT / "python/pyo3/src/keep.rs"
NAME_BEFORE_PAREN = re.compile(r"\b(rm_beams_\w*)$")


def strip_comments(text: str) -> str:
    """Remove block and line comments and the C++ linkage brace."""
    text = re.sub(r"/\*.*?\*/", " ", text, flags=re.DOTALL)
    text = re.sub(r"//[^\n]*", " ", text)
    return re.sub(r'extern\s*"C"\s*\{', " ", text)


def strip_preprocessor(text: str) -> str:
    """Blank out preprocessor lines, including their continuation lines."""
    out = []
    continued = False
    for line in text.split("\n"):
        if continued or line.lstrip().startswith("#"):
            continued = line.rstrip().endswith("\\")
            out.append("")
        else:
            out.append(line)
    return "\n".join(out)


def file_level_statements(text: str) -> list[str]:
    """Split text into statements ending at ';' or '}' outside braces or parentheses."""
    statements: list[str] = []
    current: list[str] = []
    brace = 0
    paren = 0
    for ch in text:
        if ch == "{":
            brace += 1
        elif ch == "}":
            brace = max(0, brace - 1)
        elif ch == "(":
            paren += 1
        elif ch == ")":
            paren = max(0, paren - 1)
        current.append(ch)
        if brace == 0 and paren == 0 and ch in ";}":
            statements.append("".join(current))
            current = []
    return statements


def is_declaration(statement: str) -> bool:
    """Return True for a function declaration (not a typedef, not static inline)."""
    words = statement.split()
    if not words or words[0] == "typedef":
        return False
    return re.search(r"\b(static|inline)\b", statement) is None


def names_before_paren(statement: str) -> list[str]:
    """Return the rm_beams_ names directly before a parenthesis at file level."""
    names: list[str] = []
    brace = 0
    paren = 0
    for i, ch in enumerate(statement):
        if ch == "{":
            brace += 1
        elif ch == "}":
            brace = max(0, brace - 1)
        elif ch == "(":
            if brace == 0 and paren == 0:
                match = NAME_BEFORE_PAREN.search(statement[:i].rstrip())
                if match:
                    names.append(match.group(1))
            paren += 1
        elif ch == ")":
            paren = max(0, paren - 1)
    return names


def exported_names() -> list[tuple[str, str]]:
    """Return each exported C function once, in header order, with its Rust module path."""
    names: list[tuple[str, str]] = []
    seen: set[str] = set()
    for header, module in HEADERS:
        text = strip_preprocessor(strip_comments(header.read_text(encoding="utf-8")))
        for statement in file_level_statements(text):
            if not is_declaration(statement):
                continue
            for name in names_before_paren(statement):
                if name not in seen:
                    seen.add(name)
                    names.append((name, module))
    if not names:
        message = "gen_keep: no exported C function in the headers"
        raise SystemExit(message)
    return names


def item(name: str, module: str) -> str:
    """Return one array line, wrapped when it would pass the rustfmt width."""
    path = f"ricemath_beams_capi::{module}{name}"
    line = f"    AtomicPtr::new({path} as *mut ()),"
    if len(line) <= 100:
        return line
    return (
        "    AtomicPtr::new(\n"
        f"        {path} as *mut (),\n"
        "    ),"
    )


def render() -> str:
    """Return the text of keep.rs."""
    names = exported_names()
    body = "\n".join(item(name, module) for name, module in names)
    return (
        "// Copyright (c) 2026 Kevin J. Rice\n"
        "//! C exports kept in this extension, so ctypes can load this file as the library.\n"
        "//! Made by `tools/gen_keep.py`. Do not edit.\n"
        "\n"
        "use core::sync::atomic::AtomicPtr;\n"
        "\n"
        "/// One address for each exported C function, so the linker keeps the symbol.\n"
        "#[used]\n"
        f"pub(crate) static KEEP: [AtomicPtr<()>; {len(names)}] = [\n"
        f"{body}\n"
        "];\n"
    )


def main() -> int:
    """Write or check the file. Return the exit code."""
    text = render()
    if "--check" in sys.argv:
        if not OUT.exists() or OUT.read_text(encoding="utf-8") != text:
            print("gen_keep: keep.rs is not current; run tools/gen_keep.py", file=sys.stderr)
            return 1
        print("gen_keep: keep.rs is current")
        return 0
    OUT.write_text(text, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main())
