"""Generate both-overhang fixtures with independent exact integration (O/S, 80 digits)."""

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


def load(name: str) -> ModuleType:
    """Load a sibling without changing the import path."""
    spec = importlib.util.spec_from_file_location(
        name, Path(__file__).with_name(name + ".py")
    )
    assert spec and spec.loader
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


exact = load("exact")
fm = load("formulas")


def form(v: list[mp.mpf], what: str) -> tuple[mp.mpf, ...]:
    """Evaluate the checked ratio/product form, also with numpy scalars."""
    left, s, right, w = v[:4]
    total = left + s + right
    if what == "reactions":
        fa = w * total * ((s + (left - right)) / s / 2)
        return fa, w * total - fa, w * 0, w * 0
    x, e, i = v[4:]
    a, b = left / s, right / s
    a2, b2 = a * a, b * b
    if x < left:
        z, q = (left - x) / s, x / s
        ta = (-1 + 4 * a2 + 2 * b2) / 24
        y = (
            -q,
            -q * q / 2,
            ta + z * (a2 + a * q + q * q) / 6,
            -z * ta - z * z * (3 * a2 + 2 * a * q + q * q) / 24,
        )
    elif x < left + s or (right == 0 and x == total):
        u, r = (x - left) / s, (left + s - x) / s
        q = u * r
        y = (
            (r - u + (a - b) * (a + b)) / 2,
            (q - a2 * r - b2 * u) / 2,
            (
                -(r - u) * (1 + 2 * q)
                + 2 * a2 * (3 * r * r - 1)
                + 2 * b2 * (1 - 3 * u * u)
            )
            / 24,
            -q * (1 + q - 2 * a2 * (1 + r) - 2 * b2 * (1 + u)) / 24,
        )
    else:
        z, q = (x - (left + s)) / s, (right - (x - (left + s))) / s
        tb = (1 - 2 * a2 - 4 * b2) / 24
        y = (
            q,
            -q * q / 2,
            tb - z * (b2 + b * q + q * q) / 6,
            z * tb - z * z * (3 * b2 + 2 * b * q + q * q) / 24,
        )
    return tuple(t * f for t, f in zip(y, fm.fac_force(w * s, s, e, i), strict=True))


def values(v: list[float], what: str) -> tuple[list[mp.mpf], list[mp.mpf]]:
    """Compute O and the B11 componentwise one-sided condition scale."""
    args = [mp.mpf(x) for x in v]
    o = list(form(args, what))
    scale = [abs(x) for x in o]
    for j, x in enumerate(args):
        if x == 0:
            continue
        h = abs(x) * mp.mpf("1e-30")
        ds = []
        for sign in (-1, 1):
            perturbed = args.copy()
            perturbed[j] += sign * h
            ds.append(
                [
                    (y - z) / (sign * h)
                    for y, z in zip(form(perturbed, what), o, strict=True)
                ]
            )
        scale = [
            s + abs(x) * min(abs(a), abs(b)) for s, a, b in zip(scale, *ds, strict=True)
        ]
    return o, scale


def generate(dtype: type[np.float64] | type[np.float32], date: str) -> str:
    """Check O against S and select k from the numpy mirror."""
    header = (
        f"# gen_overhang_both.py 1.0; date {date}; Python {platform.python_version()}; "
        f"mpmath {mp.__version__}; sympy {sp.__version__}; numpy {np.__version__}; 80 digits\n"
        "# bound: k * eps * scale; scale = |O| + sum |input*dO/dinput|, smaller one-sided derivative\n"
        "# k = power of two >= max(16, 4 * numpy error/(eps*scale)); eps = dtype epsilon\n"
        "function\twhat\tcase\targs\to\tscale\tk\n"
    )
    rows = []
    configs = [
        (a * s, s, b * s, (-2.0, 0.0, 3.0)[j % 3])
        for j, s in enumerate(fm.SPANS)
        for a, b in ((0, 0), (0, 0.25), (0.5, 0), (0.25, 0.5))
    ]
    configs += [(2, 6, 1, 3), (4, 2, 4, -3), (1e6, 1e6, 1e6, 2), (1e-3, 1e-3, 0, 1)]
    for j, ctor in enumerate(configs):
        c = [float(dtype(x)) for x in ctor]
        a, s, b, w = [sp.Rational(x) for x in c]
        sol = exact.solve(
            exact.Model(
                a + s + b, [(a, "pin"), (a + s, "pin")], dists=[(0, a + s + b, w, w)]
            )
        )
        # Each configuration contributes a reaction and an end/support/interior sample.
        points = [0, c[0], c[0] + c[1], sum(c[:3]), sum(c[:3]) / 2]
        x = float(dtype(points[j % len(points)]))
        if j == 16:
            x = float(np.nextafter(dtype(c[0]), dtype(-math.inf)))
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
            fields = [
                what,
                ",".join(map(repr, c)) + ";" + (",".join(map(repr, v[4:])) or "-"),
                ",".join(repr(float(t)) for t in o),
                ",".join(repr(float(t)) for t in scale),
                str(k),
            ]
            rows.append(fields)
    maximum = float(np.finfo(dtype).max)
    errors = [
        ("new", [-1, 0, -1, math.nan], [], "InvalidInput:left"),
        ("new", [0, 0, -1, math.nan], [], "InvalidInput:span"),
        ("new", [0, 1, -1, math.nan], [], "InvalidInput:right"),
        ("new", [0, 1, 0, math.inf], [], "InvalidInput:w"),
        ("at", [1, 2, 1, 3], [-1, 0, 0], "InvalidInput:x"),
        ("at", [1, 2, 1, 3], [1, 0, 0], "InvalidInput:e"),
        ("at", [1, 2, 1, 3], [1, 1, math.nan], "InvalidInput:i"),
        ("reactions", [0, 2, 0, maximum], [], "NoValue"),
        ("at", [0, 2, 0, maximum], [1, 1, 1], "NoValue"),
    ]
    rows.extend(
        [
            what,
            ",".join(map(repr, c)) + ";" + (",".join(map(repr, call)) or "-"),
            "err:" + tag,
            "-",
            "-",
        ]
        for what, c, call, tag in errors
    )
    return header + "".join(
        f"overhang_both_uniform\t{r[0]}\t{j}\t" + "\t".join(r[1:]) + "\n"
        for j, r in enumerate(rows, 1)
    )


def main() -> None:
    """Write only the two data files of this row."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    mp.mp.dps = 80
    for dtype, suffix in ((np.float64, ""), (np.float32, "_f32")):
        path = Path(__file__).resolve().parents[2] / "tests" / "data"
        path.mkdir(exist_ok=True)
        (path / f"overhang_both_uniform{suffix}.tsv").write_text(
            generate(dtype, args.date)
        )


if __name__ == "__main__":
    main()
