"""Generate section deformation influence data with independent exact integration."""

import argparse
import importlib.util
import platform
import sys
from pathlib import Path
from types import ModuleType
from typing import Protocol

import numpy as np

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
GEN = load("gen_fixtures")
mp, sp = GEN.mpmath, GEN.sympy


class Number(Protocol):
    """Scalar conversion shared by the checked arithmetic adapters."""

    def num(self, value: int) -> object:
        """Convert an integer to the adapter's scalar type."""
        ...


def evaluate(v: list, number: Number, index: int) -> object:
    """Evaluate the checked product form with the requested scalar arithmetic."""
    span, section, load_x, e, i = v
    return FM.simple_point_at(number, [span, load_x, number.num(1), section, e, i])[index]


def generate(kind: str, date: str) -> None:
    """Write reference rows, errors and a measured power-of-two tolerance factor."""
    scalar = np.float32 if kind == "f32" else np.float64
    pairs = [(0, 0.5), (1, 0.5), (0.5, 0), (0.5, 1),
             (0.5, 0.5), (1e-9, 0.7), (0.3, 1 - 1e-9)]
    configs = [[FM.SPANS[j % 4], x * FM.SPANS[j % 4], a * FM.SPANS[j % 4],
                *FM.STIFF[j % 4]] for j, (x, a) in enumerate(pairs)]
    configs += [[1e10, 3e9, 7e9, 1e15, 1e15]]
    writer = GEN.Rows(kind)
    for name, index in (("influence_deflection", 3), ("influence_slope", 2)):
        for raw in configs:
            v = [float(scalar(n)) for n in raw]
            o, scale, _ = GEN.cond_scale(lambda vals, q=index: [evaluate(vals, FM.MP, q)],
                                         list(map(mp.mpf, v)))
            o, scale = o[0], scale[0]
            model = EXACT.Model(v[0], [(0, "pin"), (v[0], "pin")], forces=[(v[2], 1)])
            ei = sp.Rational(v[3]) * sp.Rational(v[4])
            rational = EXACT.solve(model).at(sp.Rational(v[1]), ei)[index]
            s = mp.mpf(int(rational.p)) / mp.mpf(int(rational.q))
            assert abs(o - s) <= mp.mpf("1e-65") * max(abs(o), abs(s), mp.mpf("1e-300"))
            y = evaluate(list(map(scalar, v)), FM.NP(scalar), index)
            assert writer.value(name, "value", v, [], [o], [scale], [y])
        for j, field in enumerate(["span", "section", "load_x", "e", "i"]):
            v = [4.0, 2.0, 2.0, 1.0, 1.0]
            v[j] = [0.0, 5.0, float("inf"), -1.0, float("nan")][j]
            writer.error(name, "value", v, [], f"InvalidInput:{field}")
        huge = 1e30 if kind == "f32" else 1e200
        writer.error(name, "value", [huge, huge / 2, huge / 2, 1.0, 1.0], [], "NoValue")
    rows, _ = writer.finish()
    header = [
        f"gen_influence_deflection.py version 1; date {date}; mpmath precision 80 digits",
        (
            f"Python {platform.python_version()}; mpmath {mp.__version__}; "
            f"sympy {sp.__version__}; numpy {np.__version__}"
        ),
        "O=S; f32 inputs rounded; scale=|O|+sum |v| min(|dO/dv| +/-); bound=k eps scale.",
        "k is a power of two >= 16 and >= 4 times worst numpy error / (eps scale).",
    ]
    suffix = "_f32" if kind == "f32" else ""
    path = ROOT / "tests" / "data" / f"influence_deflection{suffix}.tsv"
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(
        "".join(f"# {line}\n" for line in header)
        + "function\twhat\tcase\targs\to\tscale\tk\n"
        + "\n".join("\t".join(row) for row in rows)
        + "\n"
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    with mp.workdps(80):
        for kind in ("f64", "f32"):
            generate(kind, args.date)
