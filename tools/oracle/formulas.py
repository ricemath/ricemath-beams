"""The closed forms of every function (route O), written once for three number types.

Each form is the form of its spec (spec/<name>.yaml, field `formula`): the ratios x / L and
a / L, one factor for each quantity (design point B5 of PLAN.md), and no difference of
large terms where a product form exists. The same text runs with mpmath values (route O),
numpy float64 and numpy float32 (the tolerance factor k). The file also holds the input
rules, the input sets of the fixtures and the beam model of each row for route S.

Sign rules (PLAN.md, S1 to S7): x from the left end; a positive force and a positive
distributed load act downward; a positive couple acts clockwise; a reaction is positive
upward; M positive sagging; V = dM/dx; deflection positive upward; slope = d deflection / dx.
"""

from __future__ import annotations

import math
import types
from collections.abc import Callable, Iterable, Sequence
from dataclasses import InitVar, dataclass
from itertools import pairwise
from typing import Protocol

import exact
import mpmath
import numpy as np
import sympy
from exact import Model
from mpmath import mpf

Scalar = int | float | mpf | np.floating | sympy.Expr
Values = Sequence[Scalar]
Loads = Sequence[Values]
Response = tuple[Scalar, Scalar, Scalar, Scalar]
Configs = Sequence[tuple[Values, tuple[float, float]]]
Check = Callable[[Values], str | None]


class Numbers(Protocol):
    """Provide number construction and square roots for an oracle evaluation."""

    def sqrt(self, v: Scalar) -> Scalar:
        """Return the square root in this backend's number type."""
        del v
        ...

    def num(self, v: Scalar) -> Scalar:
        """Convert a value to this backend's number type."""
        del v
        ...


Evaluation = Callable[[Numbers, Values], Values]


class MP:
    """mpmath values."""

    @staticmethod
    def sqrt(v: Scalar) -> Scalar:
        """Return the square root in this backend's number type."""
        return mpmath.sqrt(v)

    @staticmethod
    def num(v: Scalar) -> Scalar:
        """Convert a value to this backend's number type."""
        return mpf(v)


class NP:
    """numpy scalars of one type."""

    def __init__(self, t: Callable[[Scalar], Scalar]) -> None:
        """Store the selected numpy scalar constructor."""
        self.t = t

    def sqrt(self, v: Scalar) -> Scalar:
        """Return the square root in this backend's number type."""
        return np.sqrt(v)

    def num(self, v: Scalar) -> Scalar:
        """Convert a value to this backend's number type."""
        return self.t(v)


def typed(loads: Loads, proto: Scalar) -> list[list[Scalar]]:
    """Convert engine load numbers to the type of `proto`."""
    t = type(proto)
    return [[ld[0]] + [t(v) for v in ld[1:]] for ld in loads]


def fac_force(f: Scalar, length: Scalar, e: Scalar, i: Scalar) -> Response:
    """Design point B5: the factors of shear, moment, slope and deflection from a force."""
    m = f * length
    s = (m / e) * (length / i)
    return f, m, s, s * length


def fac_moment(m: Scalar, length: Scalar, e: Scalar, i: Scalar) -> Response:
    """Design point B5: the factors from a moment."""
    s = (m / e) * (length / i)
    return m / length, m, s, s * length


# ---- simply supported span ------------------------------------------------------------------


def simple_point_react(M: Numbers, v: Values) -> Response:
    """Evaluate the simple point support reactions."""
    del M
    L, a, p = v
    return p * ((L - a) / L), p * (a / L), p * 0, p * 0


def simple_point_at(M: Numbers, v: Values) -> Response:
    """Evaluate the simple point section response."""
    del M
    L, a, p, x, e, i = v
    f, m, s, d = fac_force(p, L, e, i)
    al, be, xi, xr = a / L, (L - a) / L, x / L, (L - x) / L
    if x < a:
        dl = (a - x) / L
        return (
            f * be,
            m * (be * xi),
            s * (-be * (al * (1 + be) - 3 * xi * xi) / 6),
            d * (-be * xi * (dl * (al + xi) + 2 * al * be) / 6),
        )
    dr = (x - a) / L
    return (
        f * -al,
        m * (al * xr),
        s * (al * (be * (1 + al) - 3 * xr * xr) / 6),
        d * (-al * xr * (dr * (be + xr) + 2 * al * be) / 6),
    )


def simple_point_ext(M: Numbers, v: Values) -> Response:
    """Evaluate the simple point closed-form extrema."""
    L, a, p, e, i = v
    _f, m, _s, d = fac_force(p, L, e, i)
    al, be = a / L, (L - a) / L
    if al >= be:
        q = M.sqrt(al * (1 + be) / 3)
        return m * (al * be), a, d * (-be * q * q * q / 3), L * q
    q = M.sqrt(be * (1 + al) / 3)
    return m * (al * be), a, d * (-al * q * q * q / 3), L * (1 - q)


def simple_point_at_naive(M: Numbers, v: Values) -> Response:
    """Evaluate the unstable textbook form with L^2 - b^2 - x^2, <x - a>^3 and E * I.

    The generator checks that it fails rows of the fixture.
    """
    del M
    L, a, p, x, e, i = v
    b, ei = L - a, e * i
    d = -p * b * x * (L * L - b * b - x * x) / (6 * L * ei)
    t = -p * b * (L * L - b * b - 3 * x * x) / (6 * L * ei)
    if x < a:
        return p * b / L, p * b * x / L, t, d
    return (
        -p * a / L,
        p * a * (L - x) / L,
        t + p * (x - a) ** 2 / (2 * ei),
        d + p * (x - a) ** 3 / (6 * ei),
    )


def simple_uniform_react(M: Numbers, v: Values) -> Response:
    """Evaluate the simple uniform support reactions."""
    del M
    L, w = v
    f = w * L
    return f / 2, f / 2, f * 0, f * 0


def simple_uniform_at(M: Numbers, v: Values) -> Response:
    """Evaluate the simple uniform section response."""
    del M
    L, w, x, e, i = v
    f, m, s, d = fac_force(w * L, L, e, i)
    xi, xr = x / L, (L - x) / L
    q = xi * xr
    return (
        f * ((xr - xi) / 2),
        m * (q / 2),
        s * (-(xr - xi) * (1 + 2 * q) / 24),
        d * (-q * (1 + q) / 24),
    )


def simple_uniform_ext(M: Numbers, v: Values) -> Response:
    """Evaluate the simple uniform closed-form extrema."""
    del M
    L, w, e, i = v
    _f, m, _s, d = fac_force(w * L, L, e, i)
    return m / 8, L / 2, d * -5 / 384, L / 2


def simple_partial_uniform_react(M: Numbers, v: Values) -> Response:
    """Evaluate the simple partial uniform support reactions."""
    del M
    L, a1, a2, w = v
    f = w * (a2 - a1)
    return f * (((L - a1) + (L - a2)) / (2 * L)), f * ((a1 + a2) / (2 * L)), f * 0, f * 0


def simple_partial_uniform_at(M: Numbers, v: Values) -> Response:
    """Evaluate the simple partial uniform section response."""
    del M
    L, a1, a2, w, x, e, i = v
    c = a2 - a1
    f, m, s, d = fac_force(w * c, L, e, i)
    al1, al2, be1, be2 = a1 / L, a2 / L, (L - a1) / L, (L - a2) / L
    kap, kapr, xi, xr, g = (al1 + al2) / 2, (be1 + be2) / 2, x / L, (L - x) / L, c / L
    if x < a1:
        aa = al1 * (1 + be1) + al2 * (1 + be2)
        br = (
            ((a1 - x) / L) * (al1 + xi)
            + 2 * al1 * be1
            + ((a2 - x) / L) * (al2 + xi)
            + 2 * al2 * be2
        )
        return (
            f * kapr,
            m * (kapr * xi),
            s * (-kapr * (aa - 6 * xi * xi) / 12),
            d * (-kapr * xi * br / 12),
        )
    if x < a2:
        aa = al1 * (1 + be1) + al2 * (1 + be2)
        u = (x - a1) / L
        return (
            f * (kapr - u / g),
            m * (kapr * xi - u * u / (2 * g)),
            s * (-kapr * (aa - 6 * xi * xi) / 12 - u * u * u / (6 * g)),
            d * (-kapr * xi * (aa - 2 * xi * xi) / 12 - u * u * u * u / (24 * g)),
        )
    bb = be1 * (1 + al1) + be2 * (1 + al2)
    br = ((x - a1) / L) * (be1 + xr) + 2 * al1 * be1 + ((x - a2) / L) * (be2 + xr) + 2 * al2 * be2
    return f * -kap, m * (kap * xr), s * (kap * (bb - 6 * xr * xr) / 12), d * (-kap * xr * br / 12)


def simple_triangular_react(M: Numbers, v: Values) -> Response:
    """Evaluate the simple triangular support reactions."""
    del M
    L, w = v
    f = w * L
    return f / 6, f / 3, f * 0, f * 0


def simple_triangular_at(M: Numbers, v: Values) -> Response:
    """Evaluate the simple triangular section response."""
    del M
    L, w, x, e, i = v
    f, m, s, d = fac_force(w * L, L, e, i)
    xi, xr = x / L, (L - x) / L
    x2 = xi * xi
    return (
        f * ((1 - 3 * x2) / 6),
        m * (xi * xr * (1 + xi) / 6),
        s * (-(7 - 30 * x2 + 15 * x2 * x2) / 360),
        d * (-xi * xr * (1 + xi) * (7 - 3 * x2) / 360),
    )


def simple_triangular_ext(M: Numbers, v: Values) -> Response:
    """Evaluate the simple triangular closed-form extrema."""
    L, w, e, i = v
    _f, m, _s, d = fac_force(w * L, L, e, i)
    r3 = M.sqrt(M.num(3))
    q = M.sqrt(1 - M.sqrt(M.num(8) / 15))
    return m / (9 * r3), L / r3, d * (-q * (1 - q) * (1 + q) * (7 - 3 * q * q) / 360), L * q


def simple_couple_react(M: Numbers, v: Values) -> Response:
    """Evaluate the simple couple support reactions."""
    del M
    L, _a, c = v
    r = c / L
    return -r, r, r * 0, r * 0


def simple_couple_at(M: Numbers, v: Values) -> Response:
    """Evaluate the simple couple section response."""
    del M
    L, a, c, x, e, i = v
    f, m, s, d = fac_moment(c, L, e, i)
    al, be, xi, xr = a / L, (L - a) / L, x / L, (L - x) / L
    if x < a:
        return (
            -f,
            m * -xi,
            s * ((1 - 3 * be * be - 3 * xi * xi) / 6),
            d * (xi * (xr * (1 + xi) - 3 * be * be) / 6),
        )
    return (
        -f,
        m * xr,
        s * ((1 - 3 * al * al - 3 * xr * xr) / 6),
        d * (-xr * (xi * (1 + xr) - 3 * al * al) / 6),
    )


def simple_end_moments_react(M: Numbers, v: Values) -> Response:
    """Evaluate the simple end moments support reactions."""
    del M
    L, ma, mb = v
    r = (mb - ma) / L
    return r, -r, r * 0, r * 0


def simple_end_moments_at(M: Numbers, v: Values) -> Response:
    """Evaluate the simple end moments section response."""
    del M
    L, ma, mb, x, e, i = v
    xi, xr = x / L, (L - x) / L
    sa, sb = (ma / e) * (L / i), (mb / e) * (L / i)
    return (
        (mb - ma) / L,
        ma * xr + mb * xi,
        sa * (-(2 - 6 * xi + 3 * xi * xi) / 6) + sb * (-(1 - 3 * xi * xi) / 6),
        (sa * L) * (-xi * xr * (1 + xr) / 6) + (sb * L) * (-xi * xr * (1 + xi) / 6),
    )


# ---- cantilever (fixed at x = 0, free at x = L) ---------------------------------------------


def cantilever_point_react(M: Numbers, v: Values) -> Response:
    """Evaluate the cantilever point support reactions."""
    del M
    _L, a, p = v
    return p, p * 0, -(p * a), p * 0


def cantilever_point_at(M: Numbers, v: Values) -> Response:
    """Evaluate the cantilever point section response."""
    del M
    L, a, p, x, e, i = v
    f, m, s, d = fac_force(p, L, e, i)
    al, xi = a / L, x / L
    if x < a:
        dl = (a - x) / L
        return f, m * -dl, s * (-xi * (al + dl) / 2), d * (-xi * xi * (2 * al + dl) / 6)
    dr = (x - a) / L
    return f * 0, m * 0, s * (-al * al / 2), d * (-al * al * (2 * xi + dr) / 6)


def cantilever_point_ext(M: Numbers, v: Values) -> Response:
    """Evaluate the cantilever point closed-form extrema."""
    del M
    L, a, p, e, i = v
    _f, m, _s, d = fac_force(p, L, e, i)
    al, be = a / L, (L - a) / L
    return m * -al, L * 0, d * (-al * al * (2 + be) / 6), L


def cantilever_uniform_react(M: Numbers, v: Values) -> Response:
    """Evaluate the cantilever uniform support reactions."""
    del M
    L, w = v
    f = w * L
    return f, f * 0, -(f * L) / 2, f * 0


def cantilever_uniform_at(M: Numbers, v: Values) -> Response:
    """Evaluate the cantilever uniform section response."""
    del M
    L, w, x, e, i = v
    f, m, s, d = fac_force(w * L, L, e, i)
    xi, xr = x / L, (L - x) / L
    return (
        f * xr,
        m * (-xr * xr / 2),
        s * (-xi * (1 + xr + xr * xr) / 6),
        d * (-xi * xi * (3 + 2 * xr + xr * xr) / 24),
    )


def cantilever_uniform_ext(M: Numbers, v: Values) -> Response:
    """Evaluate the cantilever uniform closed-form extrema."""
    del M
    L, w, e, i = v
    _f, m, _s, d = fac_force(w * L, L, e, i)
    return -m / 2, L * 0, -d / 8, L


def cantilever_end_couple_react(M: Numbers, v: Values) -> Response:
    """Evaluate the cantilever end couple support reactions."""
    del M
    _L, c = v
    return c * 0, c * 0, -c, c * 0


def cantilever_end_couple_at(M: Numbers, v: Values) -> Response:
    """Evaluate the cantilever end couple section response."""
    del M
    L, c, x, e, i = v
    f, m, s, d = fac_moment(c, L, e, i)
    xi = x / L
    return f * 0, -m, s * -xi, d * (-xi * xi / 2)


def cantilever_end_couple_ext(M: Numbers, v: Values) -> Response:
    """Evaluate the cantilever end couple closed-form extrema."""
    del M
    L, c, e, i = v
    _f, m, _s, d = fac_moment(c, L, e, i)
    return -m, L * 0, -d / 2, L


def cantilever_partial_uniform_react(M: Numbers, v: Values) -> Response:
    """Evaluate the cantilever partial uniform support reactions."""
    del M
    _L, a1, a2, w = v
    f = w * (a2 - a1)
    return f, f * 0, -(f * ((a1 + a2) / 2)), f * 0


def _cpu_parts(L: Scalar, a1: Scalar, a2: Scalar) -> tuple[Scalar, ...]:
    al1, al2, g = a1 / L, a2 / L, (a2 - a1) / L
    kap = (al1 + al2) / 2
    t1 = -al1 * al2 / 2
    d1 = -al1 * al1 * (2 * kap + g / 2) / 6
    t2 = t1 - g * g / 6
    d2 = d1 + t1 * g - g * g * g / 8
    return al1, al2, g, kap, t1, d1, t2, d2


def cantilever_partial_uniform_at(M: Numbers, v: Values) -> Response:
    """Evaluate the cantilever partial uniform section response."""
    del M
    L, a1, a2, w, x, e, i = v
    f, m, s, d = fac_force(w * (a2 - a1), L, e, i)
    _al1, _al2, g, kap, t1, d1, t2, d2 = _cpu_parts(L, a1, a2)
    xi = x / L
    if x < a1:
        dk = ((a1 - x) + (a2 - x)) / (2 * L)
        return f, m * -dk, s * (-xi * (kap + dk) / 2), d * (-xi * xi * (2 * kap + dk) / 6)
    if x <= a2:
        u, r = (x - a1) / L, (a2 - x) / L
        return (
            f * (r / g),
            m * (-r * r / (2 * g)),
            s * (t1 - u * (g * g + g * r + r * r) / (6 * g)),
            d * (d1 + t1 * u - u * u * (3 * g * g + 2 * g * r + r * r) / (24 * g)),
        )
    return f * 0, m * 0, s * t2, d * (d2 + t2 * ((x - a2) / L))


def cantilever_partial_uniform_ext(M: Numbers, v: Values) -> Response:
    """Evaluate the cantilever partial uniform closed-form extrema."""
    del M
    L, a1, a2, w, e, i = v
    _f, m, _s, d = fac_force(w * (a2 - a1), L, e, i)
    _al1, _al2, _g, kap, _t1, _d1, t2, d2 = _cpu_parts(L, a1, a2)
    return m * -kap, L * 0, d * (d2 + t2 * ((L - a2) / L)), L


def cantilever_triangular_react(M: Numbers, v: Values) -> Response:
    """Evaluate the cantilever triangular support reactions."""
    del M
    L, w = v
    f = w * L
    return f / 2, f * 0, -(f * L) / 6, f * 0


def cantilever_triangular_at(M: Numbers, v: Values) -> Response:
    """Evaluate the cantilever triangular section response."""
    del M
    L, w, x, e, i = v
    f, m, s, d = fac_force(w * L, L, e, i)
    xi, xr = x / L, (L - x) / L
    r2 = xr * xr
    return (
        f * (r2 / 2),
        m * (-r2 * xr / 6),
        s * (-xi * (1 + xr) * (1 + r2) / 24),
        d * (-xi * xi * (4 + 3 * xr + 2 * r2 + r2 * xr) / 120),
    )


def cantilever_triangular_ext(M: Numbers, v: Values) -> Response:
    """Evaluate the cantilever triangular closed-form extrema."""
    del M
    L, w, e, i = v
    _f, m, _s, d = fac_force(w * L, L, e, i)
    return -m / 6, L * 0, -d / 30, L


# ---- fixed-fixed span and propped cantilever ------------------------------------------------


def fixed_point_react(M: Numbers, v: Values) -> Response:
    """Evaluate the fixed point support reactions."""
    del M
    L, a, p = v
    al, be = a / L, (L - a) / L
    m = p * L
    return (
        p * (be * be * (1 + 2 * al)),
        p * (al * al * (1 + 2 * be)),
        m * (-al * be * be),
        m * (-al * al * be),
    )


def fixed_point_at(M: Numbers, v: Values) -> Response:
    """Evaluate the fixed point section response."""
    del M
    L, a, p, x, e, i = v
    f, m, s, d = fac_force(p, L, e, i)
    al, be, xi, xr = a / L, (L - a) / L, x / L, (L - x) / L
    if x < a:
        dl = (a - x) / L
        b2 = be * be
        return (
            f * (b2 * (1 + 2 * al)),
            m * (-b2 * (dl - 2 * al * xi)),
            s * (-b2 * xi * (2 * al * xr - xi) / 2),
            d * (-b2 * xi * xi * (2 * al * xr + dl) / 6),
        )
    dr = (x - a) / L
    a2 = al * al
    return (
        f * (-a2 * (1 + 2 * be)),
        m * (-a2 * (dr - 2 * be * xr)),
        s * (a2 * xr * (2 * be * xi - xr) / 2),
        d * (-a2 * xr * xr * (2 * be * xi + dr) / 6),
    )


def fixed_point_ext(M: Numbers, v: Values) -> Response:
    """Evaluate the fixed point closed-form extrema."""
    del M
    L, a, p, e, i = v
    _f, m, _s, d = fac_force(p, L, e, i)
    al, be = a / L, (L - a) / L
    if al <= be:
        mv, mx = m * (-al * be * be), L * 0
    else:
        mv, mx = m * (-al * al * be), L
    if al >= be:
        q = 2 * al / (1 + 2 * al)
        return mv, mx, d * (-al * be * be * q * q / 6), L * q
    q = 2 * be / (1 + 2 * be)
    return mv, mx, d * (-al * al * be * q * q / 6), L * (1 - q)


def fixed_uniform_react(M: Numbers, v: Values) -> Response:
    """Evaluate the fixed uniform support reactions."""
    del M
    L, w = v
    f = w * L
    return f / 2, f / 2, -(f * L) / 12, -(f * L) / 12


def fixed_uniform_at(M: Numbers, v: Values) -> Response:
    """Evaluate the fixed uniform section response."""
    del M
    L, w, x, e, i = v
    f, m, s, d = fac_force(w * L, L, e, i)
    xi, xr = x / L, (L - x) / L
    q = xi * xr
    return (
        f * ((xr - xi) / 2),
        m * (-(1 - 6 * q) / 12),
        s * (-q * (xr - xi) / 12),
        d * (-q * q / 24),
    )


def fixed_uniform_ext(M: Numbers, v: Values) -> Response:
    """Evaluate the fixed uniform closed-form extrema."""
    del M
    L, w, e, i = v
    _f, m, _s, d = fac_force(w * L, L, e, i)
    return -m / 12, L * 0, -d / 384, L / 2


def propped_point_react(M: Numbers, v: Values) -> Response:
    """Evaluate the propped point support reactions."""
    del M
    L, a, p = v
    al, be = a / L, (L - a) / L
    return (
        p * (be * (2 + al * (1 + be)) / 2),
        p * (al * al * (2 + be) / 2),
        (p * L) * (-al * be * (1 + be) / 2),
        p * 0,
    )


def propped_point_at(M: Numbers, v: Values) -> Response:
    """Evaluate the propped point section response."""
    del M
    L, a, p, x, e, i = v
    f, m, s, d = fac_force(p, L, e, i)
    al, be, xi, xr = a / L, (L - a) / L, x / L, (L - x) / L
    if x < a:
        dl = (a - x) / L
        c3 = 2 + al * (1 + be)
        return (
            f * (be * c3 / 2),
            m * (-be * (al * (1 + be) - c3 * xi) / 2),
            s * (-be * xi * (2 * al * (1 + be) - c3 * xi) / 4),
            d * (-be * xi * xi * (3 * (1 + be) * dl + be * (3 + be) * xi) / 12),
        )
    dr = (x - a) / L
    a2 = al * al
    return (
        f * (-a2 * (2 + be) / 2),
        m * (a2 * (2 + be) * xr / 2),
        s * (a2 * (be - (2 + be) * xr * xr) / 4),
        d * (-a2 * xr * ((2 + be) * dr * (be + xr) + al * be * (3 + be)) / 12),
    )


def propped_uniform_react(M: Numbers, v: Values) -> Response:
    """Evaluate the propped uniform support reactions."""
    del M
    L, w = v
    f = w * L
    return 5 * f / 8, 3 * f / 8, -(f * L) / 8, f * 0


def propped_uniform_at(M: Numbers, v: Values) -> Response:
    """Evaluate the propped uniform section response."""
    del M
    L, w, x, e, i = v
    f, m, s, d = fac_force(w * L, L, e, i)
    xi, xr = x / L, (L - x) / L
    return (
        f * ((5 - 8 * xi) / 8),
        m * (xr * (4 * xi - 1) / 8),
        s * (-xi * (6 - 15 * xi + 8 * xi * xi) / 48),
        d * (-xi * xi * xr * (1 + 2 * xr) / 48),
    )


def propped_uniform_ext(M: Numbers, v: Values) -> Response:
    """Evaluate the propped uniform closed-form extrema."""
    L, w, e, i = v
    _f, m, _s, d = fac_force(w * L, L, e, i)
    q = (15 - M.sqrt(M.num(33))) / 16
    r = 1 - q
    return -m / 8, L * 0, d * (-q * q * r * (1 + 2 * r) / 48), L * q


# ---- span with one overhang (supports at x = 0 and x = span, free end at span + overhang) ---


def overhang_point_react(M: Numbers, v: Values) -> Response:
    """Evaluate the overhang point support reactions."""
    del M
    L, c, p = v
    return -(p * (c / L)), p * ((L + c) / L), p * 0, p * 0


def overhang_point_at(M: Numbers, v: Values) -> Response:
    """Evaluate the overhang point section response."""
    del M
    L, c, p, x, e, i = v
    f, m, s, d = fac_force(p, L, e, i)
    g = c / L
    if x < L:
        xi, xr = x / L, (L - x) / L
        return (
            f * -g,
            m * (-g * xi),
            s * (g * (1 - 3 * xi * xi) / 6),
            d * (g * xi * xr * (1 + xi) / 6),
        )
    sg = (x - L) / L
    rho = (c - (x - L)) / L
    # the shear at the free end counts the force there (sign rule S4)
    return (
        f * 0 if x >= L + c else f,
        m * -rho,
        s * (-g / 3 - sg * (g + rho) / 2),
        d * (-sg * (2 * g + sg * (2 * g + rho)) / 6),
    )


def overhang_point_ext(M: Numbers, v: Values) -> Response:
    """Evaluate the overhang point closed-form extrema."""
    L, c, p, e, i = v
    _f, m, _s, d = fac_force(p, L, e, i)
    g = c / L
    r3 = M.sqrt(M.num(3))
    tip, mid = g * g * (1 + g) / 3, g / (9 * r3)
    if tip > mid:
        return m * -g, L, d * -tip, L + c
    return m * -g, L, d * mid, L / r3


def overhang_uniform_react(M: Numbers, v: Values) -> Response:
    """Evaluate the overhang uniform support reactions."""
    del M
    L, c, w = v
    f, g = w * L, c / L
    return f * ((1 - g) * (1 + g) / 2), f * ((1 + g) * (1 + g) / 2), f * 0, f * 0


def overhang_uniform_at(M: Numbers, v: Values) -> Response:
    """Evaluate the overhang uniform section response."""
    del M
    L, c, w, x, e, i = v
    f, m, s, d = fac_force(w * L, L, e, i)
    g = c / L
    g2 = g * g
    if x < L:
        xi, xr = x / L, (L - x) / L
        return (
            f * ((1 - g) * (1 + g) / 2 - xi),
            m * (xi * (xr - g2) / 2),
            s * (-((1 - 2 * g2) - 6 * (1 - g2) * xi * xi + 4 * xi * xi * xi) / 24),
            d * (-xi * xr * ((1 + xi * xr) - 2 * g2 * (1 + xi)) / 24),
        )
    sg = (x - L) / L
    rho = (c - (x - L)) / L
    return (
        f * rho,
        m * (-rho * rho / 2),
        s * ((1 - 4 * g2) / 24 - sg * (g2 + g * rho + rho * rho) / 6),
        d * (sg * ((1 - 4 * g2) - sg * (3 * g2 + 2 * g * rho + rho * rho)) / 24),
    )


# ---- the input rules ------------------------------------------------------------------------


def _len(name: str, v: Scalar) -> str | None:
    return None if math.isfinite(v) and v > 0 else "InvalidInput:" + name


def _pos(name: str, v: Scalar, length: Scalar) -> str | None:
    return None if math.isfinite(v) and 0 <= v <= length else "InvalidInput:" + name


def _fin(name: str, v: Scalar) -> str | None:
    return None if math.isfinite(v) else "InvalidInput:" + name


def _first(*tags: str | None) -> str | None:
    return next((t for t in tags if t is not None), None)


def _chk_point(name: str) -> Check:
    return lambda v: _first(_len(name, v[0]), _pos("a", v[1], v[0]), _fin("p", v[2]))


def _chk_one(name: str, load: str) -> Check:
    return lambda v: _first(_len(name, v[0]), _fin(load, v[1]))


def _chk_partial(name: str) -> Check:
    def chk(v: Values) -> str | None:
        """Evaluate the chk section response."""
        t = _first(_len(name, v[0]), _pos("a1", v[1], v[0]), _pos("a2", v[2], v[0]))
        if t is None and not v[2] > v[1]:
            t = "InvalidInput:a2"
        return _first(t, _fin("w", v[3]))

    return chk


# ---- the beam types -------------------------------------------------------------------------

STIFF = [(1.0, 1.0), (210000.0, 8.5e7), (2.1e11, 3.2e-5), (29000.0, 428.0)]
SPANS = [1.0, 3.7, 12.0, 250.0]
BIG = ((1e15, 1e15), (1e-12, 1e-12))


def _cfg(ctors: Iterable[Values], extra: Configs = ()) -> Configs:
    return [(tuple(c), STIFF[k % 4]) for k, c in enumerate(ctors)] + [
        (tuple(c), ei) for c, ei in extra
    ]


@dataclass
class _CaseInputs:
    name: str
    ctor: list[str]
    kinds: list[str]
    check: Check
    react: Evaluation
    at: Evaluation
    model: Callable[[Values], Model]
    configs: InitVar[Configs]
    ext: Evaluation | None = None
    length: Callable[[Values], Scalar] | None = None
    specials: Callable[[Values], list[Scalar]] | None = None
    breaks: Callable[[Values], list[Scalar]] | None = None
    total: InitVar[Callable[[Values], sympy.Rational] | None] = None
    couples: Callable[[Values], list[Scalar]] | None = None


class Case(_CaseInputs):
    """Describe a closed-form beam and its independent validation inputs."""

    def __post_init__(self, configs: Configs, total: Callable | None) -> None:
        self._configs = configs
        self._total = total
        self.couples = self.couples or (lambda _c: [])
        self.length = self.length or (lambda c: c[0])
        self.specials = self.specials or (lambda _c: [])
        self.breaks = self.breaks or self.specials

    def configs(self) -> Configs:
        """Return the constructor inputs paired with stiffness inputs."""
        return self._configs

    def bad_values(self, j: int, base: Values) -> list[float]:
        """Return invalid inputs for one constructor field."""
        kind, length = self.kinds[j], base[0]
        if kind == "len":
            return [0.0, -1.0, math.nan, math.inf]
        if kind == "pos":
            return [-0.5 * length, 1.5 * length, math.nan]
        if kind == "pos2":
            return [base[j - 1], 1.5 * length, math.nan]
        return [math.nan, math.inf]

    def total(self, c: Values) -> sympy.Rational:
        """Return the exact total length as a sympy Rational."""
        return sympy.Rational(self.length(c)) if self._total is None else self._total(c)


def overflow_inputs(case: Case, kind: str) -> list[float]:
    """Build inputs whose exact result exceeds the largest finite value of the type."""
    big_len, big_load = (1e20, 1e30) if kind == "f32" else (1e200, 1e200)
    base = case.configs()[0][0]
    return [
        v * big_len if k in ("len", "pos", "pos2") else big_load
        for v, k in zip(base, case.kinds, strict=False)
    ]


def _pin2(L: Scalar) -> list[tuple[Scalar, str]]:
    return [(0, "pin"), (L, "pin")]


_P = [1.0, 10.0, -2.5, 1000.0]
_point_cfg = _cfg(
    [
        (L, f * L, _P[(j + k) % 4])
        for j, L in enumerate(SPANS)
        for k, f in enumerate((0.5, 0.25, 0.7))
    ]
    + [
        (3.7, 3.7e-9, 10.0),
        (12.0, 1.2e-11, 1.0),
        (12.0, 12.0 * (1 - 2.0**-30), 1.0),
        (250.0, 0.0, 5.0),
        (250.0, 250.0, 5.0),
        (1.0, 0.5000001, 1.0),
        (3.7, 1.0, 0.0),
        (1e6, 3.3e5, 1e3),
        (1e-3, 4e-4, 1.0),
    ],
    [((1e10, 4e9, 1.0), BIG[0]), ((1e-10, 6e-11, 1.0), BIG[1])],
)
_W = [1.0, 12.5, -3.0]
_uniform_cfg = _cfg(
    [(L, _W[(j + k) % 3]) for j, L in enumerate(SPANS) for k in range(2)]
    + [(1e6, 2.0), (1e-3, 1.0)],
    [((1e10, 1e-9), BIG[0]), ((1e-10, 1e9), BIG[1])],
)
_partial_cfg = _cfg(
    [
        (L, f1 * L, f2 * L, _W[(j + k) % 3])
        for j, L in enumerate(SPANS)
        for k, (f1, f2) in enumerate(((0.0, 1.0), (0.2, 0.5), (0.5, 1.0), (0.0, 0.3)))
    ]
    + [
        (12.0, 6.0, 6.000001, 1e6),
        (3.7, 1e-9, 3.7e-9, 10.0),
        (250.0, 249.0, 250.0, 2.0),
        (1e6, 2e5, 9e5, 1.0),
    ],
    [((1e10, 2e9, 7e9, 1e-9), BIG[0]), ((1e-10, 2e-11, 7e-11, 1e9), BIG[1])],
)
_couple_cfg = _cfg(
    [
        (L, f * L, _P[(j + k) % 4])
        for j, L in enumerate(SPANS)
        for k, f in enumerate((0.5, 0.3, 0.8))
    ]
    + [(3.7, 0.0, 10.0), (3.7, 3.7, 10.0), (12.0, 1.2e-8, 1.0), (1e6, 3.3e5, 1e3)],
    [((1e10, 4e9, 1.0), BIG[0]), ((1e-10, 6e-11, 1.0), BIG[1])],
)
_end_cfg = _cfg(
    [(L, ma, mb) for L in SPANS for ma, mb in ((10.0, 10.0), (-4.0, 7.0), (5.0, 0.0), (0.0, -3.0))]
    + [(12.0, 1.0, -1.0000001), (1e6, 2e3, 5e3)],
    [((1e10, 3.0, 1.0), BIG[0]), ((1e-10, 3.0, 1.0), BIG[1])],
)
_over_cfg = _cfg(
    [
        (L, g * L, _P[(j + k) % 4])
        for j, L in enumerate(SPANS)
        for k, g in enumerate((0.1, 0.3, 1.0))
    ]
    + [(12.0, 1.2e-6, 1.0), (1e6, 2e5, 10.0)],
    [((1e10, 3e9, 1.0), BIG[0]), ((1e-10, 4e-11, 1.0), BIG[1])],
)
_overw_cfg = _cfg(
    [
        (L, g * L, _W[(j + k) % 3])
        for j, L in enumerate(SPANS)
        for k, g in enumerate((0.1, 0.3, 1.0))
    ]
    + [(12.0, 1.2e-6, 1.0), (1e6, 2e5, 10.0)],
    [((1e10, 3e9, 1e-9), BIG[0]), ((1e-10, 4e-11, 1e9), BIG[1])],
)

CASES = [
    Case(
        "simple_point",
        ["span", "a", "p"],
        ["len", "pos", "load"],
        _chk_point("span"),
        simple_point_react,
        simple_point_at,
        lambda c: Model(c[0], _pin2(c[0]), forces=[(c[1], c[2])]),
        _point_cfg,
        ext=simple_point_ext,
        specials=lambda c: [c[1]],
    ),
    Case(
        "simple_uniform",
        ["span", "w"],
        ["len", "load"],
        _chk_one("span", "w"),
        simple_uniform_react,
        simple_uniform_at,
        lambda c: Model(c[0], _pin2(c[0]), dists=[(0, c[0], c[1], c[1])]),
        _uniform_cfg,
        ext=simple_uniform_ext,
    ),
    Case(
        "simple_partial_uniform",
        ["span", "a1", "a2", "w"],
        ["len", "pos", "pos2", "load"],
        _chk_partial("span"),
        simple_partial_uniform_react,
        simple_partial_uniform_at,
        lambda c: Model(c[0], _pin2(c[0]), dists=[(c[1], c[2], c[3], c[3])]),
        _partial_cfg,
        specials=lambda c: [c[1], c[2]],
    ),
    Case(
        "simple_triangular",
        ["span", "w"],
        ["len", "load"],
        _chk_one("span", "w"),
        simple_triangular_react,
        simple_triangular_at,
        lambda c: Model(c[0], _pin2(c[0]), dists=[(0, c[0], 0, c[1])]),
        _uniform_cfg,
        ext=simple_triangular_ext,
    ),
    Case(
        "simple_couple",
        ["span", "a", "m"],
        ["len", "pos", "load"],
        lambda v: _first(_len("span", v[0]), _pos("a", v[1], v[0]), _fin("m", v[2])),
        simple_couple_react,
        simple_couple_at,
        lambda c: Model(c[0], _pin2(c[0]), couples=[(c[1], c[2])]),
        _couple_cfg,
        specials=lambda c: [c[1]],
        couples=lambda c: [c[1]],
    ),
    Case(
        "simple_end_moments",
        ["span", "ma", "mb"],
        ["len", "load", "load"],
        lambda v: _first(_len("span", v[0]), _fin("ma", v[1]), _fin("mb", v[2])),
        simple_end_moments_react,
        simple_end_moments_at,
        lambda c: Model(
            c[0], _pin2(c[0]), couples=[(0, c[1]), (c[0], -c[2])], count_end_loads=False
        ),
        _end_cfg,
    ),
    Case(
        "cantilever_point",
        ["length", "a", "p"],
        ["len", "pos", "load"],
        _chk_point("length"),
        cantilever_point_react,
        cantilever_point_at,
        lambda c: Model(c[0], [(0, "fix")], forces=[(c[1], c[2])]),
        _point_cfg,
        ext=cantilever_point_ext,
        specials=lambda c: [c[1]],
    ),
    Case(
        "cantilever_uniform",
        ["length", "w"],
        ["len", "load"],
        _chk_one("length", "w"),
        cantilever_uniform_react,
        cantilever_uniform_at,
        lambda c: Model(c[0], [(0, "fix")], dists=[(0, c[0], c[1], c[1])]),
        _uniform_cfg,
        ext=cantilever_uniform_ext,
    ),
    Case(
        "cantilever_end_couple",
        ["length", "m"],
        ["len", "load"],
        _chk_one("length", "m"),
        cantilever_end_couple_react,
        cantilever_end_couple_at,
        lambda c: Model(c[0], [(0, "fix")], couples=[(c[0], c[1])], count_end_loads=False),
        _uniform_cfg,
        ext=cantilever_end_couple_ext,
    ),
    Case(
        "cantilever_partial_uniform",
        ["length", "a1", "a2", "w"],
        ["len", "pos", "pos2", "load"],
        _chk_partial("length"),
        cantilever_partial_uniform_react,
        cantilever_partial_uniform_at,
        lambda c: Model(c[0], [(0, "fix")], dists=[(c[1], c[2], c[3], c[3])]),
        _partial_cfg,
        ext=cantilever_partial_uniform_ext,
        specials=lambda c: [c[1], c[2]],
    ),
    Case(
        "cantilever_triangular",
        ["length", "w"],
        ["len", "load"],
        _chk_one("length", "w"),
        cantilever_triangular_react,
        cantilever_triangular_at,
        lambda c: Model(c[0], [(0, "fix")], dists=[(0, c[0], c[1], 0)]),
        _uniform_cfg,
        ext=cantilever_triangular_ext,
    ),
    Case(
        "fixed_point",
        ["span", "a", "p"],
        ["len", "pos", "load"],
        _chk_point("span"),
        fixed_point_react,
        fixed_point_at,
        lambda c: Model(c[0], [(0, "fix"), (c[0], "fix")], forces=[(c[1], c[2])]),
        _point_cfg,
        ext=fixed_point_ext,
        specials=lambda c: [c[1]],
    ),
    Case(
        "fixed_uniform",
        ["span", "w"],
        ["len", "load"],
        _chk_one("span", "w"),
        fixed_uniform_react,
        fixed_uniform_at,
        lambda c: Model(c[0], [(0, "fix"), (c[0], "fix")], dists=[(0, c[0], c[1], c[1])]),
        _uniform_cfg,
        ext=fixed_uniform_ext,
    ),
    Case(
        "propped_point",
        ["span", "a", "p"],
        ["len", "pos", "load"],
        _chk_point("span"),
        propped_point_react,
        propped_point_at,
        lambda c: Model(c[0], [(0, "fix"), (c[0], "pin")], forces=[(c[1], c[2])]),
        _point_cfg,
        specials=lambda c: [c[1]],
    ),
    Case(
        "propped_uniform",
        ["span", "w"],
        ["len", "load"],
        _chk_one("span", "w"),
        propped_uniform_react,
        propped_uniform_at,
        lambda c: Model(c[0], [(0, "fix"), (c[0], "pin")], dists=[(0, c[0], c[1], c[1])]),
        _uniform_cfg,
        ext=propped_uniform_ext,
    ),
    Case(
        "overhang_point",
        ["span", "overhang", "p"],
        ["len", "len", "load"],
        lambda v: _first(_len("span", v[0]), _len("overhang", v[1]), _fin("p", v[2])),
        overhang_point_react,
        overhang_point_at,
        lambda c: Model(
            sympy.Rational(c[0]) + sympy.Rational(c[1]),
            _pin2(c[0]),
            forces=[(sympy.Rational(c[0]) + sympy.Rational(c[1]), c[2])],
        ),
        _over_cfg,
        ext=overhang_point_ext,
        length=lambda c: c[0] + c[1],
        specials=lambda c: [c[0]],
        total=lambda c: sympy.Rational(c[0]) + sympy.Rational(c[1]),
    ),
    Case(
        "overhang_uniform",
        ["span", "overhang", "w"],
        ["len", "len", "load"],
        lambda v: _first(_len("span", v[0]), _len("overhang", v[1]), _fin("w", v[2])),
        overhang_uniform_react,
        overhang_uniform_at,
        lambda c: Model(
            sympy.Rational(c[0]) + sympy.Rational(c[1]),
            _pin2(c[0]),
            dists=[(0, sympy.Rational(c[0]) + sympy.Rational(c[1]), c[2], c[2])],
        ),
        _overw_cfg,
        length=lambda c: c[0] + c[1],
        specials=lambda c: [c[0]],
        total=lambda c: sympy.Rational(c[0]) + sympy.Rational(c[1]),
    ),
]


# ---- the superposition engine (singularity functions) ---------------------------------------

ENGINE = types.SimpleNamespace(name="loaded_beam", length=lambda c: c[0])
ENGINE_CONFIGS = [
    (6.0, [[0, 2.0, 10.0, 0.0, 0.0]], STIFF[0]),
    (6.0, [[0, 1.5, 4.0, 0.0, 0.0], [0, 4.0, 6.0, 0.0, 0.0]], STIFF[1]),
    (10.0, [[2, 0.0, 10.0, 3.0, 3.0]], STIFF[2]),
    (10.0, [[2, 2.0, 7.0, 1.0, 4.0], [0, 5.0, -2.0, 0.0, 0.0]], STIFF[3]),
    (8.0, [[1, 3.0, 12.0, 0.0, 0.0]], STIFF[0]),
    (8.0, [[1, 2.0, 5.0, 0.0, 0.0], [0, 6.0, 3.0, 0.0, 0.0], [2, 1.0, 4.0, 2.0, 0.0]], STIFF[1]),
    (250.0, [[2, 0.0, 250.0, 0.0, 0.8], [0, 125.0, 40.0, 0.0, 0.0]], STIFF[1]),
    (3.7, [[0, 1.0, 5.0, 0.0, 0.0], [0, 1.0000001, 5.0, 0.0, 0.0]], STIFF[0]),
    (12.0, [[2, 6.0, 6.000001, 1e6, 1e6]], STIFF[2]),
    (12.0, [[2, 3.0, 9.0, 2.0, -2.0]], STIFF[0]),
    (5.0, [[0, 0.0, 3.0, 0.0, 0.0], [0, 5.0, 2.0, 0.0, 0.0], [0, 2.5, 1.0, 0.0, 0.0]], STIFF[3]),
]
SUPPORTS = {0: ("pin", "pin"), 1: ("fix", None), 2: ("fix", "fix"), 3: ("fix", "pin")}


def engine_check(length: Scalar, loads: Loads) -> str | None:
    """Validate a span and its point, couple and distributed loads."""
    t = _len("length", length)
    if t is not None:
        return t
    for ld in loads:
        kind, p = ld[0], ld[1:]
        used = p[:2] if kind in (0, 1) else p
        ok = all(math.isfinite(v) for v in used) and 0 <= p[0] <= length
        if kind == 2:
            ok = ok and 0 <= p[1] <= length and p[1] > p[0]
        if not ok:
            return "InvalidInput:loads"
    return None


def engine_model(sup: int, length: Scalar, loads: Loads) -> Model:
    """Build the independent exact model for the support pair."""
    left, right = SUPPORTS[sup]
    supports = [(0, left)] + ([(length, right)] if right else [])
    return Model(
        length,
        supports,
        forces=[(ld[1], ld[2]) for ld in loads if ld[0] == 0],
        couples=[(ld[1], ld[2]) for ld in loads if ld[0] == 1],
        dists=[tuple(ld[1:]) for ld in loads if ld[0] == 2],
    )


def load_terms(ld: Values, x: Scalar) -> Response:
    """(LV, LM, LT, LD): the singularity terms of one load at x (PLAN.md design point B7)."""
    kind, p1, p2, p3, p4 = ld
    z = x * 0
    if kind == 0:
        if x < p1:
            return z, z, z, z
        u = x - p1
        return p2 + z, p2 * u, p2 * u * u / 2, p2 * u * u * u / 6
    if kind == 1:
        if x < p1:
            return z, z, z, z
        u = x - p1
        return z, -p2 + z, -p2 * u, -p2 * u * u / 2
    if x < p1:
        return z, z, z, z
    return _distributed_terms((p1, p2, p3, p4), x)


def _distributed_terms(parameters: Values, x: Scalar) -> Response:
    p1, p2, p3, p4 = parameters
    c = p2 - p1
    k = (p4 - p3) / c
    u = x - p1 if x <= p2 else c
    v2 = p3 * u + k * u * u / 2
    m2 = p3 * u * u / 2 + k * u * u * u / 6
    t2 = p3 * u * u * u / 6 + k * u * u * u * u / 24
    d2 = p3 * u * u * u * u / 24 + k * u * u * u * u * u / 120
    if x <= p2:
        return v2, m2, t2, d2
    s = x - p2
    return (
        v2,
        m2 + v2 * s,
        t2 + m2 * s + v2 * s * s / 2,
        d2 + t2 * s + m2 * s * s / 2 + v2 * s * s * s / 6,
    )


def _sum_terms(loads: Loads, x: Scalar) -> list[Scalar]:
    out = [x * 0, x * 0, x * 0, x * 0]
    for ld in loads:
        out = [a + b for a, b in zip(out, load_terms(ld, x), strict=False)]
    return out


def _start(sup: int, L: Scalar, s: Values, sign: int = -1) -> tuple[Scalar, Scalar, Scalar]:
    """(RA, MA, T0) from the sums at x = L; sign = +1 gives the sums of absolute values."""
    lv, lm, lt, ld = s
    if sup == 0:
        ra = lm / L
        return ra, L * 0, (ld + sign * ra * L * L * L / 6) / L
    if sup == 1:
        return lv, lm + sign * lv * L, L * 0
    if sup == 2:
        ra = (6 * lt * L + sign * 12 * ld) / (L * L * L)
        return ra, lt / L + sign * ra * L / 2, L * 0
    ra = 3 * (lm * L * L / 2 + sign * ld) / (L * L * L)
    return ra, lm + sign * ra * L, L * 0


def engine_react(M: Numbers, sup: int, L: Scalar, loads: Loads) -> Response:
    """Evaluate support reactions from the accumulated load terms."""
    del M
    s = _sum_terms(loads, L)
    ra, ma, _ = _start(sup, L, s)
    mb = ma + ra * L - s[1] if sup == 2 else L * 0
    return ra, s[0] - ra, ma, mb


def engine_at(M: Numbers, sup: int, L: Scalar, loads: Loads, *section: Scalar) -> Response:
    """Evaluate shear, moment, slope and deflection at a section."""
    del M
    x, e, i = section
    ra, ma, t0 = _start(sup, L, _sum_terms(loads, L))
    lv, lm, lt, ld = _sum_terms(loads, x)
    return (
        ra - lv,
        ma + ra * x - lm,
        (t0 + ma * x + ra * x * x / 2 - lt) / e / i,
        (t0 * x + ma * x * x / 2 + ra * x * x * x / 6 - ld) / e / i,
    )


def _abs_load(ld: Values) -> list[Scalar]:
    return [ld[0], ld[1], abs(ld[2]) if ld[0] != 2 else ld[2], abs(ld[3]), abs(ld[4])]


def engine_react_scale(sup: int, L: Scalar, loads: Loads) -> tuple[Values, Values]:
    """Evaluate reactions and their absolute-term scales."""
    loads = typed(loads, L)
    o = engine_react(MP, sup, L, loads)
    sc = [mpf(0)] * 4
    for ld in loads:
        s = [abs(v) for v in load_terms(_abs_load(ld), L)]
        ra, ma, _ = _start(sup, L, s, sign=1)
        mb = ma + ra * L + s[1] if sup == 2 else mpf(0)
        sc = [a + b for a, b in zip(sc, (ra, s[0] + ra, ma, mb), strict=False)]
    return o, sc


def engine_at_scale(sup: int, L: Scalar, loads: Loads, *section: Scalar) -> tuple[Values, Values]:
    """Evaluate a section and its absolute-term scales."""
    x, e, i = section
    loads = typed(loads, L)
    o = engine_at(MP, sup, L, loads, x, e, i)
    sc = [mpf(0)] * 4
    for ld in loads:
        al = _abs_load(ld)
        ra, ma, t0 = _start(sup, L, [abs(v) for v in load_terms(al, L)], sign=1)
        lv, lm, lt, ldd = (abs(v) for v in load_terms(al, x))
        sc = [
            a + b
            for a, b in zip(
                sc,
                (
                    ra + lv,
                    ma + ra * x + lm,
                    (t0 + ma * x + ra * x * x / 2 + lt) / e / i,
                    (t0 * x + ma * x * x / 2 + ra * x * x * x / 6 + ldd) / e / i,
                ),
                strict=False,
            )
        ]
    return o, sc


# ---- the bounded search for extreme values (spec/search_extremes.yaml) -----------------------

SEARCH_PANELS = 64
SEARCH_STEPS = 200


def _same_sign(u: Scalar, ref: Scalar) -> bool:
    return u > 0 if ref > 0 else u < 0


def _search_bracket(
    t: Callable[[Scalar], Scalar],
    at: Callable[[Scalar], Response],
    endpoints: tuple[Scalar, Scalar, Response, Response],
    zero: int,
) -> tuple[tuple[Response, Scalar], tuple[Response, Scalar]] | None:
    left, right, prev, cur = endpoints
    fa, fb = prev[zero], cur[zero]
    if fa != 0 and not _same_sign(fb, fa):
        keep_left, ref = True, fa
    elif fa == 0 and fb != 0:
        keep_left, ref = False, fb
    else:
        return None
    a, b, ra, rb = left, right, prev, cur
    for _ in range(SEARCH_STEPS):
        mid = a + (b - a) / t(2)
        if not a < mid < b:
            break
        rm = at(mid)
        if _same_sign(rm[zero], ref) == keep_left:
            a, ra = mid, rm
        else:
            b, rb = mid, rm
    return (ra, a), (rb, b)


def search_extremes(
    t: Callable[[Scalar], Scalar], at: Callable[[Scalar], Response], length: Scalar, couples: Values
) -> Response:
    """Search for extrema using design point B8 in numpy type `t`.

    `at(x)` gives (shear, moment, slope, deflection). Return moment value, moment x,
    deflection value and deflection x.
    """
    eps = np.finfo(t).eps
    best = [None, None]

    def consider(r: Response, x: Scalar) -> None:
        """Evaluate the consider section response."""
        for q, field in enumerate((1, 3)):
            v, b = r[field], best[q]
            if b is None or abs(v) > abs(b[0]) or (abs(v) == abs(b[0]) and x < b[1]):
                best[q] = (v, x)

    n = SEARCH_PANELS
    xs = [length * (t(j) / t(n)) for j in range(n)] + [length]
    prev = at(xs[0])
    consider(prev, xs[0])
    for j in range(1, n + 1):
        cur = at(xs[j])
        consider(cur, xs[j])
        for zero in (
            0,
            2,
        ):  # the moment by the sign of the shear, the deflection by the sign of the slope
            bracket = _search_bracket(t, at, (xs[j - 1], xs[j], prev, cur), zero)
            if bracket is not None:
                for response, position in bracket:
                    consider(response, position)
        prev = cur
    for c in couples:
        consider(at(c), c)
        if c > 0:
            lo = c * (t(1) - eps)
            consider(at(lo), lo)
    return best[0][0], best[0][1], best[1][0], best[1][1]


# ---- influence lines, moving loads, continuous beams ----------------------------------------


def influence_moment_value(L: Scalar, s: Scalar, lx: Scalar) -> Scalar:
    """Evaluate the moment influence line at the load position."""
    return lx * ((L - s) / L) if lx <= s else s * ((L - lx) / L)


def _inf_exact(span: Scalar, lx: Scalar) -> exact.Solution:
    return exact.solve(Model(span, _pin2(span), forces=[(lx, 1)]))


def _chk_inf2(v: Values) -> str | None:
    return _first(_len("span", v[0]), _pos("load_x", v[1], v[0]))


def _chk_inf3(v: Values) -> str | None:
    return _first(_len("span", v[0]), _pos("section", v[1], v[0]), _pos("load_x", v[2], v[0]))


def _train(v: Values, at: int) -> tuple[list[Scalar], list[Scalar]]:
    n, ns = int(v[at]), int(v[at + 1])
    return list(v[at + 2 : at + 2 + n]), list(v[at + 2 + n : at + 2 + n + ns])


def _chk_train(v: Values, at: int) -> str | None:
    axles, spacings = _train(v, at)
    if not axles or not all(math.isfinite(p) and p >= 0 for p in axles):
        return "InvalidInput:axles"
    if len(spacings) != len(axles) - 1:
        return "LengthMismatch:spacings"
    if not all(math.isfinite(s) and s > 0 for s in spacings):
        return "InvalidInput:spacings"
    return None


def _offsets(spacings: Values, zero: Scalar) -> list[Scalar]:
    off = [zero]
    for s in spacings:
        off.append(off[-1] + s)
    return off


def moving_at_candidates(
    L: Scalar, s: Scalar, axles: Values, spacings: Values
) -> list[tuple[Scalar, Scalar, Scalar]]:
    """Enumerate moment candidates with each axle at the section."""
    off = _offsets(spacings, L * 0)
    out = []
    for k in range(len(axles)):
        front = s + off[k]
        m = L * 0
        for q in range(len(axles)):
            xq = front - off[q]
            if 0 <= xq <= L:
                m = m + axles[q] * influence_moment_value(L, s, xq)
        out.append((m, s, front))
    return out


def moving_abs_candidates(
    L: Scalar, axles: Values, spacings: Values
) -> list[tuple[Scalar, Scalar, Scalar]]:
    """Enumerate moment candidates over contiguous sets of axles."""
    n = len(axles)
    off = _offsets(spacings, L * 0)
    out = []
    for i in range(n):
        for j in range(i, n):
            lo = off[j] if i == 0 else max(off[j], L + off[i - 1])
            hi = L + off[i] if j == n - 1 else min(L + off[i], off[j + 1])
            if lo > hi:
                continue
            w = L * 0
            wo = L * 0
            for q in range(i, j + 1):
                w = w + axles[q]
                wo = wo + axles[q] * off[q]
            if not w > 0:
                continue
            cg = wo / w
            for k in range(i, j + 1):
                t = (L + off[k] + cg) / 2
                if t < lo:
                    t = lo
                elif t > hi:
                    t = hi
                s = t - off[k]
                m = L * 0
                for q in range(i, j + 1):
                    m = m + axles[q] * influence_moment_value(L, s, t - off[q])
                out.append((m, s, t))
    return out


def _best(cands: Sequence[tuple[Scalar, Scalar, Scalar]]) -> tuple[Scalar, Scalar, Scalar]:
    best = cands[0]
    for c in cands[1:]:
        if c[0] > best[0] or (c[0] == best[0] and c[2] < best[2]):
            best = c
    return best


def moving_at_value(M: Numbers, v: Values) -> tuple[Scalar, Scalar, Scalar]:
    """Select the largest moment candidate at the given section."""
    del M
    axles, spacings = _train(v, 2)
    return _best(moving_at_candidates(v[0], v[1], axles, spacings))


def moving_abs_value(M: Numbers, v: Values) -> tuple[Scalar, Scalar, Scalar]:
    """Select the largest moment candidate over the span."""
    del M
    axles, spacings = _train(v, 1)
    return _best(moving_abs_candidates(v[0], axles, spacings))


def _tie_scale(
    cands_of: Callable[[Values, Values, Values], Sequence[tuple[Scalar, Scalar, Scalar]]], at: int
) -> Callable[[Values, Values, Values], Values]:
    def scale(margs: Values, o: Values, sc: Values) -> Values:
        """Evaluate the scale section response."""
        axles, spacings = _train(margs, at)
        cands = cands_of(margs, axles, spacings)
        top = o[0]
        tie = top == 0 or any(
            c[0] >= top * (1 - mpf(10) ** -9) and abs(c[2] - o[2]) > mpf(10) ** -9 * margs[0]
            for c in cands
        )
        inf = mpf("inf")
        return [sc[0], inf if tie else 16 * sc[1], inf if tie else 16 * sc[2]]

    return scale


def _statics_moment(L: Scalar, s: Scalar, positions: Values, loads: Loads) -> sympy.Rational:
    """Exact statics of a simple span: the moment at s for point loads (sympy rationals)."""
    Q = sympy.Rational
    L, s = Q(L), Q(s)
    on = [(Q(x), Q(p)) for x, p in zip(positions, loads, strict=False) if 0 <= Q(x) <= L]
    rb = sum((p * x for x, p in on), Q(0)) / L
    ra = sum((p for _, p in on), Q(0)) - rb
    return ra * s - sum((p * (s - x) for x, p in on if x < s), Q(0))


def moving_at_exact(v: Values) -> tuple[Scalar, Scalar, Scalar] | None:
    """Find the exact maximum section moment by independent statics."""
    Q = sympy.Rational
    L, s = Q(v[0]), Q(v[1])
    axles, spacings = _train(v, 2)
    off = _offsets([Q(t) for t in spacings], Q(0))
    best = None
    for k in range(len(axles)):
        for base in (Q(0), s, L):
            front = base + off[k]
            m = _statics_moment(L, s, [front - o for o in off], axles)
            if best is None or m > best[0] or (m == best[0] and front < best[2]):
                best = (m, s, front)
    return best


def moving_abs_exact(v: Values) -> tuple[Scalar, Scalar, Scalar] | None:
    """Evaluate each piece between two fronts where an axle is at an end.

    On each piece the moment under each axle is a parabola through three exact values.
    """
    Q = sympy.Rational
    L = Q(v[0])
    axles, spacings = _train(v, 1)
    off = _offsets([Q(t) for t in spacings], Q(0))
    marks = sorted(set(off) | {L + o for o in off})
    best = None
    for t0, t1 in pairwise(marks):
        tm = (t0 + t1) / 2
        for k in range(len(axles)):
            if not 0 <= tm - off[k] <= L:
                continue

            def f(t: Scalar, k: int = k) -> Scalar:
                """Evaluate the f section response."""
                return _statics_moment(L, t - off[k], [t - o for o in off], axles)

            y0, ym, y1 = f(t0), f(tm), f(t1)
            h = (t1 - t0) / 2
            c2 = (y0 - 2 * ym + y1) / (2 * h * h)
            c1 = (y1 - y0) / (2 * h)
            cands = [t0, t1]
            if c2 < 0:
                tv = tm - c1 / (2 * c2)
                if t0 < tv < t1:
                    cands.append(tv)
            for t in cands:
                m = f(t)
                if best is None or m > best[0] or (m == best[0] and t < best[2]):
                    best = (m, t - off[k], t)
    return best


def _spans(v: Values) -> list[tuple[Scalar, ...]]:
    n = int(v[0])
    return [tuple(v[1 + 4 * q : 5 + 4 * q]) for q in range(n)]


def _chk_spans(v: Values) -> str | None:
    spans = _spans(v)
    if not spans:
        return "InvalidInput:spans"
    for L, w, p, a in spans:
        if (
            _first(_len("spans", L), _fin("spans", w), _fin("spans", p), _pos("spans", a, L))
            is not None
        ):
            return "InvalidInput:spans"
    return None


def continuous_ends(spans: Sequence[tuple[Scalar, Scalar, Scalar, Scalar]]) -> list[Response]:
    """Solve the three-moment equation in place (PLAN.md design point B9)."""
    n = len(spans)
    zero = spans[0][0] * 0
    tl, tr = [], []
    for L, w, p, a in spans:
        b = L - a
        u = w * L * L * L / 4
        tl.append(u + p * a * b * (L + b) / L)
        tr.append(u + p * a * b * (L + a) / L)
    ms = [zero] * (n + 1)
    if n > 1:
        diag = [2 * (spans[q - 1][0] + spans[q][0]) for q in range(1, n)]
        rhs = [-(tr[q - 1] + tl[q]) for q in range(1, n)]
        for q in range(1, n - 1):
            f = spans[q][0] / diag[q - 1]
            diag[q] = diag[q] - f * spans[q][0]
            rhs[q] = rhs[q] - f * rhs[q - 1]
        ms[n - 1] = rhs[n - 2] / diag[n - 2]
        for q in range(n - 3, -1, -1):
            ms[q + 1] = (rhs[q] - spans[q + 1][0] * ms[q + 2]) / diag[q]
    out = []
    for q, (L, w, p, a) in enumerate(spans):
        g = (ms[q + 1] - ms[q]) / L
        out.append(
            (ms[q], ms[q + 1], w * L / 2 + p * ((L - a) / L) + g, -(w * L / 2 + p * (a / L)) + g)
        )
    return out


def continuous_ends_value(M: Numbers, v: Values) -> tuple[Scalar, ...]:
    """Flatten the continuous beam end moments and shears."""
    del M
    return tuple(t for end in continuous_ends(_spans(v)) for t in end)


def _cont_model(
    spans: Sequence[tuple[Scalar, Scalar, Scalar, Scalar]],
) -> tuple[exact.Solution, list[sympy.Rational]]:
    Q = sympy.Rational
    pos = [Q(0)]
    for L, _, _, _ in spans:
        pos.append(pos[-1] + Q(L))
    forces = [(pos[q] + Q(a), p) for q, (L, w, p, a) in enumerate(spans) if p != 0]
    dists = [(pos[q], pos[q + 1], w, w) for q, (L, w, p, a) in enumerate(spans)]
    return exact.solve(Model(pos[-1], [(x, "pin") for x in pos], forces=forces, dists=dists)), pos


def continuous_ends_exact(v: Values) -> list[Scalar]:
    """Read continuous beam end responses from the independent model."""
    sol, pos = _cont_model(_spans(v))
    out = []
    for q in range(len(pos) - 1):
        left, right = sol.at(pos[q]), sol.at_left(pos[q + 1])
        out += [left[1], right[1], left[0], right[0]]
    return out


def _cont_at_parts(M: Numbers, v: Values) -> tuple[Response, Response, Response]:
    n = int(v[0])
    spans = _spans(v)
    k, x, e, i = int(v[1 + 4 * n]), v[2 + 4 * n], v[3 + 4 * n], v[4 + 4 * n]
    L, w, p, a = spans[k]
    ml, mr = continuous_ends(spans)[k][:2]
    return (
        simple_uniform_at(M, [L, w, x, e, i]),
        simple_point_at(M, [L, a, p, x, e, i]),
        simple_end_moments_at(M, [L, ml, mr, x, e, i]),
    )


def continuous_at_value(M: Numbers, v: Values) -> Response:
    """Sum uniform, point and end-moment responses in one span."""
    parts = _cont_at_parts(M, v)
    return tuple(parts[0][q] + parts[1][q] + parts[2][q] for q in range(4))


def continuous_at_scale(margs: Values, o: Values, sc: Values) -> list[Scalar]:
    """Add absolute component responses to the section scales."""
    del o
    parts = _cont_at_parts(MP, margs)
    return [sc[q] + sum(abs(p[q]) for p in parts) for q in range(4)]


def continuous_at_exact(v: Values) -> Response:
    """Read a continuous beam section from the independent exact model."""
    n = int(v[0])
    spans = _spans(v)
    k, x, e, i = int(v[1 + 4 * n]), v[2 + 4 * n], v[3 + 4 * n], v[4 + 4 * n]
    sol, pos = _cont_model(spans)
    Q = sympy.Rational
    ei = Q(e) * Q(i)
    if Q(x) == Q(spans[k][0]):
        return sol.at_left(pos[k + 1], ei)
    return sol.at(pos[k] + Q(x), ei)


def _chk_cont_at(v: Values) -> str | None:
    t = _chk_spans(v)
    if t is not None:
        return t
    n = int(v[0])
    k, x, e, i = v[1 + 4 * n], v[2 + 4 * n], v[3 + 4 * n], v[4 + 4 * n]
    if not 0 <= k < n:
        return "InvalidInput:span"
    return _first(_pos("x", x, _spans(v)[int(k)][0]), _len("e", e), _len("i", i))


@dataclass
class Function:
    """Describe a scalar function and its oracle validation routes."""

    name: str
    value: Evaluation
    exact_value: InitVar[Callable[[Values], Values]]
    check: Check
    configs: Sequence[Values]
    ints: Iterable[int] = ()
    scale: Callable[[Values, Values, Values], Values] | None = None

    def __post_init__(self, exact_value: Callable[[Values], Values]) -> None:
        self.exact = exact_value
        self.ints = set(self.ints)


def _train_args(axles: Values, spacings: Values) -> list[Scalar]:
    return [float(len(axles)), float(len(spacings)), *list(axles), *list(spacings)]


_INF_L = [1.0, 3.7, 250.0]
_INF_F = [0.0, 0.1, 1.0 / 3.0, 0.5, 0.9, 1.0]
_inf2 = [(L, f * L) for L in _INF_L for f in _INF_F] + [
    (0.0, 0.0),
    (math.nan, 0.5),
    (2.0, -1.0),
    (2.0, 2.5),
    (2.0, math.nan),
]
_inf3 = (
    [(L, s * L, f * L) for L in _INF_L for s in (0.25, 0.5, 0.8) for f in _INF_F]
    + [(L, s * L, s * L) for L in _INF_L for s in (0.0, 0.25, 0.8, 1.0)]
    + [
        (0.0, 0.0, 0.0),
        (2.0, -1.0, 1.0),
        (2.0, 2.5, 1.0),
        (2.0, 1.0, -0.1),
        (2.0, 1.0, 2.1),
        (2.0, 1.0, math.nan),
    ]
)
_TRAINS = [
    ([10.0], []),
    ([8.0, 32.0, 32.0], [14.0, 14.0]),
    ([5.0, 5.0], [1.2]),
    ([4.0, 6.0, 6.0, 3.0], [2.0, 1.5, 3.0]),
    ([1.0, 0.0, 2.5], [0.7, 0.9]),
]
_mov_at = [
    [L, s * L, *_train_args(ax, sp)]
    for L in (10.0, 30.0, 60.0)
    for s in (0.25, 0.5, 0.6)
    for ax, sp in _TRAINS
] + [
    [0.0, 0.0, 1.0, 0.0, 5.0],
    [10.0, 11.0, 1.0, 0.0, 5.0],
    [10.0, 5.0, 0.0, 0.0],
    [10.0, 5.0, 2.0, 1.0, 5.0, -1.0, 2.0],
    [10.0, 5.0, 2.0, 0.0, 5.0, 5.0],
    [10.0, 5.0, 2.0, 2.0, 5.0, 5.0, 1.0, 1.0],
    [10.0, 5.0, 2.0, 1.0, 5.0, 5.0, 0.0],
    [10.0, 5.0, 2.0, 1.0, 5.0, math.nan, 1.0],
]
_mov_abs = [[L, *_train_args(ax, sp)] for L in (10.0, 30.0, 60.0, 7.3) for ax, sp in _TRAINS] + [
    [0.0, 1.0, 0.0, 5.0],
    [10.0, 0.0, 0.0],
    [10.0, 2.0, 0.0, 5.0, 5.0],
    [10.0, 2.0, 1.0, 5.0, 5.0, -2.0],
    [10.0, 2.0, 1.0, math.inf, 5.0, 2.0],
]
_SP = [
    [(5.0, 2.0, 0.0, 0.0)],
    [(4.0, 3.0, 0.0, 0.0), (4.0, 3.0, 0.0, 0.0)],
    [(6.0, 1.5, 10.0, 2.0), (4.0, 0.0, 5.0, 3.0)],
    [(5.0, 2.0, 0.0, 0.0), (5.0, 2.0, 0.0, 0.0), (5.0, 2.0, 0.0, 0.0)],
    [(3.0, 4.0, 2.0, 1.0), (7.5, 1.0, 12.0, 5.0), (4.2, 0.0, 0.0, 0.0)],
    [(6.0, 1.0, 0.0, 0.0), (8.0, 2.0, 3.0, 4.0), (8.0, -1.0, 0.0, 0.0), (6.0, 1.0, 9.0, 1.5)],
    [
        (4.0, 2.0, 1.0, 2.0),
        (5.0, 2.0, 0.0, 0.0),
        (6.0, 2.5, 4.0, 3.0),
        (5.0, 2.0, 0.0, 0.0),
        (4.0, 2.0, 8.0, 3.5),
    ],
    [(250.0, 0.02, 40.0, 100.0), (300.0, 0.02, 0.0, 0.0)],
]


def _span_args(spans: Sequence[tuple[Scalar, Scalar, Scalar, Scalar]]) -> list[Scalar]:
    return [float(len(spans))] + [v for s in spans for v in s]


_cont = [_span_args(s) for s in _SP] + [
    [0.0],
    [1.0, 0.0, 1.0, 0.0, 0.0],
    [1.0, 5.0, math.nan, 0.0, 0.0],
    [2.0, 5.0, 1.0, 0.0, 0.0, 4.0, 1.0, 2.0, 4.5],
]
_cont_at = [
    [*_span_args(s), float(k), f * s[k][0], e, i]
    for s in _SP
    for k in range(len(s))
    for f, (e, i) in zip((0.0, 0.3, 0.5, 0.8, 1.0), STIFF + STIFF[:1], strict=False)
] + [
    _span_args(_SP[2]) + c
    for c in (
        [2.0, 1.0, 1.0, 1.0],
        [0.0, 6.5, 1.0, 1.0],
        [0.0, -0.1, 1.0, 1.0],
        [1.0, 1.0, 0.0, 1.0],
        [1.0, 1.0, 1.0, math.nan],
    )
]

FUNCTIONS = [
    Function(
        "influence_reaction_a",
        lambda _M, v: ((v[0] - v[1]) / v[0],),
        lambda v: [_inf_exact(v[0], v[1]).support_forces()[0]],
        _chk_inf2,
        _inf2,
    ),
    Function(
        "influence_reaction_b",
        lambda _M, v: (v[1] / v[0],),
        lambda v: [_inf_exact(v[0], v[1]).support_forces()[1]],
        _chk_inf2,
        _inf2,
    ),
    Function(
        "influence_shear",
        lambda _M, v: (-(v[2] / v[0]) if v[2] <= v[1] else (v[0] - v[2]) / v[0],),
        lambda v: [_inf_exact(v[0], v[2]).at(sympy.Rational(v[1]))[0]],
        _chk_inf3,
        _inf3,
    ),
    Function(
        "influence_moment",
        lambda _M, v: (influence_moment_value(v[0], v[1], v[2]),),
        lambda v: [_inf_exact(v[0], v[2]).at(sympy.Rational(v[1]))[1]],
        _chk_inf3,
        _inf3,
    ),
    Function(
        "moving_max_moment_at",
        moving_at_value,
        moving_at_exact,
        lambda v: _first(_len("span", v[0]), _pos("section", v[1], v[0]), _chk_train(v, 2)),
        _mov_at,
        ints=(2, 3),
        scale=_tie_scale(lambda m, ax, sp: moving_at_candidates(m[0], m[1], ax, sp), 2),
    ),
    Function(
        "moving_max_moment",
        moving_abs_value,
        moving_abs_exact,
        lambda v: _first(_len("span", v[0]), _chk_train(v, 1)),
        _mov_abs,
        ints=(1, 2),
        scale=_tie_scale(lambda m, ax, sp: moving_abs_candidates(m[0], ax, sp), 1),
    ),
    Function(
        "continuous_span_ends",
        continuous_ends_value,
        continuous_ends_exact,
        _chk_spans,
        _cont,
        ints=(0,),
    ),
    Function(
        "continuous_at",
        continuous_at_value,
        continuous_at_exact,
        _chk_cont_at,
        _cont_at,
        ints=(0,),
        scale=continuous_at_scale,
    ),
]
