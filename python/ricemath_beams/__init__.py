# Copyright (c) 2026 Kevin J. Rice
"""Checked beam calculations through the repository C library (Python 3.10+)."""

from ._errors import (
    BeamsError,
    InvalidInputError,
    LengthMismatchError,
    NoValueError,
    NullPointerError,
    PanicError,
    UnknownError,
)
from ._functions import FUNCTIONS, RESULTS, BeamKind, pair
from ._native import LIB, LibraryNotFoundError

__version__ = LIB.rm_beams_version().decode()
_PUBLIC = {f: g for n in FUNCTIONS for f, g in zip((n, n + "_f32"), pair(n), strict=True)}
globals().update(RESULTS, **_PUBLIC)
__all__ = [
    "BeamKind",
    "BeamsError",
    "InvalidInputError",
    "LengthMismatchError",
    "LibraryNotFoundError",
    "NoValueError",
    "NullPointerError",
    "PanicError",
    "UnknownError",
]
__all__ += ["Extremes", "MovingMoment", "Reactions", "Response", "SpanEnds", "SpanLoad"]
__all__ += ["continuous_at", "continuous_at_f32", "continuous_span_ends"]
__all__ += ["continuous_span_ends_f32", "influence_moment", "influence_moment_f32"]
__all__ += ["influence_reaction_a", "influence_reaction_a_f32", "influence_reaction_b"]
__all__ += ["influence_reaction_b_f32", "influence_shear", "influence_shear_f32"]
__all__ += ["moving_max_moment", "moving_max_moment_at", "moving_max_moment_at_f32"]
__all__ += ["moving_max_moment_f32", "search_extremes", "search_extremes_f32"]
