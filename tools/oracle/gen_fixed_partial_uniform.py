"""Generate fixed partial uniform data from product kernels and exact integration."""

import argparse
import importlib.util
import math
import platform
import sys
from pathlib import Path
from types import ModuleType
from typing import Any

import numpy as np

mp = importlib.import_module("mpmath")
sp = importlib.import_module("sympy")


def load(name: str) -> ModuleType:
    """Load an oracle sibling without changing the import path."""
    spec = importlib.util.spec_from_file_location(
        name, Path(__file__).with_name(name + ".py")
    )
    assert spec
    assert spec.loader
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


exact = load("exact")
fm = load("formulas")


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
    return (
        b + 2 * a,
        2 * z * a - d,
        -z * (2 * r * a - z * b) / 2,
        -z * z * (2 * r * a + d) / 6,
    )


def form(v: list[Any], what: str) -> tuple[Any, ...]:
    """Evaluate the checked B5 form with mpmath or numpy scalars."""
    span, a1, a2, w = v[:4]
    f = w * (a2 - a1)
    if what == "reactions":
        a, b = (
            right([span, a1, a2, span * 0], "right"),
            right([span, a1, a2, span], "left"),
        )
        return f * a[0], f * b[0], (f * span) * a[1], (f * span) * b[1]
    x, e, i = v[4:]
    y = [span * 0] * 4
    if x < a2:
        p = max(x, a1)
        y = [(a2 - p) / (a2 - a1) * t for t in right([span, p, a2, x], "right")]
    if x > a1:
        q = min(x, a2)
        z = right([span, a1, q, x], "left")
        y = [
            t + sign * ((q - a1) / (a2 - a1)) * u
            for t, u, sign in zip(y, z, (-1, 1, -1, 1), strict=True)
        ]
    return tuple(
        t * factor for t, factor in zip(y, fm.fac_force(f, span, e, i), strict=True)
    )


def values(v: list[float], what: str) -> tuple[list[Any], list[Any]]:
    """Compute route O and B11 one-sided condition scales."""
    args = [mp.mpf(x) for x in v]
    o = list(form(args, what))
    scale = [abs(x) for x in o]
    for j, x in enumerate(args):
        if x == 0:
            continue
        h = abs(x) * mp.mpf("1e-30")
        ds = []
        for sign in (-1, 1):
            shifted = form([*args[:j], x + sign * h, *args[j + 1 :]], what)
            ds.append([(y - z) / (sign * h) for y, z in zip(shifted, o, strict=True)])
        scale = [
            s + abs(x) * min(abs(a), abs(b)) for s, a, b in zip(scale, *ds, strict=True)
        ]
    return o, scale


def generate(dtype: type[np.float64] | type[np.float32], date: str) -> str:
    """Cross-check O/S and derive k from the numpy mirror in each precision."""
    rows = []
    configs = [
        (span, span / 4, 3 * span / 4, (-1) ** j * 3) for j, span in enumerate(fm.SPANS)
    ]
    configs += [(1e6, 0, 1e6, 2), (1e-3, 0, 5e-4, 1), (8, 7, 8, 0), (8, 2, 2.0001, 3)]
    for j, ctor in enumerate(configs):
        c = [float(dtype(t)) for t in ctor]
        span, a1, a2, w = map(sp.Rational, c)
        sol = exact.solve(
            exact.Model(span, [(0, "fix"), (span, "fix")], dists=[(a1, a2, w, w)])
        )
        x = [0, c[1], c[2], c[0], c[0] / 2][j % 5]
        for what, call in (("reactions", []), ("at", [x, *fm.STIFF[j % 4]])):
            v = c + [float(dtype(t)) for t in call]
            o, scale = values(v, what)
            sy = (
                sol.reactions()
                if not call
                else sol.at(sp.Rational(v[4]), sp.Rational(v[5]) * sp.Rational(v[6]))
            )
            assert all(
                abs(ov - mp.mpf(str(sp.N(sv, 85)))) <= mp.mpf("1e-45") * sc
                for ov, sv, sc in zip(o, sy, scale, strict=True)
            ), (v, o, sy)
            y = form([dtype(t) for t in v], what)
            error = max(
                (
                    float(abs(mp.mpf(float(t)) - ov) / sc) / np.finfo(dtype).eps
                    for t, ov, sc in zip(y, o, scale, strict=True)
                    if sc
                ),
                default=0,
            )
            k = 2 ** math.ceil(math.log2(max(16, 4 * error)))
            rows.append(
                (
                    what,
                    c,
                    v[4:],
                    ",".join(repr(float(t)) for t in o),
                    ",".join(repr(float(t)) for t in scale),
                    str(k),
                )
            )
    maximum = float(np.finfo(dtype).max)
    errors = [
        ("new", [0, -1, 0, math.nan], [], "InvalidInput:span"),
        ("new", [1, math.nan, 0, math.nan], [], "InvalidInput:a1"),
        ("new", [1, 0, 2, math.nan], [], "InvalidInput:a2"),
        ("new", [1, 0.5, 0.5, math.nan], [], "InvalidInput:a2"),
        ("new", [1, 0, 1, math.inf], [], "InvalidInput:w"),
        ("at", [1, 0, 1, 3], [-1, 0, 0], "InvalidInput:x"),
        ("at", [1, 0, 1, 3], [0, 0, 0], "InvalidInput:e"),
        ("at", [1, 0, 1, 3], [0, 1, math.nan], "InvalidInput:i"),
        ("reactions", [2, 0, 2, maximum], [], "NoValue"),
        ("at", [2, 0, 2, maximum], [1, 1, 1], "NoValue"),
    ]
    rows.extend(
        (what, c, call, "err:" + tag, "-", "-") for what, c, call, tag in errors
    )
    header = (
        f"# gen_fixed_partial_uniform.py 1.0; date {date}; Python {platform.python_version()}; "
        f"mpmath {mp.__version__}; sympy {sp.__version__}; numpy {np.__version__}; 80 digits\n"
        "# bound k*eps*scale; scale=|O|+sum|input*dO/dinput|, min one-sided slope; "
        "k=power of two >=max(16,4*numpy error/(eps*scale)); eps=dtype epsilon\n"
        "function\twhat\tcase\targs\to\tscale\tk\n"
    )
    return header + "".join(
        f"fixed_partial_uniform\t{what}\t{j}\t"
        + ",".join(map(repr, c))
        + ";"
        + (",".join(map(repr, call)) or "-")
        + f"\t{o}\t{sc}\t{k}\n"
        for j, (what, c, call, o, sc, k) in enumerate(rows, 1)
    )


def main() -> None:
    """Write only this row's two generated data files."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    with mp.workdps(80):
        for dtype, suffix in ((np.float64, ""), (np.float32, "_f32")):
            path = Path(__file__).resolve().parents[2] / "tests" / "data"
            (path / f"fixed_partial_uniform{suffix}.tsv").write_text(
                generate(dtype, args.date)
            )


if __name__ == "__main__":
    main()
