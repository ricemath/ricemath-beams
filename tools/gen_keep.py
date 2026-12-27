"""Write python/pyo3/src/keep.rs so the linker keeps every exported C function.

The extension then holds the C library. An install from the source package, which has no
compiled library of its own, loads that file with ctypes.

Use: python3 tools/gen_keep.py          write the file
     python3 tools/gen_keep.py --check  fail when the file is not equal to the generated text
Standard library only. Names come from the C headers, in header order, with no duplicate.
"""

import sys
from itertools import starmap
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from check_c_exports import (  # noqa: E402
    file_level_statements,
    is_declaration,
    names_before_paren,
    strip_comments,
    strip_preprocessor,
)

ROOT = Path(__file__).resolve().parent.parent
# The plain header's functions are crate-root items. The uncertain header's functions
# live in ricemath_beams_capi::uncertain (capi/src/uncertain.rs).
HEADERS = [
    (ROOT / "capi/include/ricemath_beams.h", ""),
    (ROOT / "capi/include/ricemath_beams_uncertain.h", "uncertain::"),
]
OUT = ROOT / "python/pyo3/src/keep.rs"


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
                if name.startswith("rm_beams_") and name not in seen:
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
    return f"    AtomicPtr::new(\n        {path} as *mut (),\n    ),"


def render() -> str:
    """Return the text of keep.rs."""
    names = exported_names()
    body = "\n".join(starmap(item, names))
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
