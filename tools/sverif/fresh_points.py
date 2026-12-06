"""Draw fresh oracle points for SVERIF: inputs that are not in tests/fixtures/.

Usage: python3 tools/sverif/fresh_points.py --date YYYY-MM-DD [--seed N] [--upstream-src PATH]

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
    up = "upstream none"
    if args.upstream_src:
        up += " (path given, no code read)"
    tool = "tools/sverif/fresh_points.py"
    header = f"# generator: {tool} {args.date} mpmath {mpmath.__version__} {up}\n"
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(header + COLUMNS + "\n" + "\n".join(rows) + "\n", encoding="utf-8")
    print(f"{len(rows)} rows")


if __name__ == "__main__":
    main()
