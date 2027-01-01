"""Draw fresh oracle points for SVERIF: inputs that are not in tests/fixtures/.

Usage: python3 -I tools/sverif/fresh_points.py --date YYYY-MM-DD [--seed N] [--upstream-src PATH]

The reference values come from tools/oracle (route O, mpmath at 80 digits). The upstream of
PROVENANCE.md is textbook mechanics only, so no upstream code exists; with --upstream-src the
script only records that a path was given (it reads nothing from it). The output rows have the
column layout of tests/fixtures/ (function, what, case, args, o, scale, k); the f32 rows carry
the function name with the suffix `@f32`.
"""

from __future__ import annotations

import argparse
import hashlib
import importlib
import sys
from itertools import chain
from operator import itemgetter
from pathlib import Path
from typing import TYPE_CHECKING, Any, Protocol

if TYPE_CHECKING:
    from collections.abc import Callable


class BeamCase(Protocol):
    """Fields of an oracle beam case that this script reads."""

    kinds: Any
    check: Any
    length: Any
    specials: Any


class FunctionSpec(Protocol):
    """Fields of an oracle function that condition-scale evaluation reads."""

    name: str
    ints: list[int]
    check: Any
    value: Any
    scale: Any


ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))

fm = importlib.import_module("formulas")
gf = importlib.import_module("gen_fixtures")
mpmath = importlib.import_module("mpmath")
mpf = mpmath.mpf

OUT = ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"
COLUMNS = "function\twhat\tcase\targs\to\tscale\tk"


class Rng:
    """Small deterministic generator seeded from a string (SHA-256 counter mode)."""

    def __init__(self, seed: str) -> None:
        """Start the stream from a seed string."""
        self.seed = seed
        self.n = 0

    def unit(self) -> float:
        """Return the next number in [0, 1)."""
        self.n += 1
        digest = hashlib.sha256(f"{self.seed}/{self.n}".encode()).digest()
        return int.from_bytes(digest[:7], "big") / float(1 << 56)

    def uniform(self, lo: float, hi: float) -> float:
        """Return a number in [lo, hi)."""
        return lo + (hi - lo) * self.unit()

    def choice(self, items: list[int]) -> int:
        """Return one item of the list."""
        return items[int(self.unit() * len(items))]


def load_fixtures() -> tuple[set[tuple[str, str]], dict[tuple[str, str], int]]:
    """Return the (function, args) pairs of both fixture files and the largest k per row kind."""
    seen, ks = set(), {}
    for name in ("beams.tsv", "beams_f32.tsv"):
        text = (ROOT / "tests" / "fixtures" / name).read_text(encoding="utf-8")
        for line in text.splitlines():
            f = line.split("\t")
            if line.startswith("#") or len(f) != 7 or f[0] == "function":
                continue
            seen.add((f[0], f[3]))
            if f[6] != "-":
                ks[(f[0], f[1])] = max(ks.get((f[0], f[1]), 16), int(f[6]))
    return seen, ks


def rnd_ctor(case: BeamCase, rng: Rng, kind: str) -> list[float] | None:
    """Draw one valid constructor input list of a beam case, rounded to the type."""
    c: list[float] = []
    for k in case.kinds:
        if k == "len" and not c:
            v = 10 ** rng.uniform(-1.5, 2.5)
        elif k == "len":
            v = c[0] * rng.uniform(0.1, 0.6)
        elif k == "pos":
            v = c[0] * rng.uniform(0.05, 0.95)
        elif k == "pos2":
            v = c[-1] + (c[0] - c[-1]) * rng.uniform(0.1, 0.95)
        else:
            v = rng.choice([-1, 1]) * 10 ** rng.uniform(-0.5, 2)
        c.append(gf.to_type(v, kind))
    return c if case.check(c) is None else None


def positions(case: BeamCase, c: list[float], kind: str, rng: Rng) -> list[list[float]]:
    """Return two groups of x values: main range and range ends; the two sides of a load point."""
    length = case.length(c)

    def t(f: float) -> float:
        return gf.to_type(f * length, kind)

    first = [t(rng.uniform(0.3, 0.7)), t(1e-6), t(1 - 1e-6)]
    spec_fn = case.specials or (lambda _c: [])
    specials = [s for s in spec_fn(c) if s > 0]
    if specials:
        s = specials[0]
        lo, hi = gf.nxt(s, up=False, kind=kind), gf.nxt(s, up=True, kind=kind)
        second = [lo, hi, t(rng.uniform(0.1, 0.3))]
    else:
        second = [t(rng.uniform(0.05, 0.25)), t(rng.uniform(0.75, 0.95)), t(0.5)]
    return [[x for x in g if 0 <= x < length] for g in (first, second)]


def fmt(values: list) -> str:
    """Format values as binary64 reprs, comma-separated."""
    return ",".join(repr(float(x)) for x in values)


def draw_beams(add: Callable[..., None], seed: int, kind: str, suffix: str) -> None:
    """Add the reaction and value rows of every beam case."""
    for case in fm.CASES:
        rng = Rng(f"{seed}{case.name}{kind}")
        for group in range(2):
            c = None
            while c is None:
                c = rnd_ctor(case, rng, kind)
            cs = ",".join(repr(v) for v in c)
            mc = [mpf(v) for v in c]
            o, sc, _ = gf.cond_scale(lambda v, case=case: case.react(fm.MP, v), mc)
            add(case.name + suffix, "reactions", f"{cs};-", o, sc)
            e = gf.to_type(rng.uniform(0.5, 4), kind)
            i = gf.to_type(rng.uniform(0.5, 4), kind)
            for x in positions(case, c, kind, rng)[group]:
                vals = [*mc, mpf(x), mpf(e), mpf(i)]
                o, sc, _ = gf.cond_scale(lambda v, case=case: case.at(fm.MP, v), vals)
                add(case.name + suffix, "at", f"{cs};{x!r},{e!r},{i!r}", o, sc)


def draw_influence(add: Callable[..., None], seed: int, kind: str, suffix: str) -> None:
    """Add the rows of every influence function."""
    for spec in fm.FUNCTIONS:
        if not spec.name.startswith("influence_"):
            continue
        rng = Rng(f"{seed}{spec.name}{kind}")
        n = len(spec.configs[0])
        for _ in range(4):
            span = gf.to_type(10 ** rng.uniform(-1, 2), kind)
            rest = [gf.to_type(span * rng.uniform(0.02, 0.98), kind) for _ in range(n - 1)]
            a = [span, *rest]
            if spec.check(a) is not None:
                continue
            margs = [mpf(v) for v in a]
            o, sc, _ = gf.cond_scale(lambda v, spec=spec: spec.value(fm.MP, v), margs)
            add(spec.name + suffix, "value", ",".join(repr(v) for v in a) + ";-", o, sc)


def draw_engine(add: Callable[..., None], seed: int, kind: str, suffix: str) -> None:
    """Draw mixed load slices, including load boundaries, using route O term scales."""
    rng = Rng(f"{seed}loaded_beam{kind}")

    def t(v: float) -> float:
        return gf.to_type(v, kind)

    for n in range(1, 7):
        length = t(10 ** rng.uniform(-1, 2))
        loads = []
        for q in range(n):
            a = t(length * rng.uniform(0.1, 0.6))
            p = t(rng.choice([-1, 1]) * rng.uniform(0.5, 20))
            if q % 3 == 2:
                end = t(a + (length - a) * rng.uniform(0.2, 0.9))
                loads.append([2, a, end, p, t(-p / 2)])
            else:
                loads.append([q % 3, a, p, 0, 0])
        assert fm.engine_check(length, loads) is None
        ctor = fmt([length, n, *chain.from_iterable(loads)])
        o, sc = fm.engine_react_scale(0, mpf(length), loads)
        add("loaded_beam" + suffix, "reactions", ctor + ";-", o, sc)
        e, i = t(rng.uniform(0.5, 4)), t(rng.uniform(0.5, 4))
        a = loads[0][1]
        for x in (
            t(length * rng.uniform(0.2, 0.8)),
            gf.nxt(a, up=False, kind=kind),
            a,
            gf.nxt(a, up=True, kind=kind),
        ):
            o, sc = fm.engine_at_scale(0, mpf(length), loads, mpf(x), mpf(e), mpf(i))
            add("loaded_beam" + suffix, "at", ctor + ";" + fmt([x, e, i]), o, sc)


def add_function(add: Callable[..., None], spec: FunctionSpec, a: list, suffix: str) -> None:
    """Freeze integer topology fields when computing the established condition scale."""
    assert spec.check(a) is None
    margs = [mpf(v) for v in a]
    discrete = set(spec.ints)
    if spec.name == "continuous_at":
        discrete.add(1 + 4 * int(a[0]))

    def value(v: list) -> list:
        return spec.value(fm.MP, [margs[q] if q in discrete else x for q, x in enumerate(v)])

    o, sc, _ = gf.cond_scale(value, margs)
    if spec.scale is not None:
        sc = spec.scale(margs, o, sc)
    add(spec.name + suffix, "value", fmt(a) + ";-", o, sc)


def draw_moving_continuous(add: Callable[..., None], seed: int, kind: str, suffix: str) -> None:
    """Draw trains of one to six axles and continuous beams of one, two, three or five spans."""
    specs = {s.name: s for s in fm.FUNCTIONS}
    rng = Rng(f"{seed}moving_max_moment{kind}")

    def t(v: float) -> float:
        return gf.to_type(v, kind)

    for q in range(24):
        n = 1 + q % 6
        length = t(10 ** rng.uniform(-1, 2))
        axles = [t(rng.uniform(0.5, 30)) for _ in range(n)]
        if q >= 18 and n > 1:
            axles[-1] = 0.0
        spacings = [t(length * rng.uniform(0.05, 1.5)) for _ in range(n - 1)]
        add_function(add, specs["moving_max_moment"], [length, n, n - 1, *axles, *spacings], suffix)
    rng = Rng(f"{seed}continuous_at{kind}")
    for n in (1, 2, 3, 5):
        spans = []
        for _ in range(n):
            length = t(10 ** rng.uniform(-0.5, 1.5))
            spans.extend(
                [
                    length,
                    t(rng.uniform(-3, 10)),
                    t(rng.uniform(-5, 20)),
                    t(length * rng.uniform(0.1, 0.9)),
                ]
            )
        for k in range(n):
            length, _, _, a = spans[4 * k : 4 * k + 4]
            for x in (
                0.0,
                t(length * rng.uniform(0.2, 0.8)),
                gf.nxt(a, up=False, kind=kind),
                a,
                gf.nxt(a, up=True, kind=kind),
                length,
            ):
                args = [n, *spans, k, x, t(rng.uniform(0.5, 4)), t(rng.uniform(0.5, 4))]
                add_function(add, specs["continuous_at"], args, suffix)


def _pick_extreme(cands: list, lo: mpf, hi: mpf) -> tuple[list, tuple] | None:
    """Return the near-peak candidates and leftmost exact peak in [lo, hi], or None."""
    inside = [c for c in cands if lo <= c[1] <= hi]
    top = max(abs(c[0]) for c in inside)
    near = [c for c in inside if abs(c[0]) >= top * (1 - mpf(10) ** -9)]
    if top == 0 or any(c[0] * near[0][0] < 0 for c in near):
        return None
    exact = [c for c in near if abs(abs(c[0]) - top) <= top * mpf(10) ** -60]
    best = min(exact, key=itemgetter(1))
    return None if best[2] == "left" else (near, best)


def continuous_model(spans: list[float]) -> tuple[Any, list]:
    """Build the fresh route S model without changing the fixture oracle sources."""
    Q = gf.sympy.Rational
    pos = [Q(0)]
    forces = []
    dists = []
    for length, w, p, a in zip(*[iter(spans)] * 4, strict=True):
        start = pos[-1]
        pos.append(start + Q(length))
        if p != 0:
            forces.append((start + Q(a), p))
        dists.append((start, pos[-1], w, w))
    sol = gf.exact.solve(
        gf.exact.Model(pos[-1], [(x, "pin") for x in pos], forces=forces, dists=dists)
    )
    return sol, pos


def draw_continuous_extremes(add: Callable[..., None], seed: int, kind: str, suffix: str) -> None:
    """Draw per-span peak moment and deflection rows for one, two, three and five spans.

    The peaks come from the exact piecewise model of the whole continuous beam (route S),
    restricted to each span; the value scale comes from the continuous_at route O scale.
    """
    rng = Rng(f"{seed}continuous_extremes{kind}")
    Q = gf.sympy.Rational
    rows = 0
    attempts = 0
    while rows < 24 and attempts < 200:
        n = (1, 2, 3, 5)[attempts % 4]
        attempts += 1
        spans: list[float] = []
        for _ in range(n):
            length = gf.to_type(10 ** rng.uniform(-0.5, 1.5), kind)
            spans.extend(
                [
                    length,
                    gf.to_type(rng.uniform(-3, 10), kind),
                    gf.to_type(rng.uniform(-5, 20), kind),
                    gf.to_type(length * rng.uniform(0.1, 0.9), kind),
                ]
            )
        e, i = gf.to_type(rng.uniform(0.5, 4), kind), gf.to_type(rng.uniform(0.5, 4), kind)
        sol, pos = continuous_model(spans)
        ei = mpf(e) * mpf(i)
        cands = (
            [(v, x, t) for v, x, t in sol.moment_candidates()],
            [(v / ei, x, t) for v, x, t in sol.deflection_candidates()],
        )
        out: list = []
        scales: list = []
        ok = True
        for k in range(n):
            lo, hi = mpf(Q(pos[k])), mpf(Q(pos[k + 1]))
            for field, field_cands in ((1, cands[0]), (3, cands[1])):
                picked = _pick_extreme(field_cands, lo, hi)
                if picked is None:
                    ok = False
                    break
                near, best = picked
                x = best[1] - lo
                margs = [mpf(v) for v in (n, *spans, k, x, e, i)]

                frozen = (0, 1 + 4 * n)

                def value(v: list, margs: list = margs, frozen: tuple = frozen) -> list:
                    return fm.continuous_at_value(
                        fm.MP, [margs[q] if q in frozen else y for q, y in enumerate(v)]
                    )

                o, sc, dx = gf.cond_scale(value, margs, want_d=2 + 4 * n)
                sc = fm.continuous_at_scale(margs, o, sc)
                near_x = [c for c in near if abs(c[1] - best[1]) > mpf(10) ** -9 * pos[-1]]
                if near_x:
                    xscale = mpf("inf")
                elif best[2] == "stat":
                    g = dx[field - 1]
                    xscale = (
                        gf.POSITION_FACTOR * max(sc[field - 1] / abs(g), 2 * abs(x))
                        if g != 0
                        else mpf("inf")
                    )
                else:
                    xscale = gf.POSITION_FACTOR * 2 * abs(x)
                out += [best[0], x]
                scales += [sc[field], xscale]
        if not ok:
            continue
        args = fmt([n, *spans]) + ";" + fmt([e, i])
        add("continuous_extremes" + suffix, "extremes", args, out, scales)
        rows += 1


def draw_elastic_influence(add: Callable[..., None], seed: int, kind: str, suffix: str) -> None:
    """Evaluate the checked unit-force form for displacement and its derivative at fresh points."""
    rng = Rng(f"{seed}elastic_influence{kind}")

    def t(v: float) -> float:
        return gf.to_type(v, kind)

    for q in range(24):
        length = t(10 ** rng.uniform(-1, 2))
        load_x = t(length * rng.uniform(0.05, 0.95))
        sections = [
            0.0,
            length,
            load_x,
            gf.nxt(load_x, up=False, kind=kind),
            gf.nxt(load_x, up=True, kind=kind),
            t(length * rng.uniform(0.05, 0.95)),
        ]
        x = sections[q % len(sections)]
        e, i = t(rng.uniform(0.5, 4)), t(rng.uniform(0.5, 4))
        args = [length, x, load_x, e, i]
        for name, index in (("influence_deflection", 3), ("influence_slope", 2)):

            def value(v: list, index: int = index) -> list:
                length, x, a, e, i = v
                return [fm.simple_point_at(fm.MP, [length, a, mpf(1), x, e, i])[index]]

            o, sc, _ = gf.cond_scale(value, [mpf(v) for v in args])
            add(name + suffix, "value", fmt(args) + ";-", o, sc)


def draw_supports(add: Callable[..., None], seed: int, kind: str, suffix: str) -> None:
    """Draw engine rows for the three fixed-end support pairs: reactions, sections, extremes."""
    for sup in (1, 2, 3):
        rng = Rng(f"{seed}loaded_beam_supports{sup}{kind}")

        def t(v: float) -> float:
            return gf.to_type(v, kind)

        for n in range(1, 6):
            length = t(10 ** rng.uniform(-1, 2))
            loads = []
            for q in range(n):
                a = t(length * rng.uniform(0.1, 0.6))
                p = t(rng.choice([-1, 1]) * rng.uniform(0.5, 20))
                if q % 3 == 2:
                    end = t(a + (length - a) * rng.uniform(0.2, 0.9))
                    loads.append([2, a, end, p, t(-p / 2)])
                else:
                    loads.append([q % 3, a, p, 0, 0])
            if fm.engine_check(length, loads) is not None:
                continue
            ctor = fmt([sup, length, n, *chain.from_iterable(loads)])
            o, sc = fm.engine_react_scale(sup, mpf(length), loads)
            add("loaded_beam_supports" + suffix, "reactions", ctor + ";-", o, sc)
            e, i = t(rng.uniform(0.5, 4)), t(rng.uniform(0.5, 4))
            a = loads[0][1]
            for x in (
                t(length * rng.uniform(0.2, 0.8)),
                gf.nxt(a, up=False, kind=kind),
                a,
                gf.nxt(a, up=True, kind=kind),
                length,
            ):
                o, sc = fm.engine_at_scale(sup, mpf(length), loads, mpf(x), mpf(e), mpf(i))
                add("loaded_beam_supports" + suffix, "at", ctor + ";" + fmt([x, e, i]), o, sc)
            sol = gf.exact.solve(fm.engine_model(sup, length, loads))
            ex = gf.extreme_row(
                fm.ENGINE,
                sol,
                ([length], e, i),
                lambda v, loads=loads, sup=sup: fm.engine_at(
                    fm.MP, sup, v[0], fm.typed(loads, v[0]), *v[1:]
                ),
                lambda v, loads=loads, sup=sup: fm.engine_at_scale(sup, v[0], loads, *v[1:]),
            )
            if ex is not None:
                add("loaded_beam_supports" + suffix, "extremes", ctor + ";" + fmt([e, i]), *ex)


def draw_short_partial(add: Callable[..., None], seed: int, kind: str, suffix: str) -> None:
    """Draw partial-uniform rows whose loaded length is 1e-2 to 1e-5 of the span."""
    for case in fm.CASES:
        if case.name not in ("simple_partial_uniform", "cantilever_partial_uniform"):
            continue
        rng = Rng(f"{seed}short{case.name}{kind}")
        for _ in range(8):
            length = gf.to_type(10 ** rng.uniform(-1, 2), kind)
            a1 = gf.to_type(length * rng.uniform(0.1, 0.8), kind)
            a2 = gf.to_type(a1 + length * 10 ** rng.uniform(-5, -2), kind)
            w = gf.to_type(rng.choice([-1, 1]) * 10 ** rng.uniform(-0.5, 2), kind)
            c = [length, a1, a2, w]
            if case.check(c) is not None:
                continue
            cs = ",".join(repr(v) for v in c)
            mc = [mpf(v) for v in c]
            o, sc, _ = gf.cond_scale(lambda v, case=case: case.react(fm.MP, v), mc)
            add(case.name + suffix, "reactions", f"{cs};-", o, sc)
            e = gf.to_type(rng.uniform(0.5, 4), kind)
            i = gf.to_type(rng.uniform(0.5, 4), kind)
            xs = [
                gf.nxt(a1, up=False, kind=kind),
                a1,
                (a1 + a2) / 2,
                a2,
                gf.nxt(a2, up=True, kind=kind),
            ]
            for raw in xs:
                x = gf.to_type(raw, kind)
                if not 0 <= x < length:
                    continue
                vals = [*mc, mpf(x), mpf(e), mpf(i)]
                o, sc, _ = gf.cond_scale(lambda v, case=case: case.at(fm.MP, v), vals)
                add(case.name + suffix, "at", f"{cs};{x!r},{e!r},{i!r}", o, sc)


def draw_remaining(add: Callable[..., None], seed: int, kind: str, suffix: str) -> None:
    """Draw moving_max_moment_at and continuous_span_ends rows."""
    specs = {s.name: s for s in fm.FUNCTIONS}
    rng = Rng(f"{seed}moving_max_moment_at{kind}")

    def t(v: float) -> float:
        return gf.to_type(v, kind)

    for q in range(24):
        n = 1 + q % 6
        length = t(10 ** rng.uniform(-1, 2))
        axles = [t(rng.uniform(0.5, 30)) for _ in range(n)]
        spacings = [t(length * rng.uniform(0.05, 1.0)) for _ in range(n - 1)]
        section = t(length * rng.uniform(0.05, 0.95))
        args = [length, section, n, n - 1, *axles, *spacings]
        add_function(add, specs["moving_max_moment_at"], args, suffix)
    rng = Rng(f"{seed}continuous_span_ends{kind}")
    for n in (1, 2, 3, 5) * 5:
        spans = []
        for _ in range(n):
            length = t(10 ** rng.uniform(-0.5, 1.5))
            spans.extend(
                [
                    length,
                    t(rng.uniform(-3, 10)),
                    t(rng.uniform(-5, 20)),
                    t(length * rng.uniform(0.1, 0.9)),
                ]
            )
        add_function(add, specs["continuous_span_ends"], [n, *spans], suffix)


def main() -> None:
    """Write the fresh points file."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    ap.add_argument("--seed", type=int, default=20261206)
    ap.add_argument("--upstream-src", default=None)
    args = ap.parse_args()
    seen, ks = load_fixtures()
    rows: list[str] = []
    count: dict[str, int] = {}

    def add(fn: str, what: str, a: str, o: list, sc: list) -> None:
        base = fn.split("@", 1)[0]
        if (base, a) in seen:
            return
        count[fn] = count.get(fn, 0) + 1
        k = ks.get((base, what), 16)
        rows.append("\t".join([fn, what, str(count[fn]), a, fmt(o), fmt(sc), str(k)]))

    with mpmath.workdps(gf.DPS):
        for kind in ("f64", "f32"):
            suffix = "@f32" if kind == "f32" else ""
            draw_beams(add, args.seed, kind, suffix)
            draw_influence(add, args.seed, kind, suffix)
            draw_engine(add, args.seed, kind, suffix)
            draw_moving_continuous(add, args.seed, kind, suffix)
            draw_elastic_influence(add, args.seed, kind, suffix)
            draw_supports(add, args.seed, kind, suffix)
            draw_short_partial(add, args.seed, kind, suffix)
            draw_remaining(add, args.seed, kind, suffix)
            draw_continuous_extremes(add, args.seed, kind, suffix)
    up = "upstream none"
    if args.upstream_src:
        up += " (path given, no code read)"
    tool = "tools/sverif/fresh_points.py"
    header = (
        f"# generator: {tool} {args.date} mpmath {mpmath.__version__} {up}\n"
        f"# Python: {sys.version.split()[0]}; sympy: {gf.sympy.__version__}; "
        f"numpy: {gf.np.__version__}\n"
        f"# seed: {args.seed}; precision: {gf.DPS} digits; route O; k from fixture row kinds\n"
    )
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(header + COLUMNS + "\n" + "\n".join(rows) + "\n", encoding="utf-8")
    print(f"{len(rows)} rows")


if __name__ == "__main__":
    main()
