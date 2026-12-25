"""Check that each function with an uncertainty form in the C header has one in ada/.

Usage: python3 -I tools/check_ada_uncertain_coverage.py [--selftest]

A function has an uncertainty form in C when the uncertain header declares rm_beams_<name>_u or
rm_beams_<name>_propagate (the _f32 form counts with its f64 form). It has one in Ada when a function
<Name> in ada/src/*.ads takes Measured parameters. EXEMPT lists the functions that cannot have one,
each with its reason. Standard library only.
"""

import re
import sys
from pathlib import Path

HEADER = "capi/include/ricemath_beams_uncertain.h"
ADA_DIR = "ada/src"

# name -> reason. A reason must say why the form cannot exist, not that it is not written yet.
EXEMPT = {
    "reactions": "takes a beam kind (rm_beams_beam_u); the Ada library has no plain function for a beam kind, so there is no plain call to overload",
    "at": "takes a beam kind (rm_beams_beam_u); the Ada library has no plain function for a beam kind, so there is no plain call to overload",
    "extremes": "takes a beam kind (rm_beams_beam_u); the Ada library has no plain function for a beam kind, so there is no plain call to overload",
}

FORM = re.compile(r"\brm_beams_(\w+?)(?:_f32)?_(?:u|propagate)\s*\(")


def c_functions(text: str) -> set:
    """Return the function names (no _f32, no _u, no _propagate) that have an uncertainty form."""
    text = re.sub(r"/\*.*?\*/", " ", text, flags=re.DOTALL)
    return {m.group(1) for m in FORM.finditer(text)}


def ada_functions(texts: list) -> set:
    """Return the lower-case names of Ada functions that have a Measured overload."""
    found = set()
    for text in texts:
        text = re.sub(r"--[^\n]*", "", text)
        for stmt in text.split(";"):
            m = re.search(r"\bfunction\s+(\w+)\s*\(([^)]*)", stmt, flags=re.DOTALL)
            if m and re.search(r":\s*Measured\b", m.group(2)):
                found.add(m.group(1).lower())
    return found


def missing(header_text: str, ada_texts: list) -> list:
    """Return the sorted functions with a C form, no Ada form and no reasoned exemption."""
    for name, reason in EXEMPT.items():
        if not reason or "not written" in reason or "not yet" in reason:
            return [f"exemption {name} has no valid reason"]
    return sorted(c_functions(header_text) - ada_functions(ada_texts) - set(EXEMPT))


def selftest() -> None:
    header = Path(HEADER).read_text()
    ada = [p.read_text() for p in sorted(Path(ADA_DIR).glob("*.ads"))]
    assert missing(header, ada) == [], missing(header, ada)
    broken = [t.replace("function Influence_Slope\n     (Span, Section, Load_X, E, I : Measured;",
                        "function Influence_Slope\n     (Span, Section, Load_X, E, I : Real;") for t in ada]
    assert missing(header, broken) == ["influence_slope"], missing(header, broken)
    assert "influence_slope" in c_functions(header) and "reactions" in c_functions(header)
    cut = header.replace("rm_beams_influence_slope_f32_u(", "rm_x(").replace("rm_beams_influence_slope_u(", "rm_x(")
    assert "influence_slope" in c_functions(cut)  # the propagate form still counts


def main() -> int:
    if "--selftest" in sys.argv:
        selftest()
        print("ada uncertainty coverage selftest: ok")
        return 0
    ada = [p.read_text() for p in sorted(Path(ADA_DIR).glob("*.ads"))]
    gaps = missing(Path(HEADER).read_text(), ada)
    for name in gaps:
        print(f"FAIL: {name} has an uncertainty form in C and none in ada/")
    if gaps:
        return 1
    print("ada uncertainty coverage: every C function with an uncertainty form has one in ada/ or a reason")
    return 0


if __name__ == "__main__":
    sys.exit(main())
