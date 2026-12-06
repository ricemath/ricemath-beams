"""Route S: a beam solved by exact piecewise integration with sympy rationals.

This file uses no closed form of a beam case. The load is integrated piece by piece
(load to shear to moment, then twice more for E I slope and E I deflection). The unknown
support reactions and the two start constants come from a linear system of the support
conditions and the two equilibrium conditions at the right end. Every number is a
sympy Rational, so the result is exact for the binary inputs of a fixture row.

Sign rules (PLAN.md, S1 to S7): x from the left end; a positive force and a positive
distributed load act downward; a positive couple acts clockwise; a reaction is positive
upward; M positive sagging; V = dM/dx; deflection positive upward.
"""

from __future__ import annotations

from collections.abc import Sequence
from dataclasses import dataclass

import mpmath
import sympy
from mpmath import mpf

X = sympy.Symbol("x")
Q = sympy.Rational

Scalar = int | float | mpf | sympy.Expr
Loads = Sequence[tuple[Scalar, Scalar]]
Distributions = Sequence[tuple[Scalar, Scalar, Scalar, Scalar]]
Supports = Sequence[tuple[Scalar, str]]
Response = tuple[sympy.Rational, sympy.Rational, sympy.Rational, sympy.Rational]
Segment = tuple[sympy.Poly, sympy.Poly, sympy.Poly, sympy.Poly]
Integration = tuple[list[Segment], Response, Response]
Candidate = tuple[mpf, mpf, str]


@dataclass(eq=False, repr=False)
class Model:
    """Describe a beam's length, supports, forces, couples and distributed loads.

    Supports are (x, 'pin' | 'fix'), forces are (x, p), couples are (x, m), and
    distributed loads are (a1, a2, w1, w2). With `count_end_loads`, a force or
    couple at the right end is counted in the value at that end.
    """

    total: Scalar
    supports: Supports
    forces: Loads = ()
    couples: Loads = ()
    dists: Distributions = ()
    count_end_loads: bool = True

    def __post_init__(self) -> None:
        """Copy each input collection into a caller-independent list."""
        self.supports = list(self.supports)
        self.forces = list(self.forces)
        self.couples = list(self.couples)
        self.dists = list(self.dists)


def _int(p: sympy.Poly, x0: Scalar, c: Scalar) -> sympy.Poly:
    q = p.integrate(X)
    return q - q.eval(x0) + c


def _integrate(
    breaks: Sequence[sympy.Rational],
    forces: Loads,
    couples: Loads,
    dists: Distributions,
    initial: tuple[Scalar, Scalar] = (0, 0),
) -> Integration:
    t0, d0 = initial
    zero = sympy.Poly(0, X, domain="QQ")
    segs = []
    v, m, t, d = Q(0), Q(0), Q(t0), Q(d0)
    for k in range(len(breaks) - 1):
        x0, x1 = breaks[k], breaks[k + 1]
        v -= sum((p for pos, p in forces if pos == x0), Q(0))
        m += sum((c for pos, c in couples if pos == x0), Q(0))
        w = zero
        for a1, a2, w1, w2 in dists:
            if a1 <= x0 and x1 <= a2:
                w = w + sympy.Poly(w1 + (w2 - w1) / (a2 - a1) * (X - a1), X, domain="QQ")
        vp = _int(-w, x0, v)
        mp_ = _int(vp, x0, m)
        tp = _int(mp_, x0, t)
        dp = _int(tp, x0, d)
        segs.append((vp, mp_, tp, dp))
        v, m, t, d = (Q(p.eval(x1)) for p in (vp, mp_, tp, dp))
    xe = breaks[-1]
    left = (v, m, t, d)
    v -= sum((p for pos, p in forces if pos == xe), Q(0))
    m += sum((c for pos, c in couples if pos == xe), Q(0))
    return segs, left, (v, m, t, d)


def _roots(poly: sympy.Poly, x0: Scalar, x1: Scalar) -> list[mpf]:
    """Find real roots of a rational polynomial strictly inside (x0, x1), as mpf."""
    if poly.is_zero or poly.degree() < 1:
        return []
    co = [mpf(int(Q(c).p)) / mpf(int(Q(c).q)) for c in poly.all_coeffs()]
    try:
        rs = mpmath.polyroots(co, maxsteps=300, extraprec=600)
    except (mpmath.mp.NoConvergence, ZeroDivisionError):  # Multiple roots: use exact roots.
        rs = [mpmath.mpmathify(sympy.N(r, mpmath.mp.dps + 10)) for r in poly.real_roots()]
    lo, hi = _mp(x0), _mp(x1)
    margin = (hi - lo) * mpf(10) ** -35
    out = []
    for r in rs:
        re, im = mpmath.re(r), mpmath.im(r)
        if abs(im) <= mpf(10) ** -35 * max(1, abs(re)) and lo + margin < re < hi - margin:
            out.append(re)
    return out


def _mp(r: Scalar) -> mpf:
    rational = Q(r)
    return mpf(int(rational.p)) / mpf(int(rational.q))


def _horner(poly: sympy.Poly, x: mpf) -> mpf:
    acc = mpf(0)
    for c in poly.all_coeffs():
        acc = acc * x + _mp(c)
    return acc


@dataclass(eq=False, repr=False)
class Solution:
    """Evaluate the exact piecewise response and its extreme-value candidates."""

    model: Model
    breaks: list[sympy.Rational]
    segs: list[Segment]
    left: Response
    forces_r: dict[sympy.Rational, sympy.Rational]

    def __post_init__(self) -> None:
        """Store the total length in exact and binary floating-point form."""
        self.total = self.breaks[-1]
        self.total_f = float(self.model.total)

    def _applied(self, x: Scalar) -> tuple[sympy.Rational, sympy.Rational]:
        p = sum((Q(q) for pos, q in self.model.forces if Q(pos) == x), Q(0))
        c = sum((Q(q) for pos, q in self.model.couples if Q(pos) == x), Q(0))
        return p, c

    def _seg(self, k: int, x: Scalar) -> list[sympy.Rational]:
        return [Q(p.eval(x)) for p in self.segs[k]]

    def at(self, x: Scalar, ei: Scalar = 1) -> Response:
        """Return (V, M, slope, deflection) at x.

        Use the right side of a force or couple. At the right end, do not count
        the reaction of the end.
        """
        x = Q(x)
        if x == self.total:
            v, m, t, d = self.left
            if self.model.count_end_loads:
                p, c = self._applied(x)
                v, m = v - p, m + c
        else:
            k = max(j for j in range(len(self.breaks) - 1) if self.breaks[j] <= x)
            v, m, t, d = self._seg(k, x)
        return v, m, t / ei, d / ei

    def at_left(self, x: Scalar, ei: Scalar = 1) -> Response:
        """Return the value left of a support at x, counting a force or couple applied at x."""
        x = Q(x)
        k = max(j for j in range(len(self.breaks) - 1) if self.breaks[j] < x)
        v, m, t, d = self._seg(k, x)
        p, c = self._applied(x)
        return v - p, m + c, t / ei, d / ei

    def support_forces(self) -> list[sympy.Rational]:
        """Return support forces in the order of the model supports."""
        return [self.forces_r[Q(pos)] for pos, _ in self.model.supports]

    def reactions(self) -> Response:
        """(force_a, force_b, moment_a, moment_b) of the first two supports."""
        sup = self.model.supports
        fa = self.forces_r[Q(sup[0][0])]
        ma = self.at(Q(sup[0][0]))[1] if sup[0][1] == "fix" else Q(0)
        fb, mb = Q(0), Q(0)
        if len(sup) > 1:
            pos = Q(sup[1][0])
            fb = self.forces_r[pos]
            if sup[1][1] == "fix":
                k = max(j for j in range(len(self.breaks) - 1) if self.breaks[j] < pos)
                mb = self._seg(k, pos)[1]
        return fa, fb, ma, mb

    def moment_candidates(self) -> list[Candidate]:
        """Return (value, x, kind) for each largest-moment candidate.

        Kinds are 'break' (a piece end), 'left' (just left of a moment jump),
        and 'stat' (zero shear inside a piece).
        """
        out = []
        n = len(self.segs)
        for k, (vp, mp_, _, _) in enumerate(self.segs):
            x0, x1 = self.breaks[k], self.breaks[k + 1]
            out.append((_mp(mp_.eval(x0)), _mp(x0), "break"))
            end = Q(mp_.eval(x1))
            right = self.at(x1)[1] if k == n - 1 else Q(self.segs[k + 1][1].eval(x1))
            out.append((_mp(end), _mp(x1), "break" if end == right else "left"))
            out.extend((_horner(mp_, r), r, "stat") for r in _roots(vp, x0, x1))
        return out

    def deflection_candidates(self) -> list[Candidate]:
        """(E I deflection, x, kind) of every candidate of the largest deflection."""
        out = []
        for k, (_, _, tp, dp) in enumerate(self.segs):
            x0, x1 = self.breaks[k], self.breaks[k + 1]
            out.extend((
                (_mp(dp.eval(x0)), _mp(x0), "break"),
                (_mp(dp.eval(x1)), _mp(x1), "break"),
            ))
            out.extend((_horner(dp, r), r, "stat") for r in _roots(tp, x0, x1))
        return out


def solve(model: Model) -> Solution:
    """Solve equilibrium and support conditions by exact piecewise integration."""
    total = Q(model.total)
    forces = [(Q(a), Q(p)) for a, p in model.forces]
    couples = [(Q(a), Q(c)) for a, c in model.couples]
    dists = [tuple(Q(v) for v in d) for d in model.dists]
    sup = [(Q(pos), kind) for pos, kind in model.supports]
    pts = {Q(0), total} | {a for a, _ in forces} | {a for a, _ in couples} | {pos for pos, _ in sup}
    for a1, a2, _, _ in dists:
        pts |= {a1, a2}
    breaks = sorted(pts)
    part = _integrate(breaks, forces, couples, dists)
    bases, labels = [], []
    for pos, kind in sup:
        bases.append(_integrate(breaks, [(pos, Q(-1))], [], []))
        labels.append(("R", pos))
        if kind == "fix":
            bases.append(_integrate(breaks, [], [(pos, Q(1))], []))
            labels.append(("M", pos))
    bases.extend((
        _integrate(breaks, [], [], [], initial=(1, 0)),
        _integrate(breaks, [], [], [], initial=(0, 1)),
    ))

    def val(load: Integration, pos: sympy.Rational, which: int) -> sympy.Rational:
        segs, left, _ = load
        if pos == breaks[-1]:
            return left[which]
        return Q(segs[breaks.index(pos)][which].eval(pos))

    eqs = []
    for pos, kind in sup:
        eqs.append(lambda ld, pos=pos: val(ld, pos, 3))
        if kind == "fix":
            eqs.append(lambda ld, pos=pos: val(ld, pos, 2))
    eqs.extend((lambda ld: ld[2][0], lambda ld: ld[2][1]))
    a = sympy.Matrix([[eq(b) for b in bases] for eq in eqs])
    rhs = sympy.Matrix([-eq(part) for eq in eqs])
    u = list(a.LUsolve(rhs))
    segs = [
        tuple(
            part[0][k][q] + sum(
                (bases[j][0][k][q] * u[j] for j in range(len(u))),
                sympy.Poly(0, X, domain="QQ"),
            )
            for q in range(4)
        )
        for k in range(len(breaks) - 1)
    ]
    left = tuple(
        part[1][q] + sum((bases[j][1][q] * u[j] for j in range(len(u))), Q(0))
        for q in range(4)
    )
    forces_r = {pos: u[j] for j, (lab, pos) in enumerate(labels) if lab == "R"}
    return Solution(model, breaks, segs, left, forces_r)
