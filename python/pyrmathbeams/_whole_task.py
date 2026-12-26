# Copyright (c) 2026 Kevin J. Rice
"""The whole check of one beam in one call: reactions, shear, moment, deflection and stress."""

import ctypes as c
import inspect
from dataclasses import dataclass
from enum import IntEnum
from typing import Any

from ._errors import check
from ._functions import RESULTS
from ._native import BEAM_CHECK, LIB, Detail

Reactions: Any = RESULTS["Reactions"]


class BeamCase(IntEnum):
    """The eight standard cases of a beam with one load (the C constants `RM_BEAMS_CASE_*`)."""

    SIMPLE_POINT = 0
    SIMPLE_UNIFORM = 1
    CANTILEVER_POINT = 2
    CANTILEVER_UNIFORM = 3
    FIXED_POINT = 4
    FIXED_UNIFORM = 5
    PROPPED_POINT = 6
    PROPPED_UNIFORM = 7


@dataclass(frozen=True)
class BeamCheck:
    """The result of `beam_check`: a calculation, not a design check.

    `reactions` holds the four support reactions. `largest_shear` is the largest absolute shear.
    `moment` and `deflection` have the largest absolute value, at `moment_x` and `deflection_x`.
    `stress` is `|moment| * extreme_fibre / i`. `span_ratio` is `length / |deflection|`, or `None`
    when the deflection is 0.

    Example: a 6 m simple span with 10000 N/m, `e` 210e9 Pa, `i` 8.356e-5 m4 and `extreme_fibre`
    0.15 m gives `reactions.force_a` 30000.0 N, `moment` 45000.0 N m and `stress` 80780277.6 Pa.
    """

    reactions: Any
    largest_shear: float
    moment: float
    moment_x: float
    deflection: float
    deflection_x: float
    stress: float
    span_ratio: float | None


_PARAMETERS = [
    inspect.Parameter(
        name, inspect.Parameter.POSITIONAL_OR_KEYWORD, annotation=note, default=default
    )
    for name, note, default in (
        ("length", float, inspect.Parameter.empty),
        ("case", BeamCase | int, inspect.Parameter.empty),
        ("load", float, inspect.Parameter.empty),
        ("e", float, inspect.Parameter.empty),
        ("i", float, inspect.Parameter.empty),
        ("extreme_fibre", float, inspect.Parameter.empty),
        ("a", float, 0.0),
    )
]
_SIGNATURE = inspect.Signature(_PARAMETERS, return_annotation=BeamCheck)


def beam_check(*args: float, **inputs: float) -> BeamCheck:
    """Return the reactions, largest shear, extreme moment and deflection, stress and span ratio.

    Pass `length`, `case`, `load`, `e`, `i` and `extreme_fibre` (all required) and `a` (optional,
    default 0.0). Keyword calls are the clearest. A missing or unknown name raises `TypeError`.

    Use one set of units for all inputs, for example N, m and Pa: `length` in m, `a` (the place of
    a point force, ignored by a uniform case) in m, `load` in N (point cases) or N/m (uniform
    cases), `e` in Pa, `i` in m4 and `extreme_fibre` (the distance from the neutral axis to the
    outer edge, above 0) in m. A downward load gives a negative deflection.

    A caller with measured inputs uses the measured beam types (`new_u`, `reactions_u`,
    `extremes_u`) where the language has them; this function takes plain numbers.

    Raises `InvalidInputError` with the argument name when an input is not finite or is outside
    its range.

    Example: `beam_check(length=6.0, case=BeamCase.SIMPLE_UNIFORM, load=10000.0, e=210e9,
    i=8.356e-5, extreme_fibre=0.15).moment` is `45000.0`.
    """
    bound = _SIGNATURE.bind(*args, **inputs)  # the seven names, in the order of the stub
    bound.apply_defaults()
    given = bound.arguments
    out, detail = BEAM_CHECK(), Detail()
    status = LIB.rm_beams_beam_check(
        given["length"],
        int(given["case"]),
        given["a"],
        given["load"],
        given["e"],
        given["i"],
        given["extreme_fibre"],
        c.byref(out),
        c.byref(detail),
    )
    check(status, detail)
    return BeamCheck(
        Reactions(out.force_a, out.force_b, out.moment_a, out.moment_b),
        out.largest_shear,
        out.moment_value,
        out.moment_x,
        out.deflection_value,
        out.deflection_x,
        out.stress,
        out.span_ratio if out.has_span_ratio else None,
    )


beam_check.__signature__ = _SIGNATURE  # type: ignore[attr-defined]
