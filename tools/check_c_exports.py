"""Check that the C header and the exported rm_ functions of the C library are the same set.

Usage: python3 -I tools/check_c_exports.py <static-library> <header> [<header> ...]

Exports: `nm -g --defined-only <library>`, each symbol of type T whose name starts with rm_
(on macOS one leading underscore is removed first).
Declarations: each header with comments, preprocessor lines and typedef statements removed; a name
that starts with rm_ and is directly before ( at file level of a declaration. Parameters, function
pointer fields, macros and static inline functions are not declarations.
Prints each name in one list only and exits 1. Exits 1 also when a list is empty or nm is missing.
Standard library only.
"""

import os
import re
import subprocess
import sys
from pathlib import Path

PREFIX = "rm_"
NAME_BEFORE_PAREN = re.compile(r"\b(" + PREFIX + r"\w*)$")


def strip_comments(text: str) -> str:
    """Remove block and line comments and the C++ linkage brace."""
    text = re.sub(r"/\*.*?\*/", " ", text, flags=re.DOTALL)
    text = re.sub(r"//[^\n]*", " ", text)
    # The C++ linkage block opens a brace that the statement splitter must not count.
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
    """Split text into statements ending at ';' or '}' outside any braces or parentheses."""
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
    """Return True for a statement that can declare a function (not typedef, not static inline)."""
    words = statement.split()
    if not words or words[0] == "typedef":
        return False
    return re.search(r"\b(static|inline)\b", statement) is None


def names_before_paren(statement: str) -> list[str]:
    """Return the rm_ names directly before a parenthesis at file level of one statement."""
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


def declared_names(header_text: str) -> set[str]:
    """Return the rm_ names declared at file level in the text of one header."""
    text = strip_preprocessor(strip_comments(header_text))
    names: set[str] = set()
    for statement in file_level_statements(text):
        if is_declaration(statement):
            names.update(names_before_paren(statement))
    return names


def exported_names(library: Path, *, darwin: bool) -> set[str]:
    """Return the defined T symbols of the library whose names start with rm_."""
    try:
        result = subprocess.run(
            ["/bin/sh", "-c", 'exec nm -g --defined-only -- "$RM_LIBRARY"'],
            env={**os.environ, "RM_LIBRARY": str(library)},
            check=True,
            capture_output=True,
            text=True,
        )
    except (FileNotFoundError, subprocess.CalledProcessError) as error:
        print("nm failed: " + str(error))
        sys.exit(1)
    names: set[str] = set()
    for line in result.stdout.splitlines():
        fields = line.split()
        if len(fields) != 3 or fields[1] != "T":
            continue
        name = fields[2]
        if darwin and name.startswith("_"):
            name = name[1:]
        if name.startswith(PREFIX):
            names.add(name)
    return names


def main(argv: list[str]) -> int:
    """Compare the library exports with the header declarations; return the exit code."""
    if len(argv) < 2:
        print("usage: check_c_exports.py <library> <header> [<header> ...]")
        return 1
    library = Path(argv[0])
    exports = exported_names(library, darwin=sys.platform == "darwin")
    header_names: set[str] = set()
    for path in argv[1:]:
        header_names |= declared_names(Path(path).read_text(encoding="utf-8"))
    if not exports:
        print("no exported rm_ function in " + str(library))
        return 1
    if not header_names:
        print("no rm_ declaration in the headers")
        return 1
    failed = False
    for name in sorted(exports - header_names):
        print("exported, not in the header: " + name)
        failed = True
    for name in sorted(header_names - exports):
        print("in the header, not exported: " + name)
        failed = True
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
