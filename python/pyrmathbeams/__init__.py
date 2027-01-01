# Copyright (c) 2026 Kevin J. Rice
"""Checked beam calculations: the compiled pyo3 module when present, else ctypes (Python 3.11+)."""

from collections.abc import Callable
from functools import wraps
from importlib import import_module
from inspect import signature
from types import ModuleType
from typing import Any

from ._errors import (
    ERRORS,
    BeamsError,
    InvalidInputError,
    LengthMismatchError,
    NoValueError,
    NullPointerError,
    PanicError,
    UnknownError,
)
from ._functions import RESULTS, BeamKind, LoadKind, NodeSupport, StiffnessSpan
from ._functions import pair as _ctypes_pair
from ._native import LIB, LibraryNotFoundError
from ._uncertain import NearLimitWarning, fallback
from ._whole import BeamCase, BeamCheck, beam_check, beam_check_f32

_pyo3: ModuleType | None
try:
    # Loaded by name: the extension exists only in a built wheel, the repository has its stub.
    _pyo3 = import_module(f"{__name__}._native_pyo3")
except ImportError:
    _pyo3 = None
# "pyo3" when the compiled module is in use, "ctypes" when it cannot be imported.
_BACKEND = "ctypes" if _pyo3 is None else "pyo3"


def _same_error(error: Exception) -> BeamsError:
    """Return the public exception class of the package with the fields of a pyo3 exception."""
    classes = list(_pyo3.ERRORS) if _pyo3 is not None else []
    kind = ERRORS[classes.index(type(error))] if type(error) in classes else UnknownError
    result = kind.__new__(kind)
    Exception.__init__(result, *error.args)
    vars(result).update(vars(error))
    return result


def _compiled(function: Callable[..., Any]) -> Callable[..., Any]:
    """Wrap one pyo3 function so that it raises the public exception classes of the package."""
    compiled_error = _pyo3.BeamsError if _pyo3 is not None else BeamsError

    @wraps(function)
    def call(*args: object, **kwargs: object) -> object:
        try:
            return function(*args, **kwargs)
        except TypeError as error:
            arguments = (
                signature(_ctypes_pair(function.__name__.removesuffix("_f32"))[0])
                .bind(*args, **kwargs)
                .arguments
            )
            return fallback(
                function.__name__.removesuffix("_f32"),
                arguments,
                "_f32" if function.__name__.endswith("_f32") else "",
                error,
            )
        except compiled_error as error:
            raise _same_error(error) from None

    return call


def pair(name: str) -> tuple[Callable[..., Any], Callable[..., Any]]:
    """Return the f64 function and its f32 twin: from pyo3 when it has both, else from ctypes."""
    if _pyo3 is not None and hasattr(_pyo3, name) and hasattr(_pyo3, name + "_f32"):
        return _compiled(getattr(_pyo3, name)), _compiled(getattr(_pyo3, name + "_f32"))
    return _ctypes_pair(name)


__version__ = LIB.rm_beams_version().decode()
Extremes = RESULTS["Extremes"]
MovingMoment = RESULTS["MovingMoment"]
Reactions = RESULTS["Reactions"]
Response = RESULTS["Response"]
SpanEnds = RESULTS["SpanEnds"]
SpanLoad = RESULTS["SpanLoad"]
SpanSolution = RESULTS["SpanSolution"]
continuous_at, continuous_at_f32 = pair("continuous_at")
continuous_extremes, continuous_extremes_f32 = pair("continuous_extremes")
continuous_span_ends, continuous_span_ends_f32 = pair("continuous_span_ends")
influence_deflection, influence_deflection_f32 = pair("influence_deflection")
influence_slope, influence_slope_f32 = pair("influence_slope")
influence_moment, influence_moment_f32 = pair("influence_moment")
influence_reaction_a, influence_reaction_a_f32 = pair("influence_reaction_a")
influence_reaction_b, influence_reaction_b_f32 = pair("influence_reaction_b")
influence_shear, influence_shear_f32 = pair("influence_shear")
moving_max_moment, moving_max_moment_f32 = pair("moving_max_moment")
moving_max_moment_at, moving_max_moment_at_f32 = pair("moving_max_moment_at")
search_extremes, search_extremes_f32 = pair("search_extremes")
stiffness_at, stiffness_at_f32 = pair("stiffness_at")
stiffness_solve, stiffness_solve_f32 = pair("stiffness_solve")
__all__ = [
    "BeamCase",
    "BeamCheck",
    "BeamKind",
    "BeamsError",
    "Extremes",
    "InvalidInputError",
    "LengthMismatchError",
    "LibraryNotFoundError",
    "LoadKind",
    "MovingMoment",
    "NearLimitWarning",
    "NoValueError",
    "NodeSupport",
    "NullPointerError",
    "PanicError",
    "Reactions",
    "Response",
    "SpanEnds",
    "SpanLoad",
    "SpanSolution",
    "StiffnessSpan",
    "UnknownError",
    "beam_check",
    "beam_check_f32",
    "continuous_at",
    "continuous_at_f32",
    "continuous_extremes",
    "continuous_extremes_f32",
    "continuous_span_ends",
    "continuous_span_ends_f32",
    "influence_deflection",
    "influence_deflection_f32",
    "influence_moment",
    "influence_moment_f32",
    "influence_reaction_a",
    "influence_reaction_a_f32",
    "influence_reaction_b",
    "influence_reaction_b_f32",
    "influence_shear",
    "influence_shear_f32",
    "influence_slope",
    "influence_slope_f32",
    "moving_max_moment",
    "moving_max_moment_at",
    "moving_max_moment_at_f32",
    "moving_max_moment_f32",
    "search_extremes",
    "search_extremes_f32",
    "stiffness_at",
    "stiffness_at_f32",
    "stiffness_solve",
    "stiffness_solve_f32",
]

from ._number_forms import install as _install_number_forms

_install_number_forms(globals())
