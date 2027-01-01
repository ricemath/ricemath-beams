# Copyright (c) 2026 Kevin J. Rice
from collections.abc import Sequence
from dataclasses import dataclass
from enum import IntEnum
from fractions import Fraction

from numpy import float32 as _Float32
from typing import Protocol, TypeAlias, TypeVar, overload

__version__: str
__all__: list[str] = []

class LibraryNotFoundError(OSError): ...

class BeamsError(Exception):
    status: int
    kind: int
    kind_name: str
    name: str
    reason: str
    position: int | None
    expected: int
    found: int
    index: int
    expected_value: float
    found_value: float

class InvalidInputError(BeamsError, ValueError): ...
class LengthMismatchError(BeamsError, ValueError): ...
class NoValueError(BeamsError, ArithmeticError): ...
class NullPointerError(BeamsError, ValueError): ...
class PanicError(BeamsError, Exception): ...
class UnknownError(BeamsError, Exception): ...
class NearLimitWarning(UserWarning): ...

class UncertainNumber(Protocol):
    @property
    def nominal(self) -> float: ...
    @property
    def std_dev(self) -> float: ...

_U = TypeVar("_U", bound=UncertainNumber)

class BeamKind(IntEnum):
    SIMPLE_POINT = 0
    SIMPLE_UNIFORM = 1
    SIMPLE_PARTIAL_UNIFORM = 2
    SIMPLE_TRIANGULAR = 3
    SIMPLE_COUPLE = 4
    SIMPLE_END_MOMENTS = 5
    CANTILEVER_POINT = 6
    CANTILEVER_UNIFORM = 7
    CANTILEVER_END_COUPLE = 8
    CANTILEVER_PARTIAL_UNIFORM = 9
    CANTILEVER_TRIANGULAR = 10
    FIXED_POINT = 11
    FIXED_UNIFORM = 12
    PROPPED_POINT = 13
    PROPPED_UNIFORM = 14
    OVERHANG_POINT = 15
    OVERHANG_UNIFORM = 16

@dataclass(frozen=True)
class Reactions:
    force_a: float
    force_b: float
    moment_a: float
    moment_b: float

@dataclass(frozen=True)
class Response:
    shear: float
    moment: float
    slope: float
    deflection: float

@dataclass(frozen=True)
class Extremes:
    moment_value: float
    moment_x: float
    deflection_value: float
    deflection_x: float

@dataclass(frozen=True)
class MovingMoment:
    value: float
    section: float
    front: float

@dataclass(frozen=True)
class SpanLoad:
    length: float
    w: float
    p: float
    a: float

class LoadKind(IntEnum):
    POINT = 0
    COUPLE = 1
    DISTRIBUTED = 2

class NodeSupport(IntEnum):
    FREE = 0
    PINNED = 1
    FIXED = 2

@dataclass(frozen=True)
class StiffnessSpan:
    length: float
    e: float
    i: float
    loads: Sequence[Sequence[float]]

@dataclass(frozen=True)
class SpanSolution:
    force_a: float
    force_b: float
    moment_a: float
    moment_b: float
    deflection_a: float
    slope_a: float
    deflection_b: float
    slope_b: float

@dataclass(frozen=True)
class SpanEnds:
    moment_left: float
    moment_right: float
    shear_left: float
    shear_right: float

_Real: TypeAlias = float | int | Fraction | _Float32

Seq: TypeAlias = Sequence[float]
Beam: TypeAlias = tuple[BeamKind | int, Seq]
Spans: TypeAlias = Sequence[SpanLoad | Seq]

class UncertainExtremes(Protocol[_U]):
    moment_value: _U | float | None
    moment_x: _U | float | None
    deflection_value: _U | float | None
    deflection_x: _U | float | None
    unavailable: dict[str, str]

UncertainBeam: TypeAlias = tuple[BeamKind | int, Sequence[float | _U]]

@overload
def influence_reaction_a(span: float, load_x: float) -> float: ...
@overload
def influence_reaction_a(span: _U, load_x: float | _U) -> _U: ...
@overload
def influence_reaction_a(span: float, load_x: _U) -> _U: ...
@overload
def influence_reaction_b(span: float, load_x: float) -> float: ...
@overload
def influence_reaction_b(span: _U, load_x: float | _U) -> _U: ...
@overload
def influence_reaction_b(span: float, load_x: _U) -> _U: ...
@overload
def influence_shear(span: float, section: float, load_x: float) -> float: ...
@overload
def influence_shear(span: _U, section: float | _U, load_x: float | _U) -> _U: ...
@overload
def influence_shear(span: float, section: _U, load_x: float | _U) -> _U: ...
@overload
def influence_shear(span: float, section: float, load_x: _U) -> _U: ...
@overload
def influence_moment(span: float, section: float, load_x: float) -> float: ...
@overload
def influence_moment(span: _U, section: float | _U, load_x: float | _U) -> _U: ...
@overload
def influence_moment(span: float, section: _U, load_x: float | _U) -> _U: ...
@overload
def influence_moment(span: float, section: float, load_x: _U) -> _U: ...
def moving_max_moment_at(
    span: float,
    section: float,
    axles: Seq,
    spacings: Seq,
) -> MovingMoment: ...
def moving_max_moment(span: float, axles: Seq, spacings: Seq) -> MovingMoment: ...

class BeamCase(IntEnum):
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
    reactions: Reactions
    largest_shear: float
    extremes: Extremes
    stress: float
    span_ratio: float | None

def beam_check(
    length: float,
    case: BeamCase,
    e: float,
    i: float,
    extreme_fibre: float,
    *,
    a: float | None = None,
    p: float | None = None,
    w: float | None = None,
) -> BeamCheck: ...
def beam_check_f32(
    length: float,
    case: BeamCase,
    e: float,
    i: float,
    extreme_fibre: float,
    *,
    a: float | None = None,
    p: float | None = None,
    w: float | None = None,
) -> BeamCheck: ...
@overload
def search_extremes(beam: Beam, e: float, i: float, couples: Seq) -> Extremes: ...
@overload
def search_extremes(
    beam: UncertainBeam[_U], e: float | _U, i: float | _U, couples: Seq
) -> Extremes | UncertainExtremes[_U]: ...
def continuous_span_ends(spans: Spans) -> tuple[SpanEnds, ...]: ...
@overload
def influence_deflection(
    span: float, section: float, load_x: float, e: float, i: float
) -> float: ...
@overload
def influence_deflection(
    span: _U, section: float | _U, load_x: float | _U, e: float | _U, i: float | _U
) -> _U: ...
@overload
def influence_deflection(
    span: float, section: _U, load_x: float | _U, e: float | _U, i: float | _U
) -> _U: ...
@overload
def influence_deflection(
    span: float, section: float, load_x: _U, e: float | _U, i: float | _U
) -> _U: ...
@overload
def influence_deflection(
    span: float, section: float, load_x: float, e: _U, i: float | _U
) -> _U: ...
@overload
def influence_deflection(span: float, section: float, load_x: float, e: float, i: _U) -> _U: ...
@overload
def influence_slope(span: float, section: float, load_x: float, e: float, i: float) -> float: ...
@overload
def influence_slope(
    span: _U, section: float | _U, load_x: float | _U, e: float | _U, i: float | _U
) -> _U: ...
@overload
def influence_slope(
    span: float, section: _U, load_x: float | _U, e: float | _U, i: float | _U
) -> _U: ...
@overload
def influence_slope(
    span: float, section: float, load_x: _U, e: float | _U, i: float | _U
) -> _U: ...
@overload
def influence_slope(span: float, section: float, load_x: float, e: _U, i: float | _U) -> _U: ...
@overload
def influence_slope(span: float, section: float, load_x: float, e: float, i: _U) -> _U: ...
def continuous_extremes(spans: Spans, e: float, i: float) -> tuple[Extremes, ...]: ...
def continuous_at(spans: Spans, span: int, x: float, e: float, i: float) -> Response: ...
@overload
def influence_reaction_a_f32(span: float, load_x: float) -> float: ...
@overload
def influence_reaction_a_f32(span: _U, load_x: float | _U) -> _U: ...
@overload
def influence_reaction_a_f32(span: float, load_x: _U) -> _U: ...
@overload
def influence_reaction_b_f32(span: float, load_x: float) -> float: ...
@overload
def influence_reaction_b_f32(span: _U, load_x: float | _U) -> _U: ...
@overload
def influence_reaction_b_f32(span: float, load_x: _U) -> _U: ...
@overload
def influence_shear_f32(span: float, section: float, load_x: float) -> float: ...
@overload
def influence_shear_f32(span: _U, section: float | _U, load_x: float | _U) -> _U: ...
@overload
def influence_shear_f32(span: float, section: _U, load_x: float | _U) -> _U: ...
@overload
def influence_shear_f32(span: float, section: float, load_x: _U) -> _U: ...
@overload
def influence_moment_f32(span: float, section: float, load_x: float) -> float: ...
@overload
def influence_moment_f32(span: _U, section: float | _U, load_x: float | _U) -> _U: ...
@overload
def influence_moment_f32(span: float, section: _U, load_x: float | _U) -> _U: ...
@overload
def influence_moment_f32(span: float, section: float, load_x: _U) -> _U: ...
def moving_max_moment_at_f32(
    span: float,
    section: float,
    axles: Seq,
    spacings: Seq,
) -> MovingMoment: ...
def moving_max_moment_f32(span: float, axles: Seq, spacings: Seq) -> MovingMoment: ...
@overload
def search_extremes_f32(beam: Beam, e: float, i: float, couples: Seq) -> Extremes: ...
@overload
def search_extremes_f32(
    beam: UncertainBeam[_U], e: float | _U, i: float | _U, couples: Seq
) -> Extremes | UncertainExtremes[_U]: ...
def continuous_span_ends_f32(spans: Spans) -> tuple[SpanEnds, ...]: ...
@overload
def influence_deflection_f32(
    span: float, section: float, load_x: float, e: float, i: float
) -> float: ...
@overload
def influence_deflection_f32(
    span: _U, section: float | _U, load_x: float | _U, e: float | _U, i: float | _U
) -> _U: ...
@overload
def influence_deflection_f32(
    span: float, section: _U, load_x: float | _U, e: float | _U, i: float | _U
) -> _U: ...
@overload
def influence_deflection_f32(
    span: float, section: float, load_x: _U, e: float | _U, i: float | _U
) -> _U: ...
@overload
def influence_deflection_f32(
    span: float, section: float, load_x: float, e: _U, i: float | _U
) -> _U: ...
@overload
def influence_deflection_f32(span: float, section: float, load_x: float, e: float, i: _U) -> _U: ...
@overload
def influence_slope_f32(
    span: float, section: float, load_x: float, e: float, i: float
) -> float: ...
@overload
def influence_slope_f32(
    span: _U, section: float | _U, load_x: float | _U, e: float | _U, i: float | _U
) -> _U: ...
@overload
def influence_slope_f32(
    span: float, section: _U, load_x: float | _U, e: float | _U, i: float | _U
) -> _U: ...
@overload
def influence_slope_f32(
    span: float, section: float, load_x: _U, e: float | _U, i: float | _U
) -> _U: ...
@overload
def influence_slope_f32(span: float, section: float, load_x: float, e: _U, i: float | _U) -> _U: ...
@overload
def influence_slope_f32(span: float, section: float, load_x: float, e: float, i: _U) -> _U: ...
def continuous_extremes_f32(spans: Spans, e: float, i: float) -> tuple[Extremes, ...]: ...
def continuous_at_f32(spans: Spans, span: int, x: float, e: float, i: float) -> Response: ...
def stiffness_solve(
    spans: Sequence[StiffnessSpan], supports: Sequence[int]
) -> tuple[SpanSolution, ...]: ...
def stiffness_at(
    spans: Sequence[StiffnessSpan], supports: Sequence[int], span: int, x: float
) -> Response: ...
def stiffness_solve_f32(
    spans: Sequence[StiffnessSpan], supports: Sequence[int]
) -> tuple[SpanSolution, ...]: ...
def stiffness_at_f32(
    spans: Sequence[StiffnessSpan], supports: Sequence[int], span: int, x: float
) -> Response: ...

# @generated number forms: tools/gen_python_number_forms.py
@overload
def influence_reaction_a(span: _Real, load_x: _Real) -> float: ...
def influence_reaction_a_ratio(span: int | Fraction, load_x: int | Fraction) -> float: ...
def influence_reaction_a_i64(span: int, load_x: int) -> float: ...
@overload
def influence_reaction_b(span: _Real, load_x: _Real) -> float: ...
def influence_reaction_b_ratio(span: int | Fraction, load_x: int | Fraction) -> float: ...
def influence_reaction_b_i64(span: int, load_x: int) -> float: ...
@overload
def influence_shear(span: _Real, section: _Real, load_x: _Real) -> float: ...
def influence_shear_ratio(span: int | Fraction, section: int | Fraction, load_x: int | Fraction) -> float: ...
def influence_shear_i64(span: int, section: int, load_x: int) -> float: ...
@overload
def influence_moment(span: _Real, section: _Real, load_x: _Real) -> float: ...
def influence_moment_ratio(span: int | Fraction, section: int | Fraction, load_x: int | Fraction) -> float: ...
def influence_moment_i64(span: int, section: int, load_x: int) -> float: ...
@overload
def influence_deflection(span: _Real, section: _Real, load_x: _Real, e: _Real, i: _Real) -> float: ...
def influence_deflection_ratio(span: int | Fraction, section: int | Fraction, load_x: int | Fraction, e: int | Fraction, i: int | Fraction) -> float: ...
def influence_deflection_i64(span: int, section: int, load_x: int, e: int, i: int) -> float: ...
@overload
def influence_slope(span: _Real, section: _Real, load_x: _Real, e: _Real, i: _Real) -> float: ...
def influence_slope_ratio(span: int | Fraction, section: int | Fraction, load_x: int | Fraction, e: int | Fraction, i: int | Fraction) -> float: ...
def influence_slope_i64(span: int, section: int, load_x: int, e: int, i: int) -> float: ...
# end generated number forms
