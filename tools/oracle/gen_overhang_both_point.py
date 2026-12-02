"""Generate both-overhang fixtures with independent exact integration (O/S, 80 digits)."""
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
    """Load a sibling without changing the import path."""
    spec = importlib.util.spec_from_file_location(name, Path(__file__).with_name(name + ".py"))
    assert spec
    assert spec.loader
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module
exact = load("exact")
fm = load("formulas")
def overhang(v: list[Any]) -> tuple[Any, ...]:
    """Integrate an overhang point load from the supports outward."""
    left, s, _, a, p, x = v[:6]
    end = left + s
    flip = a < left
    xx, aa, bb, load = (-x, -end, -left, -a) if flip else (x, left, end, a)
    g, u, r = (load - bb) / s, (xx - aa) / s, (bb - xx) / s
    if xx < aa:
        m, t = p * 0, g / 6
        d = u * t
    elif xx < bb:
        m, t = -g * u, g * (1 - 3 * u * u) / 6
        d = g * u * r * (1 + u) / 6
    elif xx <= load:
        z, q = (xx - bb) / s, (load - xx) / s
        m, t = -q, -g / 3 - z * (g + q) / 2
        d = -z * (2 * g + z * (2 * g + q)) / 6
    else:
        m, t = p * 0, -g / 3 - g * g / 2
        d = -g * g * (1 + g) / 3 + ((xx - load) / s) * t
    if flip:
        t = -t
    return m, t, d
def form(v: list[Any], what: str) -> tuple[Any, ...]:
    """Evaluate support-relative products without dimensional length powers."""
    left, s, right, a, p = v[:5]
    end, total = left + s, left + s + right
    ra, rb = (end - a) / s, (a - left) / s
    if what == "reactions":
        return p * ra, p * rb, p * 0, p * 0
    x, e, i = v[5:]
    shear = (ra if x >= left else 0) - (1 if x >= a else 0)
    if x >= end:
        shear = 0 if x >= a else 1
    if x == total and end == total:
        shear = -rb
    if left <= a <= end:
        alpha, beta = (a - left) / s, (end - a) / s
        u, r = (x - left) / s, (end - x) / s
        if x < left:
            m, t = p * 0, -beta * alpha * (1 + beta) / 6
            d = u * t
        elif x > end:
            m, t = p * 0, alpha * beta * (1 + alpha) / 6
            d = -r * t
        elif x < a:
            m, t = beta * u, -beta * (alpha * (1 + beta) - 3 * u * u) / 6
            d = -beta * u * (((a - x) / s) * (alpha + u) + 2 * alpha * beta) / 6
        else:
            m, t = alpha * r, alpha * (beta * (1 + alpha) - 3 * r * r) / 6
            d = -alpha * r * (((x - a) / s) * (beta + r) + 2 * alpha * beta) / 6
    else:
        m, t, d = overhang(v)
    return tuple(t * f for t, f in zip((shear, m, t, d), fm.fac_force(p, s, e, i), strict=True))
def values(v: list[float], what: str) -> tuple[list[Any], list[Any]]:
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
            shifted = form([*args[:j], x + sign * h, *args[j + 1:]], what)
            ds.append([(y - z) / (sign * h) for y, z in zip(shifted, o, strict=True)])
        scale = [s + abs(x) * min(abs(a), abs(b)) for s, a, b in zip(scale, *ds, strict=True)]
    return o, scale
def generate(dtype: type[np.float64] | type[np.float32], date: str) -> str:
    """Check O against S and select k from the numpy mirror."""
    header = (
        f"# gen_overhang_both_point.py 1.0; date {date}; Python {platform.python_version()}; "
        f"mpmath {mp.__version__}; sympy {sp.__version__}; numpy {np.__version__}; 80 digits\n"
        "# bound k*eps*scale; scale=|O|+sum|input*dO/dinput|, min one-sided slope; "
        "k=power of two >=max(16,4*numpy error/(eps*scale)); eps=dtype epsilon\n"
        "function\twhat\tcase\targs\to\tscale\tk\n" )
    rows = []
    configs = [(0, 1, 0, 0.5, 3), (0.925, 3.7, 0, 0, -2),
        (6, 12, 3, 21, 3), (62.5, 250, 125, 125, 3),
        (2, 6, 1, 2, 3), (2, 6, 1, 8, 3),
        (1e6, 1e6, 1e6, 0.5e6, 2), (0, 1e-3, 1e-3, 1.5e-3, 1)]
    for j, ctor in enumerate(configs):
        c = [float(dtype(x)) for x in ctor]
        left, s, right, a, p = [sp.Rational(x) for x in c]
        sol = exact.solve(exact.Model(left + s + right,
            [(left, "pin"), (left + s, "pin")], forces=[(a, p)]))
        points = [0, c[3], c[0] + c[1], sum(c[:3])]
        for what, call in (("reactions", []), ("at", [points[j % 4], *fm.STIFF[j % 4]])):
            v = c + [float(dtype(t)) for t in call]
            o, scale = values(v, what)
            sy = ( sol.reactions() if not call
                else sol.at(sp.Rational(v[5]), sp.Rational(v[6]) * sp.Rational(v[7])) )
            assert all( abs(ov - mp.mpf(str(sp.N(sv, 85)))) <= mp.mpf("1e-45") * sc
                for ov, sv, sc in zip(o, sy, scale, strict=True) ), (v, o, sy)
            y = form([dtype(t) for t in v], what)
            error = max( ( float(abs(mp.mpf(float(t)) - ov) / sc) / np.finfo(dtype).eps
                    for t, ov, sc in zip(y, o, scale, strict=True) if sc ), default=0 )
            k = 2 ** math.ceil(math.log2(max(16, 4 * error)))
            fields = [ what, ",".join(map(repr, c)) + ";" + (",".join(map(repr, v[5:])) or "-"),
                ",".join(repr(float(t)) for t in o), ",".join(repr(float(t)) for t in scale),
                str(k) ]
            rows.append(fields)
    maximum = float(np.finfo(dtype).max)
    errors = [("new", [-1, 0, -1, -1, math.nan], [], "InvalidInput:left"),
        ("new", [0, 0, -1, -1, math.nan], [], "InvalidInput:span"),
        ("new", [0, 1, -1, -1, math.nan], [], "InvalidInput:right"),
        ("new", [0, 1, 0, 2, math.nan], [], "InvalidInput:a"),
        ("new", [0, 1, 0, 0, math.inf], [], "InvalidInput:p"),
        ("at", [1, 2, 1, 3, 3], [-1, 0, 0], "InvalidInput:x"),
        ("at", [1, 2, 1, 3, 3], [1, 0, 0], "InvalidInput:e"),
        ("at", [1, 2, 1, 3, 3], [1, 1, math.nan], "InvalidInput:i"),
        ("reactions", [0, 1, 2, 3, maximum], [], "NoValue"),
        ("at", [0, 2, 0, 1, maximum], [1, 1, 1], "NoValue")]
    rows.extend( [ what, ",".join(map(repr, c)) + ";" + (",".join(map(repr, call)) or "-"),
            "err:" + tag, "-", "-" ] for what, c, call, tag in errors )
    return header + "".join( f"overhang_both_point\t{r[0]}\t{j}\t" + "\t".join(r[1:]) + "\n"
        for j, r in enumerate(rows, 1) )
def main() -> None:
    """Write only the two data files of this row."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    with mp.workdps(80):
        for dtype, suffix in ((np.float64, ""), (np.float32, "_f32")):
            path = Path(__file__).resolve().parents[2] / "tests" / "data"
            path.mkdir(exist_ok=True)
            (path / f"overhang_both_point{suffix}.tsv").write_text(generate(dtype, args.date))
if __name__ == "__main__":
    main()
