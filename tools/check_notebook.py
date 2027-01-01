"""Run notebooks/first_steps.ipynb with the package of the gate and compare each stored output.

Standard library only; Jupyter is not needed. The gate sets PYTHONPATH=python and
RICEMATH_BEAMS_LIB, so the package is the one that the gate builds. Each stored text must match
the new text: numbers agree to 1e-12 relative, and all other text exactly. Seven results are also
checked against values on the guide pages and in the README (the list GUIDE below). A mismatch
names the cell.
"""

import json
import math
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from gen_notebook import ROOT, run_source

# The error types a cell or a guide check can raise on its own; anything else is a bug in this tool.
CHECK_ERRORS = (
    ArithmeticError,
    AttributeError,
    ImportError,
    LookupError,
    NameError,
    OSError,
    RuntimeError,
    SyntaxError,
    TypeError,
    ValueError,
)

NOTEBOOK = ROOT / "notebooks" / "first_steps.ipynb"
NUMBER = re.compile(r"[-+]?(?:\d+\.?\d*|\.\d+)(?:[eE][-+]?\d+)?")
REL = 1e-12

# (expression in the notebook namespace, expected, absolute tolerance, source)
GUIDE = [
    ("extremes.moment_value", 45.0, 1e-12, "README quick start: moment 45 kN·m"),
    ("extremes.deflection_value", -0.01004, 5e-6, "README quick start: deflection -0.01004 m"),
    ("ends[0].moment_right", -6.0, 1e-12, "continuous guide: moment_right + 6.0"),
    ("ends[0].shear_left", 4.5, 1e-12, "continuous guide: shear_left 4.5 kN"),
    ("middle.moment", -6.0, 1e-12, "continuous guide: continuous_at moment -6.0"),
    ("anywhere.value", 40.5, 1e-9, "moving-load guide: 40.5 kN·m"),
    ("at_mid.value", 40.0, 1e-9, "moving-load guide: 40.0 kN·m"),
]


def same_number(stored: str, fresh: str) -> bool:
    """Check agreement to 1e-12 relative, allowing exact equality."""
    a, b = float(stored), float(fresh)
    return a == b or abs(a - b) <= REL * max(abs(a), abs(b))


def same_text(stored: str, fresh: str) -> str | None:
    """Return None when the texts agree, else a short reason."""
    if stored == fresh:
        return None
    left = NUMBER.split(stored)
    right = NUMBER.split(fresh)
    if left != right:
        return "text differs: stored " + repr(stored) + ", computed " + repr(fresh)
    for a, b in zip(NUMBER.findall(stored), NUMBER.findall(fresh), strict=False):
        if not same_number(a, b):
            return "number differs: stored " + a + ", computed " + b
    return None


def stored_text(cell: dict) -> tuple[str, str]:
    """Return the stored printed text and the stored last-value text of a code cell."""
    printed = ""
    value = ""
    for output in cell.get("outputs", []):
        if output["output_type"] == "stream":
            printed += "".join(output["text"])
        elif output["output_type"] == "execute_result":
            value += "".join(output["data"]["text/plain"])
    return printed, value


def guide_value(expression: str, namespace: dict) -> float:
    """Select a guide result by name, integer index and attribute without evaluation."""
    name, *attributes = expression.split(".")
    name, bracket, index = name.partition("[")
    if name not in namespace:
        message = f"name {name!r} is not defined"
        raise NameError(message)
    value = namespace[name]
    if bracket:
        value = value[int(index.removesuffix("]"))]
    for attribute in attributes:
        value = getattr(value, attribute)
    return value


def check(path: str | Path) -> list[str]:
    """Return the list of faults of the notebook at path."""
    notebook = json.loads(Path(path).read_text(encoding="utf-8"))
    namespace = {"__name__": "__notebook__"}
    faults = []
    number = 0
    for cell in notebook["cells"]:
        if cell["cell_type"] != "code":
            continue
        number += 1
        source = "".join(cell["source"])
        try:
            printed, value = run_source(source, namespace)
        except CHECK_ERRORS as error:
            faults.append(f"cell {number}: raised {type(error).__name__}: {error}")
            continue
        stored_printed, stored_value = stored_text(cell)
        for label, stored, fresh in (
            ("printed", stored_printed, printed),
            ("value", stored_value, "" if value is None else value),
        ):
            reason = same_text(stored, fresh)
            if reason:
                faults.append(f"cell {number} ({label}): {reason}")
    for expression, expected, tolerance, source in GUIDE:
        try:
            # Guide expressions only select attributes or indices from known results.
            got = guide_value(expression, namespace)
        except CHECK_ERRORS as error:
            faults.append(f"guide check {source}: {expression} raised {type(error).__name__}")
            continue
        if not math.isclose(got, expected, rel_tol=0.0, abs_tol=tolerance):
            faults.append(f"guide check {source}: got {got!r}, expected {expected!r}")
    return faults


def main(argv: list[str]) -> int:
    """Print the faults and return the exit code."""
    path = Path(argv[0]) if argv else NOTEBOOK
    faults = check(path)
    for fault in faults:
        print("check_notebook: " + fault, file=sys.stderr)
    if faults:
        return 1
    print(f"check_notebook: {path.name}: all stored outputs agree; {len(GUIDE)} guide values agree")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
