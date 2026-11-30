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

import mpmath
import sympy
from mpmath import mpf

X = sympy.Symbol("x")
Q = sympy.Rational


class Model:
    """A beam: total length, supports [(x, 'pin' | 'fix')], forces [(x, p)], couples
    [(x, m)], dists [(a1, a2, w1, w2)]. `count_end_loads`: a force or a couple at the right
    end is counted in the value at the right end."""

    def __init__(self, total, supports, forces=(), couples=(), dists=(), count_end_loads=True):
        self.total = total
        self.supports = list(supports)
        self.forces = list(forces)
        self.couples = list(couples)
        self.dists = list(dists)
        self.count_end_loads = count_end_loads


def _int(p, x0, c):
    q = p.integrate(X)
    return q - q.eval(x0) + c


def _integrate(breaks, forces, couples, dists, t0=0, d0=0):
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


def _roots(poly, x0, x1):
    """The real roots of a rational polynomial strictly inside (x0, x1), as mpf."""
    if poly.is_zero or poly.degree() < 1:
        return []
    co = [mpf(int(Q(c).p)) / mpf(int(Q(c).q)) for c in poly.all_coeffs()]
    try:
        rs = mpmath.polyroots(co, maxsteps=300, extraprec=600)
    except Exception:  # no convergence (a multiple root): exact real roots of sympy
        rs = [mpmath.mpmathify(sympy.N(r, mpmath.mp.dps + 10)) for r in poly.real_roots()]
    lo, hi = _mp(x0), _mp(x1)
    margin = (hi - lo) * mpf(10) ** -35
    out = []
    for r in rs:
        re, im = mpmath.re(r), mpmath.im(r)
        if abs(im) <= mpf(10) ** -35 * max(1, abs(re)) and lo + margin < re < hi - margin:
            out.append(re)
    return out


def _mp(r):
    r = Q(r)
    return mpf(int(r.p)) / mpf(int(r.q))


def _horner(poly, x):
    acc = mpf(0)
    for c in poly.all_coeffs():
        acc = acc * x + _mp(c)
    return acc


class Solution:
    def __init__(self, model, breaks, segs, left, forces_r):
        self.model = model
        self.breaks = breaks
        self.segs = segs
        self.left = left
        self.forces_r = forces_r
        self.total = breaks[-1]
        self.total_f = float(model.total)

    def _applied(self, x):
        p = sum((Q(q) for pos, q in self.model.forces if Q(pos) == x), Q(0))
        c = sum((Q(q) for pos, q in self.model.couples if Q(pos) == x), Q(0))
        return p, c

    def _seg(self, k, x):
        return [Q(p.eval(x)) for p in self.segs[k]]

    def at(self, x, ei=1):
        """(V, M, slope, deflection) at x: the value on the right side of a force or a couple;
        at the right end the reaction of the end is not counted."""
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

    def at_left(self, x, ei=1):
        """The value just left of a support at x, with a force or a couple applied at x counted."""
        x = Q(x)
        k = max(j for j in range(len(self.breaks) - 1) if self.breaks[j] < x)
        v, m, t, d = self._seg(k, x)
        p, c = self._applied(x)
        return v - p, m + c, t / ei, d / ei

    def support_forces(self):
        return [self.forces_r[Q(pos)] for pos, _ in self.model.supports]

    def reactions(self):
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

    def moment_candidates(self):
        """(value, x, kind) of every candidate of the largest moment: 'break' (a piece end),
        'left' (the value just left of a jump of the moment) or 'stat' (shear = 0 inside a piece)."""
        out = []
        n = len(self.segs)
        for k, (vp, mp_, _, _) in enumerate(self.segs):
            x0, x1 = self.breaks[k], self.breaks[k + 1]
            out.append((_mp(mp_.eval(x0)), _mp(x0), "break"))
            end = Q(mp_.eval(x1))
            right = self.at(x1)[1] if k == n - 1 else Q(self.segs[k + 1][1].eval(x1))
            out.append((_mp(end), _mp(x1), "break" if end == right else "left"))
            for r in _roots(vp, x0, x1):
                out.append((_horner(mp_, r), r, "stat"))
        return out

    def deflection_candidates(self):
        """(E I deflection, x, kind) of every candidate of the largest deflection."""
        out = []
        for k, (_, _, tp, dp) in enumerate(self.segs):
            x0, x1 = self.breaks[k], self.breaks[k + 1]
            out.append((_mp(dp.eval(x0)), _mp(x0), "break"))
            out.append((_mp(dp.eval(x1)), _mp(x1), "break"))
            for r in _roots(tp, x0, x1):
                out.append((_horner(dp, r), r, "stat"))
        return out


def solve(model):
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
    bases.append(_integrate(breaks, [], [], [], t0=1))
    bases.append(_integrate(breaks, [], [], [], d0=1))

    def val(load, pos, which):
        segs, left, _ = load
        if pos == breaks[-1]:
            return left[which]
        return Q(segs[breaks.index(pos)][which].eval(pos))

    eqs = []
    for pos, kind in sup:
        eqs.append(lambda ld, pos=pos: val(ld, pos, 3))
        if kind == "fix":
            eqs.append(lambda ld, pos=pos: val(ld, pos, 2))
    eqs.append(lambda ld: ld[2][0])
    eqs.append(lambda ld: ld[2][1])
    a = sympy.Matrix([[eq(b) for b in bases] for eq in eqs])
    rhs = sympy.Matrix([-eq(part) for eq in eqs])
    u = list(a.LUsolve(rhs))
    segs = []
    for k in range(len(breaks) - 1):
        segs.append(tuple(part[0][k][q] + sum((bases[j][0][k][q] * u[j] for j in range(len(u))),
                                               sympy.Poly(0, X, domain="QQ")) for q in range(4)))
    left = tuple(part[1][q] + sum((bases[j][1][q] * u[j] for j in range(len(u))), Q(0)) for q in range(4))
    forces_r = {pos: u[j] for j, (lab, pos) in enumerate(labels) if lab == "R"}
    return Solution(model, breaks, segs, left, forces_r)
