#!/usr/bin/env python3
"""Make php/src/declarations.h (the C declarations for FFI::cdef) from the two C headers.

Use: python3 tools/gen_php.py          write the file
     python3 tools/gen_php.py --check  fail when the file is not equal to the generated text
Standard library only. Preprocessor lines and comments are removed and each type appears one time.
"""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADERS = ["capi/include/ricemath_beams.h", "capi/include/ricemath_beams_uncertain.h"]
OUT = ROOT / "php/src/declarations.h"


def statements(text: str) -> list[str]:
    """Split header text into statements that end with a semicolon outside braces."""
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    text = re.sub(r'extern "C" \{', "", text)
    lines = [ln for ln in text.splitlines() if not ln.lstrip().startswith("#") and ln.strip() != "}"]
    result, depth, current = [], 0, ""
    for ch in " ".join(lines):
        current += ch
        if ch == "{":
            depth += 1
        elif ch == "}":
            depth -= 1
        elif ch == ";" and depth == 0:
            result.append(re.sub(r"\s+", " ", current).strip())
            current = ""
    return result


def render() -> str:
    seen, out = set(), []
    for header in HEADERS:
        for stmt in statements((ROOT / header).read_text()):
            if stmt in seen:
                continue
            seen.add(stmt)
            stmt = re.sub(r"\{ ", "{ ", stmt)
            stmt = re.sub(r"\( ", "(", stmt)
            out.append(stmt)
    if not any(s.startswith("int32_t rm_beams_") for s in out):
        raise SystemExit("gen_php: no function found in the headers")
    return "// Made by tools/gen_php.py from the C headers. Do not edit.\n" + "\n".join(out) + "\n"


def main() -> int:
    text = render()
    if "--check" in sys.argv:
        if not OUT.exists() or OUT.read_text() != text:
            print("gen_php: php/src/declarations.h is not current; run tools/gen_php.py", file=sys.stderr)
            return 1
        print("gen_php: declarations.h is current")
        return 0
    OUT.write_text(text)
    return 0


if __name__ == "__main__":
    sys.exit(main())
