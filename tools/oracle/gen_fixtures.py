"""Write the fixtures of tests/fixtures/ and their MANIFEST.

Run from the repository root (needs mpmath, sympy and numpy; the gate does not run this file):

    nice -n 10 python3 -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD

Route O: the closed form of each function (tools/oracle/formulas.py) in mpmath at DPS digits.
Route S: an independent calculation that does not use a closed form: exact piecewise
integration of the load with sympy rationals (load to shear to moment, then M twice more,
constants from the support conditions; tools/oracle/exact.py). The generator stops when O
and S differ. Route X: a coarse double precision check in numpy (finite differences of the
closed-form deflection give back M / (E I) and V / (E I)). The scale and the tolerance factor
k of each row are defined in RULES below. There is no independent package route.
"""

from __future__ import annotations

import argparse
import hashlib
import itertools
import json
import math
import os
import sys
import warnings
from pathlib import Path
from typing import TYPE_CHECKING

sys.path.insert(0, str(Path(__file__).resolve().parent))

import exact
import formulas as fm
import mpmath
import numpy as np
import sympy
from mpmath import mpf

if TYPE_CHECKING:
    from collections.abc import Callable, Iterable

GENERATOR_VERSION = "1.0"
DPS = 80
EPS = {"f64": 2.0**-52, "f32": 2.0**-23}
FMAX = {"f64": sys.float_info.max, "f32": float(np.finfo(np.float32).max)}
FMIN = {"f64": sys.float_info.min, "f32": float(np.finfo(np.float32).tiny)}
NPT = {"f64": np.float64, "f32": np.float32}
MARGIN = 2.0**20
K_MIN = 16
K_MAX = 2**16
POSITION_FACTOR = 16
H = mpf(10) ** -30
COLUMNS = ["function", "what", "case", "args", "o", "scale", "k"]
RULES = [
    (
        "function: the spec name (spec/<function>.yaml); what: new (the "
        "constructor), reactions, at, "
        "extremes (a beam type), or value (a plain function)"
    ),
    (
        "args: the constructor inputs, then ';', then the call inputs (at: "
        "x, e, i; extremes: e, i; "
        "'-': none), comma-separated, in the order of the spec field "
        "`args`; the f32 file holds the "
        "inputs rounded to float32, written as their exact value"
    ),
    (
        "o: the route O value rounded to the nearest binary64 value, comma-separated (reactions: "
        "force_a, force_b, moment_a, moment_b; at: shear, moment, slope, "
        "deflection; extremes: moment "
        "value, moment x, deflection value, deflection x); or "
        "err:<Kind>[:<input name>] (the function "
        "must return that error)"
    ),
    (
        "scale: one value for each element of o. A closed-form function: "
        "|o| plus the sum over the float "
        "inputs of |input * d o / d input| (the smaller of the two "
        "one-sided difference quotients, so a "
        "jump at a load point does not count). The engine (loaded_beam, loaded_beam_supports) and "
        "continuous_at: the sum of the absolute values of the terms of the "
        "spec formula. A position of an "
        f"extreme value: {POSITION_FACTOR} times the larger of 2 |x| and "
        f"(the scale of the shear or slope "
        "at the position divided by its derivative there); at a load point or an end: "
        f"{POSITION_FACTOR} times 2 |x|; 'inf': the position is not "
        f"compared (two positions have the "
        "same largest value)"
    ),
    (
        "route O check: |y - o| <= k * eps * scale for each element; eps = "
        "2^-52 (f64 file) or 2^-23 "
        "(f32 file); a scale of 0 means that the value is exactly 0"
    ),
    (
        f"k (per function, what and file): a power of two, at least 4 "
        f"times the largest error of the "
        f"numpy float evaluation of the form of the spec in this type, at "
        f"least {K_MIN}; for extremes "
        f"the closed form of the type (where one exists) and the bounded search of "
        f"spec/search_extremes.yaml are both evaluated"
    ),
    (
        "rows left out: a nonzero element of o or of the float evaluation outside [2^20 * smallest "
        "normal, largest / 2^20] of the type; an extreme value where two "
        "candidates of opposite sign "
        "agree within 1e-9"
    ),
]


def fmt(v: fm.Scalar) -> str:
    """Format a scalar as its binary64 representation."""
    return repr(float(v))


def to_type(v: fm.Scalar, kind: str) -> float:
    """Round a scalar to the fixture input type."""
    return float(np.float32(v)) if kind == "f32" else float(v)


def nxt(v: fm.Scalar, *, up: bool, kind: str) -> float:
    """Return the adjacent value in the requested direction and type."""
    t = NPT[kind]
    return float(np.nextafter(t(v), t(math.inf if up else -math.inf)))


def pow2ceil(v: fm.Scalar) -> int:
    """Return the smallest power of two at least as large as the input."""
    return 1 if v <= 1 else 2 ** math.ceil(math.log2(v))


def rat_mpf(r: sympy.Rational) -> mpf:
    """Convert an exact rational to the current mpmath precision."""
    r = sympy.Rational(r)
    return mpf(int(r.p)) / mpf(int(r.q))


def dense_grid(values: list[float], density: int) -> list[float]:
    """Keep seed points and distribute extra points over their interior intervals."""
    if density == 1 or len(values) < 2:
        return values
    out = list(values)
    extra, remainder = divmod((density - 1) * len(values), len(values) - 1)
    for j, (a, b) in enumerate(itertools.pairwise(values)):
        count = extra + (j < remainder)
        out.extend(a + (b - a) * q / (count + 1) for q in range(1, count + 1))
    return sorted(set(out))


def dense_configs(
    configs: list[list[float]], density: int, discrete: Iterable[int] = ()
) -> list[list[float]]:
    """Refine compatible finite numeric rows, preserving discrete fields and seed rows."""
    if density == 1:
        return configs
    groups = {}
    for row in configs:
        if not all(math.isfinite(v) for v in row):
            continue
        key = (len(row), tuple((q, row[q]) for q in discrete if q < len(row)))
        groups.setdefault(key, []).append(row)
    out = list(configs)
    for group in groups.values():
        # Interpolate whole rows with one parameter, rather than a Cartesian product.
        for t in dense_grid(list(range(len(group))), density):
            if int(t) == t:
                continue
            j = int(t)
            a, b = group[j], group[j + 1]
            out.append([av + (bv - av) * (t - j) for av, bv in zip(a, b, strict=True)])
    return out


# ---- scale by one-sided difference quotients ------------------------------------------------


def cond_scale(
    f: Callable[[fm.Values], fm.Values], vals: fm.Values, want_d: int | None = None
) -> tuple[fm.Values, list[fm.Scalar], list[fm.Scalar] | None]:
    """f(list of mpf) -> tuple of mpf. Returns (o, scale, d o / d vals[want_d])."""
    o = f(vals)
    sc = [abs(v) for v in o]
    dx = None
    for j, v in enumerate(vals):
        if v == 0 and j != want_d:
            continue
        h = (abs(v) if v != 0 else mpf(1)) * H
        ds = []
        for sgn in (1, -1):
            w = list(vals)
            w[j] = v + sgn * h
            r = f(w)
            ds.append([(rv - ov) / (sgn * h) for rv, ov in zip(r, o, strict=True)])
        best = [min(ds[0][q], ds[1][q], key=abs) for q in range(len(o))]
        if j == want_d:
            dx = best
        for q in range(len(o)):
            sc[q] += abs(v) * abs(best[q])
    return o, sc, dx


# ---- rows -----------------------------------------------------------------------------------


class Rows:
    """Collect the rows of one file, then set k per (function, what)."""

    def __init__(self, kind: str) -> None:
        """Initialize counters for one fixture scalar type."""
        self.kind = kind
        self.rows = []
        self.err = {}
        self.dropped = 0
        self.mixed = 0
        self.case = {}
        self.worst = {}

    def _case(self, function: str) -> int:
        self.case[function] = self.case.get(function, 0) + 1
        return self.case[function]

    def error(self, function: str, what: str, ctor: fm.Values, call: fm.Values, tag: str) -> None:
        """Append an expected input or computation error."""
        self.rows.append([function, what, self._case(function), ctor, call, "err:" + tag, None])

    def value(
        self,
        function: str,
        what: str,
        ctor: fm.Values,
        call: fm.Values,
        *evaluation: fm.Values | None,
    ) -> bool:
        """Append a value from positional reference, scale, and optional numpy evaluation lists."""
        o, scale, y = evaluation
        assert o is not None
        assert scale is not None
        kind = self.kind
        lo, hi = FMIN[kind] * MARGIN, FMAX[kind] / MARGIN
        ys = [float(v) for v in y] if y is not None else []
        for v in [float(abs(t)) for t in o] + [abs(t) for t in ys]:
            if not math.isfinite(v) or (v != 0 and not lo <= v <= hi):
                self.dropped += 1
                return False
        if y is not None:
            self.track(function, what, ctor, call, o, scale, ys)
        self.rows.append([function, what, self._case(function), ctor, call, list(o), list(scale)])
        return True

    def track(
        self,
        function: str,
        what: str,
        ctor: fm.Values,
        call: fm.Values,
        *evaluation: fm.Values,
    ) -> None:
        """Count error from positional reference, scale, and numpy evaluation lists."""
        o, scale, ys = evaluation
        e = 0.0
        for yv, ov, sv in zip(ys, o, scale, strict=True):
            value = float(yv)
            diff = abs(mpf(value) - ov) if math.isfinite(value) else mpf("inf")
            if mpmath.isinf(sv):
                continue
            if sv == 0:
                if diff != 0:
                    message = f"{function} {what} {ctor} {call}: scale 0, float value {value}"
                    raise SystemExit(message)
                continue
            e = max(e, float(diff / sv) / EPS[self.kind])
        key = (function, what)
        if e > self.err.get(key, 0.0):
            self.worst[key] = (ctor, call)
        self.err[key] = max(self.err.get(key, 0.0), e)

    def finish(self) -> tuple[list[list[str]], dict[tuple[str, str], int]]:
        """Serialize rows and choose each function tolerance factor."""
        out, ks, bad = [], {}, []
        for function, what, case, ctor, call, o, scale in self.rows:
            args = (
                (",".join(fmt(v) for v in ctor) if ctor else "-")
                + ";"
                + (",".join(fmt(v) for v in call) if call else "-")
            )
            if isinstance(o, str):
                out.append([function, what, str(case), args, o, "-", "-"])
                continue
            k = max(K_MIN, pow2ceil(4 * self.err.get((function, what), 0.0)))
            if k > K_MAX and (function, what) not in ks:
                bad.append(
                    f"{function} {what} {self.kind}: k = {k}, the form is not stable; worst row "
                    f"{self.worst[(function, what)]}"
                )
            ks[(function, what)] = k
            out.append(
                [
                    function,
                    what,
                    str(case),
                    args,
                    ",".join(fmt(v) for v in o),
                    ",".join("inf" if mpmath.isinf(s) else fmt(s) for s in scale),
                    str(k),
                ]
            )
        if bad:
            raise SystemExit("\n".join(bad))
        return out, ks


def np_eval(f: Callable[[fm.Values], fm.Values], vals: fm.Values, kind: str) -> fm.Values:
    """Evaluate a checked form with numpy warnings suppressed."""
    t = NPT[kind]
    with np.errstate(all="ignore"), warnings.catch_warnings():
        warnings.simplefilter("ignore")
        return f(fm.NP(t), [t(v) for v in vals])


def agree(what: str, o: fm.Values, s: fm.Values, scale: fm.Values, where: str) -> None:
    """Reject disagreement between the independent reference routes."""
    for q, (ov, sv, sc) in enumerate(zip(o, s, scale, strict=True)):
        if mpmath.isinf(sc):
            continue
        tol = mpf(10) ** -45 * sc
        if abs(ov - sv) > tol:
            message = f"route O and route S differ: {where} {what} element {q}: {ov} vs {sv}"
            raise SystemExit(message)


# ---- beam types (closed forms) --------------------------------------------------------------


def xs_for(case: fm.Case, ctor: fm.Values, kind: str) -> list[float]:
    """Return valid section positions, including load discontinuities."""
    length = case.length(ctor)
    fr = [0.0, 2.0**-20, 0.1, 0.25, 1.0 / 3.0, 0.5, 0.62, 0.75, 0.9, 1.0 - 2.0**-12, 1.0]
    xs = [to_type(f * length, kind) for f in fr]
    for s in case.specials(ctor):
        xs += [s, nxt(s, up=False, kind=kind), nxt(s, up=True, kind=kind)] if s > 0 else [s]
    total = case.total(ctor)
    # the free end is a row only when the float sum of the lengths is exact
    return sorted(
        {
            x
            for x in xs
            if x >= 0.0
            and (
                sympy.Rational(x) == total
                or (x < to_type(length, kind) and sympy.Rational(x) < total)
            )
        }
    )


def beam_rows(
    case: fm.Case, kind: str, rows: Rows, stats: dict[str, int], density: int = 1
) -> None:
    """Append reference and error rows for a closed-form beam."""
    name = case.name
    seen = set()
    configs = [list(c) + list(ei) for c, ei in case.configs()]
    for ci, config in enumerate(dense_configs(configs, density)):
        raw, ei = config[:-2], config[-2:]
        ctor = [to_type(v, kind) for v in raw]
        e, i = (to_type(v, kind) for v in ei)
        if tuple(ctor) in seen or case.check(ctor) is not None:
            continue
        seen.add(tuple(ctor))
        sol = exact.solve(case.model(ctor))
        mc = [mpf(v) for v in ctor]
        # reactions
        o, sc, _ = cond_scale(lambda v: case.react(fm.MP, v), mc)
        agree("reactions", o, [rat_mpf(v) for v in sol.reactions()], sc, f"{name} {ctor}")
        rows.value(name, "reactions", ctor, [], o, sc, np_eval(case.react, ctor, kind))
        # at
        me, mi = mpf(e), mpf(i)
        for x in sorted({to_type(x, kind) for x in dense_grid(xs_for(case, ctor, kind), density)}):
            vals = [*mc, mpf(x), me, mi]
            o, sc, _ = cond_scale(lambda v: case.at(fm.MP, v), vals)
            s = sol.at(sympy.Rational(x), sympy.Rational(e) * sympy.Rational(i))
            agree("at", o, [rat_mpf(v) for v in s], sc, f"{name} {ctor} x={x}")
            rows.value(name, "at", ctor, [x, e, i], o, sc, np_eval(case.at, [*ctor, x, e, i], kind))
        _beam_extremes(case, sol, rows, stats, (ctor, e, i))
        if kind == "f64" and (ci < 6 or density > 1):
            xcheck_beam(case, ctor, (e, i), stats, density)
    _beam_errors(case, kind, rows)


def _beam_extremes(
    case: fm.Case,
    sol: exact.Solution,
    rows: Rows,
    stats: dict[str, int],
    inputs: tuple[fm.Values, fm.Scalar, fm.Scalar],
) -> None:
    """Append exact extremes and compare the closed form and bounded search."""
    ctor, e, i = inputs
    kind, name = rows.kind, case.name
    mc = [mpf(v) for v in ctor]
    me, mi = mpf(e), mpf(i)
    # extremes
    ex = extreme_row(case, sol, (ctor, e, i), lambda v: case.at(fm.MP, v), None)
    if ex is None:
        rows.mixed += 1
    else:
        o, sc = ex
        y = None
        if case.ext is not None:
            c = case.ext(fm.MP, [*mc, me, mi])
            agree("extremes", [c[0], c[2]], [o[0], o[2]], [sc[0], sc[2]], f"{name} {ctor}")
            for q in (1, 3):
                if not mpmath.isinf(sc[q]) and abs(c[q] - o[q]) > mpf(10) ** -30 * mpf(
                    case.length(ctor)
                ):
                    message = f"extreme position differs: {name} {ctor}: {c[q]} vs {o[q]}"
                    raise SystemExit(message)
            y = np_eval(case.ext, [*ctor, e, i], kind)
        if rows.value(name, "extremes", ctor, [e, i], o, sc, y):
            # the bounded search (spec/search_extremes.yaml) must reach the same row
            t = NPT[kind]
            tc, te, ti = [t(v) for v in ctor], t(e), t(i)
            with np.errstate(all="ignore"), warnings.catch_warnings():
                warnings.simplefilter("ignore")
                ys = fm.search_extremes(
                    t,
                    lambda x, t=t, tc=tc, te=te, ti=ti: case.at(fm.NP(t), [*tc, x, te, ti]),
                    t(case.length(tc)),
                    [t(v) for v in case.couples(ctor)],
                )
            rows.track(name, "extremes", ctor, [e, i], o, sc, ys)
            stats["search"] = stats.get("search", 0) + 1


def _beam_errors(case: fm.Case, kind: str, rows: Rows) -> None:
    """Append invalid constructor, call, and overflow cases."""
    name = case.name
    nc = len(case.ctor)
    # error rows
    base = [to_type(v, kind) for v in case.configs()[0][0]]
    length = case.length(base)
    for j in range(nc):
        for bad in case.bad_values(j, base):
            ctor = list(base)
            ctor[j] = bad
            tag = case.check(ctor)
            if tag is None:
                message = f"{name}: the bad value {bad} of input {j} is accepted"
                raise SystemExit(message)
            rows.error(name, "new", ctor, [], tag)
    for call, tag in [
        ([-1e-3, 1.0, 1.0], "x"),
        ([nxt(length, up=True, kind=kind), 1.0, 1.0], "x"),
        ([math.nan, 1.0, 1.0], "x"),
        ([0.0, 0.0, 1.0], "e"),
        ([0.0, -1.0, 1.0], "e"),
        ([0.0, math.nan, 1.0], "e"),
        ([0.0, 1.0, math.inf], "i"),
        ([0.0, 1.0, 0.0], "i"),
    ]:
        rows.error(name, "at", base, call, "InvalidInput:" + tag)
    rows.error(name, "extremes", base, [0.0, 1.0], "InvalidInput:e")
    rows.error(name, "extremes", base, [1.0, math.nan], "InvalidInput:i")
    # overflow of the type: the exact value is above the largest finite value
    ctor = [to_type(v, kind) for v in fm.overflow_inputs(case, kind)]
    call = [to_type(0.5 * case.length(ctor), kind), to_type(1e-30, kind), to_type(1e-30, kind)]
    o = case.at(fm.MP, [mpf(v) for v in ctor + call])
    if case.check(ctor) is not None or not any(abs(v) > FMAX[kind] for v in o):
        message = f"{name}: the overflow inputs do not overflow {kind}"
        raise SystemExit(message)
    rows.error(name, "at", ctor, call, "NoValue")


def extreme_row(
    case: fm.Case,
    sol: exact.Solution,
    inputs: tuple[fm.Values, fm.Scalar, fm.Scalar],
    at_mp: Callable[[fm.Values], fm.Values],
    term_scale: Callable[[fm.Values], tuple[fm.Values, fm.Values]] | None,
) -> tuple[list[fm.Scalar], list[fm.Scalar]] | None:
    """Find the largest moment and deflection from exact route S pieces, with scales."""
    ctor, e, i = inputs
    ei = mpf(e) * mpf(i)
    mc = [mpf(v) for v in ctor]
    out, scales = [], []
    for field, candidates in ((1, sol.moment_candidates()), (3, sol.deflection_candidates())):
        cands = [(v / (ei if field == 3 else 1), x, t) for v, x, t in candidates]
        top = max(abs(v) for v, _, _ in cands)
        near = [c for c in cands if abs(c[0]) >= top * (1 - mpf(10) ** -9)]
        exact_top = sorted(
            [c for c in near if abs(abs(c[0]) - top) <= top * mpf(10) ** -60], key=lambda c: c[1]
        )
        best = exact_top[0]
        if any(c[0] * best[0] < 0 for c in near):
            return None
        tie = any(abs(c[1] - best[1]) > mpf(10) ** -9 * mpf(sol.total_f) for c in near) or top == 0
        vals = [*mc, best[1], mpf(e), mpf(i)]
        if term_scale is None:
            o, sc, dx = cond_scale(at_mp, vals, want_d=len(mc))
        else:
            o, sc = term_scale(vals)
            _, _, dx = cond_scale(lambda v: at_mp([*mc, v[0], mpf(e), mpf(i)]), [best[1]], want_d=0)
        # At a couple the largest value may be on the left; the form gives the right value.
        if (
            abs(o[field] - best[0]) > mpf(10) ** -40 * sc[field]
            and not (sc[field] == 0 and o[field] == best[0])
            and best[2] != "left"
        ):
            message = (
                f"extreme value differs from the closed form: {case.name} {ctor} "
                f"{o[field]} vs {best[0]}"
            )
            raise SystemExit(message)
        vscale = sc[field]
        if best[2] == "left":
            vscale = abs(best[0]) * 4
        if tie:
            xscale = mpf("inf")
        elif best[2] == "stat":
            assert dx is not None
            g = dx[field - 1]
            xscale = (
                POSITION_FACTOR * max(sc[field - 1] / abs(g), 2 * abs(best[1]))
                if g != 0
                else mpf("inf")
            )
        else:
            xscale = POSITION_FACTOR * 2 * abs(best[1])
        out += [best[0], best[1]]
        scales += [vscale, xscale]
    return out, scales


def xcheck_beam(
    case: fm.Case,
    ctor: fm.Values,
    stiffness: tuple[fm.Scalar, fm.Scalar],
    stats: dict[str, int],
    density: int = 1,
) -> None:
    """Check route X: finite differences give back M / (E I) and V / (E I)."""
    e, i = stiffness
    length = case.length(ctor)
    brk = sorted(set([0.0, length] + [float(b) for b in case.breaks(ctor)]))
    n = 0

    def f(x: float) -> fm.Values:
        return np_eval(case.at, [*ctor, x, e, i], "f64")

    for lo, hi in itertools.pairwise(brk):
        if hi - lo < 1e-3 * length:
            continue
        h = (hi - lo) / 16.0
        for q in dense_grid(list(range(3, 14, 2)), density):
            x = lo + q * h
            d = [float(f(x + m * h)[3]) for m in (-2, -1, 0, 1, 2)]
            v, m, _, _ = (float(t) for t in f(x))
            m_fd = (d[1] - 2 * d[2] + d[3]) / (h * h) * e * i
            v_fd = (d[4] - 2 * d[3] + 2 * d[1] - d[0]) / (2 * h**3) * e * i
            sm = max(abs(float(f(lo + r * h)[1])) for r in range(17)) + 1e-300
            sv = max(abs(float(f(lo + r * h)[0])) for r in range(16)) + sm / length
            # the fourth derivative of a piece is the load: O(h^2) terms allowed for; the last
            # terms allow for the rounding of the float64 deflection in the differences
            rd = 1e-10 * max(abs(t) for t in d) * e * i
            if (
                abs(m_fd - m) > 2e-2 * (sm + sv * h) + rd / (h * h)
                or abs(v_fd - v) > 2e-2 * sv + 1e-6 * sm / h + rd / h**3
            ):
                message = (
                    f"route X differs: {case.name} {ctor} x={x}: M {m_fd} vs {m}, V {v_fd} vs {v}"
                )
                raise SystemExit(message)
            n += 1
    stats["x_points"] = stats.get("x_points", 0) + n


# ---- the engine -----------------------------------------------------------------------------


def engine_rows(kind: str, rows: Rows, stats: dict[str, int], density: int = 1) -> None:
    """Append reference and error rows for each engine support pair."""
    lengths = sorted({c[0] for c in fm.ENGINE_CONFIGS})
    neighbors = dict(itertools.pairwise(lengths))
    neighbors[lengths[-1]] = lengths[-2]
    for name, sups in (("loaded_beam", [0]), ("loaded_beam_supports", [1, 2, 3])):
        prefix = [[], [1.0], [2.0], [3.0]]
        for sup in sups:
            for (raw_length, raw_loads, ei), q in itertools.product(
                fm.ENGINE_CONFIGS, range(density)
            ):
                span = raw_length + (neighbors[raw_length] - raw_length) * q / density
                ratio = span / raw_length
                factors = ((ratio, 1, 1, 1), (ratio, 1, 1, 1), (ratio, ratio, 1, 1))
                loads = [
                    [ld[0]]
                    + [
                        to_type(v * factor, kind)
                        for v, factor in zip(ld[1:], factors[ld[0]], strict=True)
                    ]
                    for ld in raw_loads
                ]
                length = to_type(span, kind)
                e, i = (to_type(v, kind) for v in ei)
                flat = [float(len(loads))] + [float(v) for ld in loads for v in ld]
                ctor = prefix[sup] + [length] + flat
                if fm.engine_check(length, loads) is not None:
                    assert density > 1, f"engine config is not valid in {kind}"
                    continue
                sol = exact.solve(fm.engine_model(sup, length, loads))
                o, sc = fm.engine_react_scale(sup, mpf(length), loads)
                agree("reactions", o, [rat_mpf(v) for v in sol.reactions()], sc, f"{name} {ctor}")
                y = np_eval(
                    lambda M, v, loads=loads, sup=sup: fm.engine_react(
                        M, sup, v[0], fm.typed(loads, v[0])
                    ),
                    [length],
                    kind,
                )
                rows.value(name, "reactions", ctor, [], o, sc, y)
                xs = sorted(
                    {
                        to_type(f * length, kind)
                        for f in dense_grid([0.0, 0.07, 0.2, 0.4, 0.5, 0.66, 0.85, 1.0], density)
                    }
                    | {ld[1] for ld in loads}
                )
                for x in xs:
                    o, sc = fm.engine_at_scale(sup, mpf(length), loads, mpf(x), mpf(e), mpf(i))
                    s = sol.at(sympy.Rational(x), sympy.Rational(e) * sympy.Rational(i))
                    agree("at", o, [rat_mpf(v) for v in s], sc, f"{name} {ctor} x={x}")
                    y = np_eval(
                        lambda M, v, loads=loads, sup=sup: fm.engine_at(
                            M, sup, v[0], fm.typed(loads, v[0]), v[1], v[2], v[3]
                        ),
                        [length, x, e, i],
                        kind,
                    )
                    rows.value(name, "at", ctor, [x, e, i], o, sc, y)

                ex = extreme_row(
                    fm.ENGINE,
                    sol,
                    ([length], e, i),
                    lambda v, loads=loads, sup=sup: fm.engine_at(
                        fm.MP, sup, v[0], fm.typed(loads, v[0]), *v[1:]
                    ),
                    lambda v, loads=loads, sup=sup: fm.engine_at_scale(sup, v[0], loads, *v[1:]),
                )
                if ex is None:
                    rows.mixed += 1
                elif rows.value(name, "extremes", ctor, [e, i], ex[0], ex[1], None):
                    t = NPT[kind]
                    tl, te, ti = t(length), t(e), t(i)
                    tloads = fm.typed(loads, tl)
                    with np.errstate(all="ignore"), warnings.catch_warnings():
                        warnings.simplefilter("ignore")
                        ys = fm.search_extremes(
                            t,
                            lambda x, sup=sup, t=t, te=te, ti=ti, tl=tl, tloads=tloads: (
                                fm.engine_at(fm.NP(t), sup, tl, tloads, x, te, ti)
                            ),
                            tl,
                            [ld[1] for ld in tloads if ld[0] == 1],
                        )
                    rows.track(name, "extremes", ctor, [e, i], ex[0], ex[1], ys)
                    stats["search"] = stats.get("search", 0) + 1
        # error rows
        pre = {"loaded_beam": [], "loaded_beam_supports": [2.0]}[name]
        ok = [1.0, 0.0, 2.0, 5.0, 0.0, 0.0]
        for ctor, tag in [
            ([*pre, 0.0, *ok], "InvalidInput:length"),
            ([*pre, math.nan, *ok], "InvalidInput:length"),
            ([*pre, 4.0, 1.0, 0.0, 4.5, 5.0, 0.0, 0.0], "InvalidInput:loads"),
            ([*pre, 4.0, 1.0, 0.0, -0.5, 5.0, 0.0, 0.0], "InvalidInput:loads"),
            ([*pre, 4.0, 1.0, 0.0, 2.0, math.inf, 0.0, 0.0], "InvalidInput:loads"),
            ([*pre, 4.0, 1.0, 1.0, 2.0, math.nan, 0.0, 0.0], "InvalidInput:loads"),
            ([*pre, 4.0, 1.0, 2.0, 3.0, 1.0, 5.0, 5.0], "InvalidInput:loads"),
            ([*pre, 4.0, 1.0, 2.0, 1.0, 1.0, 5.0, 5.0], "InvalidInput:loads"),
            ([*pre, 4.0, 1.0, 2.0, 1.0, 4.5, 5.0, 5.0], "InvalidInput:loads"),
        ]:
            rows.error(name, "new", ctor, [], tag)
        good = [*pre, 4.0, *ok]
        for call, tag in [
            ([-1e-3, 1.0, 1.0], "x"),
            ([4.5, 1.0, 1.0], "x"),
            ([1.0, 0.0, 1.0], "e"),
            ([1.0, 1.0, -2.0], "i"),
        ]:
            rows.error(name, "at", good, call, "InvalidInput:" + tag)


# ---- plain functions ------------------------------------------------------------------------


def function_rows(kind: str, rows: Rows, density: int = 1) -> None:
    """Append reference and error rows for plain functions."""
    for spec in fm.FUNCTIONS:
        seen = set()
        discrete = set(spec.ints)
        if spec.name == "continuous_at":
            # Each topology has its own span selector after its span records.
            configs = []
            for n in sorted({int(c[0]) for c in spec.configs}):
                configs.extend(
                    dense_configs(
                        [c for c in spec.configs if int(c[0]) == n], density, (0, 1 + 4 * n)
                    )
                )
            if density == 1:
                configs = spec.configs
        else:
            configs = dense_configs(spec.configs, density, discrete)
        for raw in configs:
            args = [to_type(v, kind) if q not in spec.ints else float(v) for q, v in enumerate(raw)]
            if tuple(args) in seen:
                continue
            seen.add(tuple(args))
            tag = spec.check(args)
            if tag is not None:
                rows.error(spec.name, "value", args, [], tag)
                continue
            mask = [q not in spec.ints for q in range(len(args))]
            margs = [mpf(v) for v in args]

            def f(
                v: fm.Values,
                margs: fm.Values = margs,
                mask: list[bool] = mask,
                spec: fm.Function = spec,
            ) -> fm.Values:
                return spec.value(
                    fm.MP, [t if m else a for t, m, a in zip(v, mask, margs, strict=True)]
                )

            o, sc, _ = cond_scale(f, margs)
            if spec.scale is not None:
                sc = spec.scale(margs, o, sc)
            agree("value", o, [rat_mpf(v) for v in spec.exact(args)], sc, f"{spec.name} {args}")
            y = np_eval(spec.value, args, kind)
            rows.value(spec.name, "value", args, [], o, sc, y)


# ---- the naive form of the seed type fails --------------------------------------------------


def naive_failures(rows: Rows, kind: str, ks: dict[tuple[str, str], int]) -> int:
    """Count seed rows that reject the unstable arithmetic form."""
    n = 0
    k = ks[("simple_point", "at")]
    for function, what, _, ctor, call, o, scale in rows.rows:
        if function != "simple_point" or what != "at" or isinstance(o, str):
            continue
        y = np_eval(fm.simple_point_at_naive, ctor + call, kind)
        for yv, ov, sv in zip(y, o, scale, strict=True):
            value = float(yv)
            if not math.isfinite(value) or abs(mpf(value) - ov) > k * EPS[kind] * sv:
                n += 1
                break
    return n


# ---- files ----------------------------------------------------------------------------------


def sha256(path: str | Path) -> str:
    """Return the SHA-256 digest of a file."""
    with Path(path).open("rb") as fh:
        return hashlib.sha256(fh.read()).hexdigest()


def main(args: argparse.Namespace) -> None:
    """Generate fixture files, their manifest, and an optional summary."""
    Path(args.out).mkdir(parents=True, exist_ok=True)
    mpmath.mp.dps = DPS
    versions = (
        f"python {sys.version.split()[0]}; mpmath {mpmath.__version__}; sympy {sympy.__version__}; "
        f"numpy {np.__version__}; date {args.date}"
    )
    files, summary = [], {}
    for kind in ("f64", "f32"):
        rows, stats = Rows(kind), {}
        for case in fm.CASES:
            beam_rows(case, kind, rows, stats, args.density)
        engine_rows(kind, rows, stats, args.density)
        function_rows(kind, rows, args.density)
        out, ks = rows.finish()
        naive = naive_failures(rows, kind, ks)
        if naive == 0:
            message = f"{kind}: the naive form of simple_point passes every row"
            raise SystemExit(message)
        name = "beams.tsv" if kind == "f64" else "beams_f32.tsv"
        path = Path(args.out) / name
        with path.open("w", encoding="utf-8", newline="\n") as fh:
            fh.write(f"# generator: tools/oracle/gen_fixtures.py {GENERATOR_VERSION}; {versions}\n")
            fh.write(f"# density: {args.density}\n" * (args.density > 1))
            fh.write(
                f"# file: {kind} reference values; {len(out)} rows; route O: "
                f"mpmath at {DPS} digits; "
                f"route S (exact sympy rationals) agrees within 1e-45 of the scale\n"
            )
            fh.writelines(f"# {r}\n" for r in RULES)
            fh.write(
                f"# rows left out near overflow or underflow: {rows.dropped}; "
                f"extreme values left out "
                f"(opposite signs): {rows.mixed}\n"
            )
            fh.write(
                f"# extremes rows that the bounded search reaches in numpy {kind}: "
                f"{stats.get('search', 0)}\n"
            )
            if kind == "f64":
                fh.write(
                    f"# route X: {stats.get('x_points', 0)} finite-difference points "
                    f"agree (coarse)\n"
                )
            fh.write(
                f"# rows of simple_point.at where the naive form (L^2 - b^2 - x^2 "
                f"and <x - a>^3 with "
                f"E * I) fails the route O check: {naive}\n"
            )
            fh.write("\t".join(COLUMNS) + "\n")
            fh.writelines("\t".join(r) + "\n" for r in out)
        files.append((path, len(out)))
        counts = {}
        for r in out:
            c = counts.setdefault(r[0], {}).setdefault(r[1], [0, 0])
            c[0] += 1
            c[1] += r[4].startswith("err:")
        summary[kind] = {
            "total": len(out),
            "counts": counts,
            "k": {f"{a}.{b}": v for (a, b), v in ks.items()},
            "max_err": {f"{a}.{b}": v for (a, b), v in rows.err.items()},
            "dropped": rows.dropped,
            "mixed": rows.mixed,
            "naive": naive,
        }
        print(
            f"{path}: {len(out)} rows, dropped {rows.dropped}, mixed "
            f"{rows.mixed}, naive failures {naive}"
        )
    here = Path(__file__).resolve().parent
    tracked = files + [(here / n, 0) for n in ("exact.py", "formulas.py", "gen_fixtures.py")]
    root = here.parents[1]
    with (Path(args.out) / "MANIFEST").open("w", encoding="utf-8", newline="\n") as fh:
        fh.write(
            "# sha256 of each fixture file and of the generator sources; rows = data rows "
            "(0 for a source file). Written by tools/oracle/gen_fixtures.py; checked by "
            "tools/check_fixtures.py.\n"
        )
        for path, n in tracked:
            fh.write(f"{sha256(path)}  {n}  {os.path.relpath(Path(path).resolve(), root)}\n")
    if args.summary:
        with Path(args.summary).open("w", encoding="utf-8") as fh:
            json.dump(summary, fh, indent=1, sort_keys=True)


if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    ap.add_argument("--out", default=None)
    ap.add_argument(
        "--density", type=int, default=1, help="positive integer grid density (default: 1)"
    )
    ap.add_argument("--summary", default=None, help="write the row counts as JSON to this path")
    args = ap.parse_args()
    if args.density < 1:
        ap.error("--density must be a positive integer")
    if args.density > 1 and args.out is None:
        ap.error("--out is required when --density is greater than 1")
    args.out = args.out or "tests/fixtures"
    fixtures = str((Path(__file__).resolve().parents[2] / "tests" / "fixtures").resolve())
    if args.density > 1:
        targets = [args.out] + [
            str(Path(args.out) / name) for name in ("beams.tsv", "beams_f32.tsv", "MANIFEST")
        ]
        if args.summary:
            targets.append(args.summary)
        if any(
            os.path.commonpath([os.path.realpath(path), fixtures]) == fixtures for path in targets
        ):
            ap.error("dense output must not overwrite tests/fixtures or its subdirectories")
    main(args)
