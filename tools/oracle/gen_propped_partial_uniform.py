"""Generate partial propped fixtures with independent exact integration (O/S, 80 digits)."""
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
def form(v: list[Any], what: str) -> tuple[Any, ...]:
    """Evaluate the checked ratio/product form, also with numpy scalars."""
    length, a1, a2, w = v[:4]
    x, e, i = v[4:] if what == "at" else (length * 0, length * 0 + 1, length * 0 + 1)
    cut = max(a1, min(a2, x))
    y = [length * 0] * 4
    for lo, hi, before in ((a1, cut, False), (cut, a2, True)):
        if lo == hi:
            continue
        weight = ((hi - lo) / (a2 - a1)) / 6
        for a, coeff in ((lo, 1), (lo + (hi - lo) / 2, 4), (hi, 1)):
            # Exact integral of cubic Green kernels, split at x (not an approximation).
            kernel = list(fm.propped_point_at(None, [length, a, 1, x, 1, 1]))
            al, be = a / length, (length - a) / length
            kernel[0] = be * (2 + al * (1 + be)) / 2 if before else -al * al * (2 + be) / 2
            # Undo the unit-force factors before integrating dimensionless shapes.
            factors = fm.fac_force(1, length, 1, 1)
            for j in range(4):
                y[j] += weight * coeff * (kernel[j] / factors[j])
    if what == "reactions":
        al, be = a1 / length, (length - a1) / length
        ar, br = a2 / length, (length - a2) / length
        mid = a1 + (a2 - a1) / 2
        am, bm = mid / length, (length - mid) / length
        rb = (al * al * (2 + be) + 4 * am * am * (2 + bm) + ar * ar * (2 + br)) / 12
        f = w * (a2 - a1)
        return f * y[0], f * rb, (f * length) * y[1], f * 0
    return tuple(t * f for t, f in zip(y, fm.fac_force(w * (a2-a1), length, e, i), strict=True))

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
        f"# gen_propped_partial_uniform.py 1.0; date {date}; Python {platform.python_version()}; "
        f"mpmath {mp.__version__}; sympy {sp.__version__}; numpy {np.__version__}; 80 digits\n"
        "# bound k*eps*scale; scale=|O|+sum|input*dO/dinput|, min one-sided slope; "
        "k=power of two >=max(16,4*numpy error/(eps*scale)); eps=dtype epsilon\n"
        "function\twhat\tcase\targs\to\tscale\tk\n" )
    rows = []
    configs = [(length, length / 4, length * 3 / 4, 3) for length in fm.SPANS]
    configs += [(1e6, 0, 1e6, -2), (1e-3, 0.0002, 0.001, 0), (12, 6, 6.00001, 1e6)]
    for j, ctor in enumerate(configs):
        c = [float(dtype(t)) for t in ctor]
        length, a1, a2, w = [sp.Rational(t) for t in c]
        sol = exact.solve(exact.Model(length, [(0, "fix"), (length, "pin")],
                                      dists=[(a1, a2, w, w)]))
        x = float(dtype([0, c[1], c[2], c[0], c[0] / 2, c[1], c[2]][j]))
        for what, call in (("reactions", []), ("at", [x, *fm.STIFF[j % 4]])):
            v = c + [float(dtype(t)) for t in call]
            o, scale = values(v, what)
            sy = ( sol.reactions() if not call
                else sol.at(sp.Rational(v[4]), sp.Rational(v[5]) * sp.Rational(v[6])) )
            assert all( abs(ov - mp.mpf(str(sp.N(sv, 85)))) <= mp.mpf("1e-45") * sc
                for ov, sv, sc in zip(o, sy, scale, strict=True) ), (v, o, sy)
            y = form([dtype(t) for t in v], what)
            error = max( ( float(abs(mp.mpf(float(t)) - ov) / sc) / np.finfo(dtype).eps
                    for t, ov, sc in zip(y, o, scale, strict=True) if sc ), default=0 )
            k = 2 ** math.ceil(math.log2(max(16, 4 * error)))
            fields = [ what, ",".join(map(repr, c)) + ";" + (",".join(map(repr, v[4:])) or "-"),
                ",".join(repr(float(t)) for t in o), ",".join(repr(float(t)) for t in scale),
                str(k) ]
            rows.append(fields)
    maximum = float(np.finfo(dtype).max)
    errors = [("new", [0, -1, -1, math.nan], [], "InvalidInput:span"),
        ("new", [1, -1, -1, math.nan], [], "InvalidInput:a1"),
        ("new", [1, 0.5, 0.5, math.nan], [], "InvalidInput:a2"),
        ("new", [1, 0, 1, math.inf], [], "InvalidInput:w"),
        ("at", [2, 0.5, 1.5, 3], [-1, 0, 0], "InvalidInput:x"),
        ("at", [2, 0.5, 1.5, 3], [1, 0, 0], "InvalidInput:e"),
        ("at", [2, 0.5, 1.5, 3], [1, 1, math.nan], "InvalidInput:i"),
        ("reactions", [4, 0, 4, maximum], [], "NoValue"),
        ("at", [4, 0, 4, maximum], [1, 1, 1], "NoValue")]
    rows.extend( [ what, ",".join(map(repr, c)) + ";" + (",".join(map(repr, call)) or "-"),
            "err:" + tag, "-", "-" ] for what, c, call, tag in errors )
    return header + "".join( f"propped_partial_uniform\t{r[0]}\t{j}\t" + "\t".join(r[1:]) + "\n"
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
            (path / f"propped_partial_uniform{suffix}.tsv").write_text(generate(dtype, args.date))
if __name__ == "__main__":
    main()
