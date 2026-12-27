# Copyright (c) 2026 Kevin J. Rice
"""The whole check of one beam in one call: reactions, shear, moment, deflection and stress."""

import ctypes as c
import inspect
from collections.abc import Callable
from dataclasses import dataclass
from enum import IntEnum
from typing import Any

from ._errors import check
from ._functions import RESULTS
from ._native import LIB, TYPES, Detail

BeamCase = IntEnum(
    "BeamCase",
    {
        f"{support}_{load}": 2 * s + u
        for s, support in enumerate(("SIMPLE", "CANTILEVER", "FIXED", "PROPPED"))
        for u, load in enumerate(("POINT", "UNIFORM"))
    },
    module="pyrmathbeams",
)  # type: ignore[misc]  # enum members are built from the supported cases


@dataclass(frozen=True)
class BeamCheck:
    """The result of `beam_check`: a calculation, not a design check.

    Units follow the inputs; with N, m and Pa: forces in N, moments in N m, deflections and
    positions in m, `stress` in Pa, `span_ratio` without a unit.

    Attributes:
        reactions: The support forces (positive up) and the fixed-end moments.
        largest_shear: The largest absolute shear force, in N.
        extremes: The moment and the deflection of largest absolute value, with their positions.
        stress: The largest bending stress as an absolute value, `|moment| * extreme_fibre / i`.
        span_ratio: `length / |deflection|`; `None` when the deflection is 0.

    Example:
        >>> c = beam_check(6.0, BeamCase.SIMPLE_UNIFORM, 210e9, 8.356e-5, 0.15, w=10000.0)
        >>> c.reactions.force_a, c.extremes.moment_value
        (30000.0, 45000.0)

    """

    reactions: Any
    largest_shear: float
    extremes: Any
    stress: float
    span_ratio: float | None


def _factory(suffix: str) -> Callable[..., BeamCheck]:
    """Bind the double or the single precision export."""
    function = getattr(LIB, "rm_beams_beam_check" + suffix)
    record = TYPES[suffix]["BeamCheck"]

    def beam_check(
        length: float,
        case: BeamCase,
        e: float,
        i: float,
        extreme_fibre: float,
        **load: float,
    ) -> BeamCheck:
        """Reactions, largest shear, extreme moment and deflection, stress and span ratio.

        Use one set of units, for example N, m and Pa. `length` in m; `case` is a `BeamCase`;
        `e` in Pa; `i` in m^4; `extreme_fibre`, the distance from the neutral axis to the outer
        edge, in m. The load is given by keyword: a point case takes the position `a` in m and
        the force `p` in N, a uniform case takes `w` in N/m (downward positive). A caller with
        measured inputs uses the measured beam types (`new_u`, `reactions_u`, `extremes_u`)
        where the language has them.

        Raises:
            InvalidInputError: an input is not finite or outside its range; `name` names it.
            NoValueError: a result is not finite.
            TypeError: the load arguments do not fit the case.

        Example:
            >>> beam_check(6.0, BeamCase.SIMPLE_UNIFORM, 210e9, 8.356e-5, 0.15, w=10000.0).stress
            80780277.64...

        """
        case = BeamCase(case)
        names = {"w"} if case % 2 else {"a", "p"}
        if set(load) != names:
            message = "a uniform case takes w" if case % 2 else "a point case takes a and p"
            raise TypeError(message)
        point, force = (0.0, load["w"]) if case % 2 else (load["a"], load["p"])
        out = record()
        detail = Detail()
        status = function(
            length, int(case), point, force, e, i, extreme_fibre, c.byref(out), c.byref(detail)
        )
        check(status, detail)
        values = [getattr(out, f) for f in ("force_a", "force_b", "moment_a", "moment_b")]
        extremes = [
            getattr(out, f)
            for f in ("moment_value", "moment_x", "deflection_value", "deflection_x")
        ]
        return BeamCheck(
            RESULTS["Reactions"](*values),
            out.largest_shear,
            RESULTS["Extremes"](*extremes),
            out.stress,
            out.span_ratio if out.has_span_ratio else None,
        )

    beam_check.__name__ = "beam_check" + suffix
    # The load is by keyword (a, p or w); the visible signature lists the five fixed arguments.
    full = inspect.signature(beam_check)
    keep = [q for q in full.parameters.values() if q.kind is not q.VAR_KEYWORD]
    beam_check.__signature__ = full.replace(parameters=keep)  # type: ignore[attr-defined]
    return beam_check


beam_check, beam_check_f32 = _factory(""), _factory("_f32")
