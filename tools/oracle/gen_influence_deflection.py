"""Generate section deformation influence data with independent exact integration."""

import argparse
import importlib.util
import math
import platform
import sys
from pathlib import Path
from types import ModuleType

import mpmath as mp
import numpy as np
import sympy as sp

ROOT = Path(__file__).resolve().parents[2]


def load(name: str) -> ModuleType:
    """Load a checked local oracle, registering exact before formulas."""
    spec = importlib.util.spec_from_file_location(name, ROOT / "tools" / "oracle" / f"{name}.py")
    assert spec is not None
    assert spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


EXACT = load("exact")
FM = load("formulas")


def evaluate(v: list, number: object, index: int) -> object:
    """Evaluate the checked product form with the requested scalar arithmetic."""
    span, section, load_x, e, i = v
    return FM.simple_point_at(number, [span, load_x, number.num(1), section, e, i])[index]


def reference(v: list[float], index: int) -> tuple:
    """Compute O and B11 condition scale using smaller one-sided derivatives."""
    vals = list(map(mp.mpf, v))
    o = evaluate(vals, FM.MP, index)
    scale = abs(o)
    for j, val in enumerate(vals):
        if val == 0:
            continue
        h = abs(val) * mp.mpf("1e-30")
        derivatives = []
        for sign in (-1, 1):
            moved = vals.copy()
            moved[j] += sign * h
            derivatives.append(abs((evaluate(moved, FM.MP, index) - o) / h))
        scale += abs(val) * min(derivatives)
    model = EXACT.Model(v[0], [(0, "pin"), (v[0], "pin")], forces=[(v[2], 1)])
    rational = EXACT.solve(model).at(sp.Rational(v[1]), sp.Rational(v[3]) * sp.Rational(v[4]))[
        index
    ]
    s = mp.mpf(int(rational.p)) / mp.mpf(int(rational.q))
    assert abs(o - s) <= mp.mpf("1e-65") * max(abs(o), abs(s), mp.mpf("1e-300"))
    return o, scale


def generate(kind: str, date: str) -> None:
    """Write reference rows, errors and a measured power-of-two tolerance factor."""
    scalar = np.float32 if kind == "f32" else np.float64
    eps = float(np.finfo(scalar).eps)
    configs = [
        [span, x * span, a * span, *FM.STIFF[j]]
        for j, span in enumerate(FM.SPANS)
        for x, a in [
            (0, 0.5),
            (1, 0.5),
            (0.5, 0),
            (0.5, 1),
            (0.5, 0.5),
            (1e-9, 0.7),
            (0.3, 1 - 1e-9),
        ]
    ]
    configs += [[1e10, 3e9, 7e9, 1e15, 1e15]]
    rows = []
    for name, index in [("influence_deflection", 3), ("influence_slope", 2)]:
        values, worst = [], 0.0
        for raw in configs:
            v = [float(scalar(n)) for n in raw]
            o, scale = reference(v, index)
            y = evaluate(list(map(scalar, v)), FM.NP(scalar), index)
            error = abs(mp.mpf(float(y)) - o)
            assert math.isfinite(float(y))
            assert scale != 0 or error == 0
            worst = max(worst, float(error / scale) / eps if scale else 0)
            values.append((v, repr(float(o)), repr(float(scale))))
        k = max(16, 2 ** math.ceil(math.log2(max(1, 4 * worst))))
        for j, field in enumerate(["span", "section", "load_x", "e", "i"]):
            for bad in [float("nan"), float("inf"), -1.0]:
                v = [4.0, 2.0, 2.0, 1.0, 1.0]
                v[j] = bad
                values.append((v, f"err:InvalidInput:{field}", "-"))
        for j in (0, 3, 4):
            v = [4.0, 2.0, 2.0, 1.0, 1.0]
            v[j] = 0.0
            values.append((v, f"err:InvalidInput:{['span', '', '', 'e', 'i'][j]}", "-"))
        huge = 1e30 if kind == "f32" else 1e200
        values.append(([huge, huge / 2, huge / 2, 1.0, 1.0], "err:NoValue", "-"))
        for case, (v, o, scale) in enumerate(values, 1):
            args = ",".join(map(repr, v)) + ";-"
            rows.append(
                f"{name}\tvalue\t{case}\t{args}\t{o}\t{scale}\t{k if scale != '-' else '-'}"
            )
    header = [
        f"gen_influence_deflection.py version 1; date {date}; mpmath precision 80 digits",
        (
            f"Python {platform.python_version()}; mpmath {mp.__version__}; "
            f"sympy {sp.__version__}; numpy {np.__version__}"
        ),
        "O checked against exact piecewise integration S; f32 inputs rounded before O/S.",
        "scale = |O| + sum |input| min(|one-sided derivatives|); bound = k eps scale.",
        "k is a power of two >= 16 and >= 4 times worst numpy error / (eps scale).",
    ]
    suffix = "_f32" if kind == "f32" else ""
    path = ROOT / "tests" / "data" / f"influence_deflection{suffix}.tsv"
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(
        "".join(f"# {line}\n" for line in header)
        + "function\twhat\tcase\targs\to\tscale\tk\n"
        + "\n".join(rows)
        + "\n"
    )


def main() -> None:
    """Generate both floating-point data files with an explicit reproducible date."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    mp.mp.dps = 80
    for kind in ("f64", "f32"):
        generate(kind, args.date)


if __name__ == "__main__":
    main()
