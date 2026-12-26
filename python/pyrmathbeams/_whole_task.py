# Copyright (c) 2026 Kevin J. Rice
"""The whole check of one beam in one call, through the C library."""

import ctypes as c
import inspect
from collections.abc import Callable
from dataclasses import dataclass
from enum import IntEnum
from typing import NotRequired, TypedDict, Unpack

from ._errors import check
from ._native import LIB, TYPES, Detail


class BeamCase(IntEnum):
    """One of the eight standard cases; the numbers are the `RM_BEAMS_CASE_*` constants of C."""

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

    Units follow the inputs: for N, m and Pa the forces are in N, the moments in N m, the
    deflection in m, the stress in Pa and `span_ratio` has no unit. `span_ratio` is `None` when
    the deflection is 0.

    Example: `beam_check(length=6.0, case=BeamCase.SIMPLE_UNIFORM, load=10000.0, e=210e9,
    i=8.356e-5, extreme_fibre=0.15)` gives `force_a == 30000.0` and `moment_value == 45000.0`.
    """

    force_a: float
    force_b: float
    moment_a: float
    moment_b: float
    largest_shear: float
    moment_value: float
    moment_x: float
    deflection_value: float
    deflection_x: float
    stress: float
    span_ratio: float | None


class _Inputs(TypedDict):
    """The keyword arguments of `beam_check`; `a` and `load` default to 0.0."""

    length: float
    case: int
    e: float
    i: float
    extreme_fibre: float
    a: NotRequired[float]
    load: NotRequired[float]


def _factory(suffix: str) -> Callable[..., BeamCheck]:
    """Bind the C function of one precision."""
    function = getattr(LIB, "rm_beams_beam_check" + suffix)
    record = TYPES[suffix]["BeamCheck"]

    def beam_check(**inputs: Unpack[_Inputs]) -> BeamCheck:
        """Reactions, largest shear, extreme moment and deflection, stress and span ratio.

        `length` in m, `a` (the place of a point force, from the left end) in m, `load` in N for
        a point case or N/m for a uniform case (downward positive), `e` in Pa, `i` in m4 and
        `extreme_fibre` (the distance from the neutral axis to the outer edge) in m.
        Raises `BeamsError` (an `InvalidInputError`) that names the bad argument.

        Example: `beam_check(length=2.0, case=BeamCase.CANTILEVER_POINT, a=2.0, load=5000.0,
        e=11e9, i=6.66666666667e-5, extreme_fibre=0.1)` has `moment_a == -10000.0`.
        """
        unknown = set(inputs) - _Inputs.__annotations__.keys()
        if unknown:
            message = f"beam_check() got an unexpected keyword argument {min(unknown)!r}"
            raise TypeError(message)
        missing = _Inputs.__required_keys__ - set(inputs)
        if missing:
            message = f"beam_check() missing required keyword argument {min(missing)!r}"
            raise TypeError(message)
        out, detail = record(), Detail()
        a, load = inputs.get("a", 0.0), inputs.get("load", 0.0)
        check(
            function(
                inputs["length"],
                inputs["case"],
                a,
                load,
                inputs["e"],
                inputs["i"],
                inputs["extreme_fibre"],
                c.byref(out),
                c.byref(detail),
            ),
            detail,
        )
        values = {f: getattr(out, f) for f in record_fields}
        values["span_ratio"] = values["span_ratio"] if out.has_span_ratio else None
        return BeamCheck(**values)

    beam_check.__signature__ = inspect.Signature(  # type: ignore[attr-defined]
        [
            inspect.Parameter(
                name,
                inspect.Parameter.KEYWORD_ONLY,
                default=inspect.Parameter.empty if name in _Inputs.__required_keys__ else 0.0,
                annotation=float,
            )
            for name in _Inputs.__annotations__
        ],
        return_annotation=BeamCheck,
    )
    record_fields = [name for name, _ in record._fields_ if name != "has_span_ratio"]
    return beam_check


beam_check = _factory("")
beam_check_f32 = _factory("_f32")
