"""Reference values for src/stiffness.rs (mpmath, 80 digits), written to tests/data/stiffness.tsv.

The route does not use the stiffness method. Each span has the unknowns V0, M0, E I slope(0) and
E I deflection(0) at its left end. The load terms are integrals (mpmath.quad) of the loads, and one
dense system holds the continuity, support and equilibrium conditions of all nodes.
Run: python3 -I tools/oracle/gen_stiffness.py
"""
import importlib
from pathlib import Path
from typing import Any

mp = importlib.import_module("mpmath")
mp.mp.dps = 80

# name, supports (F free, P pinned, X fixed), spans: (length, e, i, loads)
CASES = [
    ("two_equal_uniform", "PPP", [(4, 1, 1, [("D", 0, 4, 3, 3)])] * 2),
    ("unequal_mixed", "PPPP", [
        (5, 200, 3, [("P", 2, 10)]),
        (3, 200, 1, [("D", 0.5, 2.5, 2, 6)]),
        (7, 70, 4, [("C", 3, 12), ("P", 7, 4), ("D", 0, 7, 1.5, 1.5)]),
    ]),
    ("fixed_ends", "XPX", [(6, 210, 2, [("P", 1, 8), ("C", 6, 5)]), (2, 210, 2, [("P", 0, 3)])]),
    ("overhangs", "FPPF", [
        (1.5, 30, 2, [("P", 0, 5)]),
        (6, 30, 2, [("D", 1, 5, 4, 0)]),
        (2, 30, 2, [("D", 0, 2, 2, 2), ("C", 2, -3)]),
    ]),
    ("cantilever_two_parts", "XFF", [(2, 10, 1, [("P", 2, 1)]), (3, 10, 5, [("P", 3, 2)])]),
    ("interior_fixed_and_hanger", "PXFP", [
        (4, 1, 8, [("D", 0, 4, -1, 2)]),
        (2, 1, 8, [("C", 0, 7)]),
        (5, 1, 2, [("P", 4, 9)]),
    ]),
]

# A linear expression of the four unknowns of one span: coefficients and a constant.
Row = tuple[list[Any], Any]


def terms(loads: list[tuple[Any, ...]], x: mp.mpf) -> list[Any]:
    """Return the load sums LV, LM, LT, LD at x (a load at x counts)."""
    out = [mp.mpf(0)] * 4
    for load in loads:
        kind, a = load[0], mp.mpf(load[1])
        if x < a:
            continue
        for n in range(4):
            if kind == "P":
                out[n] += load[2] * (x - a) ** n / mp.factorial(n)
            elif kind == "C" and n > 0:
                out[n] -= load[2] * (x - a) ** (n - 1) / mp.factorial(n - 1)
            elif kind == "D":
                a2, w1, w2 = (mp.mpf(t) for t in load[2:])
                out[n] += mp.quad(
                    lambda s, a=a, a2=a2, w1=w1, w2=w2, n=n: (w1 + (w2 - w1) * (s - a) / (a2 - a))
                    * (x - s) ** n / mp.factorial(n),
                    [a, min(x, a2)],
                )
    return out


def rows_at(x: mp.mpf, loads: list[tuple[Any, ...]], ei: mp.mpf) -> list[Row]:
    """Return V, M, slope and deflection at x."""
    lv, lm, lt, ld = terms(loads, x)
    return [
        ([1, 0, 0, 0], -lv),
        ([x, 1, 0, 0], -lm),
        ([x**2 / 2 / ei, x / ei, 1 / ei, 0], -lt / ei),
        ([x**3 / 6 / ei, x**2 / 2 / ei, x / ei, 1 / ei], -ld / ei),
    ]


def node_equations(kind: str, left: list[tuple[int, list[Row]]],
                   right: list[tuple[int, list[Row]]]) -> list[list[tuple[int, Row, int]]]:
    """Return the equations of one node; left and right hold at most one adjacent span."""
    equations = []
    # deflection (index 3) with force (0); slope (2) with moment (1)
    for dof, force, fixed in ((3, 0, kind != "F"), (2, 1, kind == "X")):
        parts = [(span, rows[dof], 1) for span, rows in left]
        parts += [(span, rows[dof], -1) for span, rows in right]
        if fixed:
            equations += [[part] for part in parts]
            continue
        if left and right:
            equations.append(parts)
        equations.append([(span, rows[force], -1) for span, rows in left]
                         + [(span, rows[force], 1) for span, rows in right])
    return equations


def solve(supports: str, spans: list[tuple[Any, ...]]) -> mp.matrix:
    """Return the four unknowns of each span."""
    n = len(spans)
    ends = [(k, rows_at(mp.mpf(s[0]), s[3], mp.mpf(s[1]) * s[2])) for k, s in enumerate(spans)]
    starts = [(k, rows_at(mp.mpf(0), [], mp.mpf(s[1]) * s[2])) for k, s in enumerate(spans)]
    equations = []
    for q, kind in enumerate(supports):
        equations += node_equations(kind, ends[max(q - 1, 0):q], starts[q:q + 1])
    assert len(equations) == 4 * n, len(equations)
    a, b = mp.zeros(4 * n), mp.zeros(4 * n, 1)
    for row, parts in enumerate(equations):
        for span, (coef, const), sign in parts:
            for j in range(4):
                a[row, 4 * span + j] += sign * coef[j]
            b[row] -= sign * const
    return mp.lu_solve(a, b)


def number(v: mp.mpf) -> str:
    """Format 17 significant digits; rounding noise of the 80-digit solve becomes 0."""
    return mp.nstr(v if abs(v) > mp.mpf("1e-60") else mp.mpf(0), 17)


def main() -> None:
    """Write the case definitions (C rows) and the values (V rows)."""
    lines = [f"# gen_stiffness.py 1.0; mpmath {mp.__version__}; 80 digits"]
    for name, supports, spans in CASES:
        text = ";".join(
            ":".join([str(s[0]), str(s[1]), str(s[2]),
                      "|".join(",".join(map(str, t)) for t in s[3])])
            for s in spans
        )
        lines.append(f"C\t{name}\t{supports}\t{text}")
        u = solve(supports, spans)
        for k, (length, e, i, loads) in enumerate(spans):
            for f in (0, 0.25, 0.5, 0.77, 1):
                x = float(length * f)
                values = [
                    sum(c * u[4 * k + j] for j, c in enumerate(coef)) + const
                    for coef, const in rows_at(mp.mpf(x), loads, mp.mpf(e) * i)
                ]
                lines.append("\t".join(["V", name, str(k), repr(x), *map(number, values)]))
    out = Path(__file__).resolve().parents[2] / "tests" / "data" / "stiffness.tsv"
    out.write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
