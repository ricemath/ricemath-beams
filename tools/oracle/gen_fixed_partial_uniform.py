"""Generate fixed partial uniform data from product kernels and exact integration."""

import argparse
import importlib.util
import math
import platform
import sys
from functools import partial
from pathlib import Path
from types import ModuleType
from typing import Any

import numpy as np

mp = importlib.import_module("mpmath")
sp = importlib.import_module("sympy")


def load(name: str) -> ModuleType:
    """Load an oracle sibling without changing the import path."""
    spec = importlib.util.spec_from_file_location( name, Path(__file__).with_name(name + ".py") )
    assert spec
    assert spec.loader
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


exact = load("exact")
fm = load("formulas")
gen = load("gen_fixtures")
NAME = "fixed_partial_uniform"


def right(v: list[Any], side: str) -> tuple[Any, ...]:
    """Integrate the fixed-point kernel using positive endpoint products."""
    span, p, q, x = v
    if side == "left":
        b0, b1, a0, delta = q / span, p / span, (span - q) / span, (x - q) / span
        z, r = (span - x) / span, x / span
    else:
        b0, b1, a0, delta = (span - p) / span, (span - q) / span, p / span, (p - x) / span
        z, r = x / span, (span - x) / span
    g = (q - p) / span
    b = (b0 * b0 + b0 * b1 + b1 * b1) / 3
    h = (b0 * b0 + 2 * b0 * b1 + 3 * b1 * b1) / 12
    a, d = a0 * b + g * h, delta * b + g * h
    return ( b + 2 * a, 2 * z * a - d, -z * (2 * r * a - z * b) / 2, -z * z * (2 * r * a + d) / 6 )


def form(v: list[Any], what: str) -> tuple[Any, ...]:
    """Evaluate the checked B5 form with mpmath or numpy scalars."""
    span, a1, a2, w = v[:4]
    f = w * (a2 - a1)
    if what == "reactions":
        a, b = ( right([span, a1, a2, span * 0], "right"), right([span, a1, a2, span], "left") )
        return f * a[0], f * b[0], (f * span) * a[1], (f * span) * b[1]
    x, e, i = v[4:]
    y = [span * 0] * 4
    if x < a2:
        p = max(x, a1)
        y = [(a2 - p) / (a2 - a1) * t for t in right([span, p, a2, x], "right")]
    if x > a1:
        q = min(x, a2)
        z = right([span, a1, q, x], "left")
        y = [ t + sign * ((q - a1) / (a2 - a1)) * u
            for t, u, sign in zip(y, z, (-1, 1, -1, 1), strict=True) ]
    return tuple( t * factor for t, factor in zip(y, fm.fac_force(f, span, e, i), strict=True) )


def generate(dtype: type[np.float64] | type[np.float32], date: str) -> str:
    """Cross-check O/S and derive k from the numpy mirror in each precision."""
    rows = gen.Rows("f64" if dtype is np.float64 else "f32")
    configs = [ (span, span / 4, 3 * span / 4, (-1) ** j * 3) for j, span in enumerate(fm.SPANS) ]
    configs += [(1e6, 0, 1e6, 2), (1e-3, 0, 5e-4, 1), (8, 7, 8, 0), (8, 2, 2.0001, 3)]
    for j, ctor in enumerate(configs):
        c = [float(dtype(t)) for t in ctor]
        span, a1, a2, w = map(sp.Rational, c)
        sol = exact.solve( exact.Model(span, [(0, "fix"), (span, "fix")], dists=[(a1, a2, w, w)]) )
        x = [0, c[1], c[2], c[0], c[0] / 2][j % 5]
        for what, call in (("reactions", []), ("at", [x, *fm.STIFF[j % 4]])):
            v = c + [float(dtype(t)) for t in call]
            o, scale, _ = gen.cond_scale(partial(form, what=what), list(map(mp.mpf, v)))
            sy = ( sol.reactions() if not call
                else sol.at(sp.Rational(v[4]), sp.Rational(v[5]) * sp.Rational(v[6])) )
            gen.agree(what, o, [gen.rat_mpf(t) for t in sy], scale, repr(v))
            rows.value(NAME, what, c, v[4:], o, scale, form([dtype(t) for t in v], what))
    maximum = float(np.finfo(dtype).max)
    errors = [ ("new", [0, -1, 0, math.nan], [], "InvalidInput:span"),
        ("new", [1, math.nan, 0, math.nan], [], "InvalidInput:a1"),
        ("new", [1, 0, 2, math.nan], [], "InvalidInput:a2"),
        ("new", [1, 0.5, 0.5, math.nan], [], "InvalidInput:a2"),
        ("new", [1, 0, 1, math.inf], [], "InvalidInput:w"),
        ("at", [1, 0, 1, 3], [-1, 0, 0], "InvalidInput:x"),
        ("at", [1, 0, 1, 3], [0, 0, 0], "InvalidInput:e"),
        ("at", [1, 0, 1, 3], [0, 1, math.nan], "InvalidInput:i"),
        ("reactions", [2, 0, 2, maximum], [], "NoValue"),
        ("at", [2, 0, 2, maximum], [1, 1, 1], "NoValue") ]
    for what, c, call, tag in errors:
        rows.error(NAME, what, c, call, tag)
    header = (
        f"# gen_fixed_partial_uniform.py 1.0; date {date}; Python {platform.python_version()}; "
        f"mpmath {mp.__version__}; sympy {sp.__version__}; numpy {np.__version__}; 80 digits\n"
        "# bound k*eps*scale; scale=|O|+sum|input*dO/dinput|, min one-sided slope; "
        "k=power of two >=max(16,4*numpy error/(eps*scale)); eps=dtype epsilon\n"
        "function\twhat\tcase\targs\to\tscale\tk\n" )
    assert rows.dropped == 0
    data, _ = rows.finish()
    return header + "".join("\t".join(row) + "\n" for row in data)



def main() -> None:
    """Write only this row's two generated data files."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    with mp.workdps(80):
        for dtype, suffix in ((np.float64, ""), (np.float32, "_f32")):
            path = Path(__file__).resolve().parents[2] / "tests" / "data"
            (path / f"fixed_partial_uniform{suffix}.tsv").write_text( generate(dtype, args.date) )


if __name__ == "__main__":
    main()
