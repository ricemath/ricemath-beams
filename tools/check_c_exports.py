#!/usr/bin/env python3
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

import re
import subprocess
import sys

PREFIX = "rm_"


def strip_comments(text):
    text = re.sub(r"/\*.*?\*/", " ", text, flags=re.DOTALL)
    text = re.sub(r"//[^\n]*", " ", text)
    # The C++ linkage block opens a brace that the statement splitter must not count.
    text = re.sub(r'extern\s*"C"\s*\{', " ", text)
    return text


def strip_preprocessor(text):
    out = []
    continued = False
    for line in text.split("\n"):
        if continued or line.lstrip().startswith("#"):
            continued = line.rstrip().endswith("\\")
            out.append("")
            continue
        out.append(line)
    return "\n".join(out)


def file_level_statements(text):
    """Split text into statements ending at ';' outside any braces or parentheses."""
    statements = []
    current = []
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
        if ch == ";" and brace == 0 and paren == 0:
            statements.append("".join(current))
            current = []
        elif ch == "}" and brace == 0 and paren == 0:
            # End of a function body or struct body: the statement ends here.
            current.append(ch)
            statements.append("".join(current))
            current = []
        else:
            current.append(ch)
    return statements


def declared_names(header_text):
    text = strip_preprocessor(strip_comments(header_text))
    names = set()
    for statement in file_level_statements(text):
        words = statement.split()
        if not words:
            continue
        if words[0] == "typedef" or re.search(r"\b(static|inline)\b", statement):
            continue
        # Names at file level: depth zero for braces and parentheses.
        brace = 0
        paren = 0
        depth_zero = []
        for i, ch in enumerate(statement):
            if ch == "{":
                brace += 1
            elif ch == "}":
                brace = max(0, brace - 1)
            elif ch == "(":
                if brace == 0 and paren == 0:
                    before = statement[:i].rstrip()
                    match = re.search(r"\b(" + PREFIX + r"\w*)$", before)
                    if match:
                        depth_zero.append(match.group(1))
                paren += 1
            elif ch == ")":
                paren = max(0, paren - 1)
        names.update(depth_zero)
    return names


def exported_names(library, darwin):
    try:
        result = subprocess.run(
            ["nm", "-g", "--defined-only", library],
            check=True,
            capture_output=True,
            text=True,
        )
    except (FileNotFoundError, subprocess.CalledProcessError) as error:
        print("nm failed: " + str(error))
        sys.exit(1)
    names = set()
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


def main(argv):
    if len(argv) < 2:
        print("usage: check_c_exports.py <library> <header> [<header> ...]")
        return 1
    library = argv[0]
    darwin = sys.platform == "darwin"
    exports = exported_names(library, darwin)
    header_names = set()
    for path in argv[1:]:
        with open(path, encoding="utf-8") as handle:
            header_names |= declared_names(handle.read())
    if not exports:
        print("no exported rm_ function in " + library)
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
