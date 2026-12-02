"""Write tests/data/continuous_extremes.tsv and continuous_extremes_f32.tsv.

Run from the repository root (needs mpmath, sympy and numpy; the gate does not run this file):

    nice -n 10 python -I tools/oracle/gen_continuous_extremes.py --date YYYY-MM-DD

Route O: formulas.continuous_at_value in mpmath at 80 digits, at the span ends, the force position
and the zeros of the shear and the slope (mpmath.findroot). Route S: exact.solve of the whole beam
(no three-moment equation) at the same positions; the generator stops when O and S differ. Only the
rows that formulas.search_extremes in numpy reaches are kept. Columns as tests/fixtures/beams.tsv.
"""

import argparse
import importlib.util
import math
import random
import sys
from pathlib import Path

import mpmath
import numpy
import sympy
from mpmath import mpf

HERE = Path(__file__).resolve().parent


def load(name):
    spec = importlib.util.spec_from_file_location(name, HERE / (name + ".py"))
    mod = importlib.util.module_from_spec(spec)
    sys.modules[name] = mod
    spec.loader.exec_module(mod)
    return mod


exact = load("exact")
fm = load("formulas")

DPS = 80
EPS = {"f64": 2.0**-52, "f32": 2.0**-23}
NPT = {"f64": numpy.float64, "f32": numpy.float32}
K_MIN = 16
FRAC = [0.0, 0.25, 0.5, 1.0 / 3.0, 0.8, 1.0]


def margs(spans, k, x, e, i):
    return [mpf(c) for c in [len(spans)] + [c for s in spans for c in s] + [k, x, e, i]]


def at_o(spans, k, x, e, i):
    """Route O value at x of span k (mpmath inputs)."""
    return fm.continuous_at_value(fm.MP, margs(spans, k, x, e, i))


def parts_scale(spans, k, x, e, i):
    p = fm._cont_at_parts(fm.MP, margs(spans, k, x, e, i))
    return [sum(abs(q[j]) for q in p) for j in (1, 3)]


def zeros(f, lo, hi, n):
    """Zeros of f on [lo, hi]: sign changes of n panels, refined with mpmath.findroot."""
    out = []
    if hi <= lo:
        return out
    xs = [lo + (hi - lo) * j / n for j in range(n + 1)]
    ys = [f(x) for x in xs]
    for j in range(n):
        ya, yb = ys[j], ys[j + 1]
        if ya == 0:
            out.append(xs[j])
        elif ya * yb < 0:
            out.append(mpmath.findroot(f, (xs[j], xs[j + 1]), solver="anderson", tol=mpf(10) ** -60))
    if ys[n] == 0:
        out.append(xs[n])
    return out


def candidates(spans, k, e, i):
    """The positions (mpf) of span k to try, for the moment and for the deflection."""
    L, w, p, a = (mpf(c) for c in spans[k])

    def f(q):
        return lambda x: at_o(spans, k, x, e, i)[q]

    tiny = a * (1 - mpf(10) ** -70)
    pieces = [(mpf(0), tiny), (a, L)] if 0 < a < L else [(mpf(0), L)]
    mx = [mpf(0), L, a]
    for lo, hi in pieces:
        mx += zeros(f(0), lo, hi, 8)
    return mx, zeros(f(2), mpf(0), L, 128)


def exact_at(sol, pos, k, x, ei, length):
    if x == length:
        return sol.at_left(pos[k + 1], ei)
    return sol.at(pos[k] + x, ei)


def reference(spans, e, i):
    """Per span: [(|moment|, x, moment, scale), (|deflection|, x, deflection, scale)], or None."""
    res = []
    sol, pos = fm._cont_model([tuple(s) for s in spans])
    Q = sympy.Rational
    ei = Q(e) * Q(i)
    for k, s in enumerate(spans):
        mx, dx = candidates(spans, k, e, i)
        best = []
        for q, xs in ((1, mx), (3, dx)):
            cand = []
            for x in xs:
                x = mpf(float(x))
                o = at_o(spans, k, x, e, i)
                sv = exact_at(sol, pos, k, Q(float(x)), ei, Q(s[0]))
                s_q = mpf(sv[q].p) / mpf(sv[q].q)
                scale = parts_scale(spans, k, x, e, i)[0 if q == 1 else 1]
                if abs(o[q] - s_q) > mpf(10) ** -40 * (scale + 1):
                    raise SystemExit("route O and S differ: %s span %d x %s item %d: %s %s" % (spans, k, x, q, o[q], s_q))
                cand.append((abs(o[q]), x, o[q], scale))
            cand.sort(key=lambda c: (-c[0], c[1]))
            if not cand or cand[0][0] == 0:
                return None
            tie = len(cand) > 1 and cand[1][1] != cand[0][1]
            if tie and abs(cand[0][0] - cand[1][0]) < mpf(10) ** -9 * cand[0][0]:
                return None
            best.append(cand[0])
        res.append(best)
    return res


def make_cases(rng):
    cases = []
    for load_type in ("uniform", "point", "uplift"):
        for q in range(26):
            n = (1, 2, 3, 5)[q % 4]
            spans = []
            for _ in range(n):
                length = rng.choice([1.0, 2.5, 4.0, 6.0, 10.0, round(rng.uniform(1.0, 12.0), 3)])
                w = p = a = 0.0
                if load_type == "uniform" or (load_type == "uplift" and rng.random() < 0.7):
                    w = round(rng.uniform(0.5, 20.0), 3)
                if load_type in ("point", "uplift") and rng.random() < 0.8:
                    p = round(rng.uniform(1.0, 50.0), 3)
                    if load_type == "uplift" and rng.random() < 0.5:
                        p = -p
                    a = length * rng.choice(FRAC)
                    if a != length and rng.random() < 0.5:
                        a = round(rng.uniform(0.0, length), 3)
                spans.append((length, w, p, a))
            if load_type == "uniform" and all(s[1] == 0 for s in spans):
                spans[0] = (spans[0][0], 5.0, 0.0, 0.0)
            if load_type == "point" and all(s[2] == 0 for s in spans):
                spans[0] = (spans[0][0], 0.0, 12.0, spans[0][0] * 0.4)
            if load_type == "uplift" and all(s[2] >= 0 for s in spans):
                spans[-1] = (spans[-1][0], spans[-1][1], -9.0, spans[-1][0] * 0.5)
            e, i = fm.STIFF[q % 4]
            cases.append((load_type, spans, e, i))
    return cases


def row_args(spans, e, i):
    inner = ",".join(repr(float(c)) for s in spans for c in s)
    return str(len(spans)) + ("," + inner if inner else "") + ";" + repr(float(e)) + "," + repr(float(i))


def numpy_search(spans, e, i, kind):
    t = NPT[kind]
    out = []
    pre = [t(len(spans))] + [t(c) for sp in spans for c in sp]
    for k, s in enumerate(spans):

        def at(x, k=k):
            return fm.continuous_at_value(fm.NP(t), pre + [t(k), x, t(e), t(i)])

        out.append(fm.search_extremes(t, at, t(s[0]), []))
    return out


def fmt(vals):
    return ",".join(repr(float(v)) for v in vals)


def build(kind, cases):
    t = NPT[kind]
    rows, dropped = [], 0
    for load_type, spans, e, i in cases:
        spans = [tuple(float(t(c)) for c in s) for s in spans]
        e, i = float(t(e)), float(t(i))
        ref = reference(spans, mpf(e), mpf(i))
        if ref is None:
            dropped += 1
            continue
        ys = numpy_search(spans, e, i, kind)
        o, sc, worst = [], [], 0.0
        for s, r, y in zip(spans, ref, ys):
            (_, mxx, mv, ms), (_, dxx, dv, ds) = r
            xs = 16 * mpf(s[0])
            for ov, yv, scale in ((mv, y[0], ms), (mxx, y[1], xs), (dv, y[2], ds), (dxx, y[3], xs)):
                err = abs(mpf(float(yv)) - ov) / (mpf(EPS[kind]) * scale)
                worst = max(worst, float(err))
            o += [mv, mxx, dv, dxx]
            sc += [ms, xs, ds, xs]
        if worst > 64:
            dropped += 1
            continue
        k = K_MIN
        while k < 8 * worst:
            k *= 2
        rows.append((load_type, row_args(spans, e, i), fmt(o), fmt(sc), str(k)))
    return rows, dropped


def errors():
    ok = [(4.0, 3.0, 0.0, 0.0)]
    bad = [
        ([], 1.0, 1.0, "InvalidInput:spans"),
        ([(0.0, 1.0, 0.0, 0.0)], 1.0, 1.0, "InvalidInput:spans"),
        (ok + [(4.0, math.nan, 0.0, 0.0)], 1.0, 1.0, "InvalidInput:spans"),
        (ok + [(4.0, 1.0, 2.0, 5.0)], 1.0, 1.0, "InvalidInput:spans"),
        (ok * 2, 0.0, 1.0, "InvalidInput:e"),
        (ok * 2, 1.0, math.nan, "InvalidInput:i"),
    ]
    return [("error", row_args(s, e, i), "err:" + tag, "-", "-") for s, e, i, tag in bad]


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    ap.add_argument("--out", default="tests/data")
    args = ap.parse_args()
    mpmath.mp.dps = DPS
    Path(args.out).mkdir(parents=True, exist_ok=True)
    versions = "python %s; mpmath %s; sympy %s; numpy %s; date %s" % (
        sys.version.split()[0], mpmath.__version__, sympy.__version__, numpy.__version__, args.date)
    for kind, name in (("f64", "continuous_extremes.tsv"), ("f32", "continuous_extremes_f32.tsv")):
        rows, dropped = build(kind, make_cases(random.Random(20261201)))
        rows += errors()
        with open(Path(args.out) / name, "w", encoding="utf-8", newline="\n") as fh:
            fh.write("# generator: tools/oracle/gen_continuous_extremes.py 1.0; %s\n" % versions)
            fh.write("# file: %s reference values; %d rows; route O: formulas.continuous_at_value in mpmath at "
                     "%d digits at the span ends, the force position and the zeros of shear and slope; route S: "
                     "exact.solve of the whole beam agrees within 1e-40 of the scale\n" % (kind, len(rows), DPS))
            fh.write("# args: N, then length, w, p, a of each span; then ';' and e, i\n")
            fh.write("# o: for each span: moment value, moment x, deflection value, deflection x (x from the "
                     "left support of the span); or err:<Kind>[:<input name>]\n")
            fh.write("# scale: value: sum of the absolute terms of the three simple-span parts; x: 16 * length\n")
            fh.write("# k: a power of two, at least 8 times the largest error of the numpy %s search "
                     "(formulas.search_extremes), at least %d\n" % (kind, K_MIN))
            fh.write("# rows left out (a tie, a zero value, or the numpy search does not reach it): %d\n" % dropped)
            fh.write("function\twhat\tcase\targs\to\tscale\tk\n")
            for n, (lt, a, o, sc, k) in enumerate(rows, 1):
                fh.write("continuous_extremes\t%s\t%d\t%s\t%s\t%s\t%s\n" % (lt, n, a, o, sc, k))


main()
