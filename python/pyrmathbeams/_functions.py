# Copyright (c) 2026 Kevin J. Rice
"""Table-driven public calls; arrays, results and detail belong to each call."""

import ctypes as c
import sys
from collections.abc import Callable, Iterable, Mapping
from dataclasses import make_dataclass
from enum import IntEnum
from inspect import Parameter, Signature
from typing import Any

from ._errors import check
from ._native import FIELDS, LIB, TYPES, Detail

BeamKind = IntEnum(
    "BeamKind",
    {LIB.rm_beams_kind_name(n).decode().upper(): n for n in range(17)},
    module="pyrmathbeams",
)  # type: ignore[call-overload]
HOME = {"__module__": "pyrmathbeams"}
RESULTS = {
    name: make_dataclass(
        name,
        [(f, float) for f in fields.split()],
        frozen=True,
        namespace=HOME,
    )
    for name, fields in FIELDS.items()
}
LoadKind = IntEnum("LoadKind", {"POINT": 0, "COUPLE": 1, "DISTRIBUTED": 2})
NodeSupport = IntEnum("NodeSupport", {"FREE": 0, "PINNED": 1, "FIXED": 2})


StiffnessSpan = make_dataclass(
    "StiffnessSpan", ["length", "e", "i", "loads"], frozen=True, namespace=HOME
)
FUNCTIONS = {
    "influence_reaction_a": "span load_x",
    "influence_reaction_b": "span load_x",
    "influence_shear": "span section load_x",
    "influence_moment": "span section load_x",
    "influence_deflection": "span section load_x e i",
    "influence_slope": "span section load_x e i",
    "moving_max_moment_at": "span section axles spacings",
    "moving_max_moment": "span axles spacings",
    "search_extremes": "beam e i couples",
    "continuous_span_ends": "spans",
    "continuous_at": "spans span x e i",
    "continuous_extremes": "spans e i",
    "stiffness_solve": "spans supports",
    "stiffness_at": "spans supports span x",
}
OUTPUTS = {"continuous_span_ends": "SpanEnds", "continuous_at": "Response"}
OUTPUTS |= {"search_extremes": "Extremes", "stiffness_at": "Response"}
OUTPUTS["continuous_extremes"] = "Extremes"
OUTPUTS["stiffness_solve"] = "SpanSolution"
SEQUENCES = {"beam", "spans", "axles", "spacings", "couples", "supports"}


def _values(row: Iterable[Any]) -> Iterable[Any]:
    """Return the fields of a record, or the plain sequence itself."""
    return vars(row).values() if hasattr(row, "__dict__") else row


def _span(row: Iterable[Any], types: Mapping[str, Any], scalar: type) -> c.Structure:
    """Marshal one stiffness span; the record keeps its load array alive."""
    length, e, i, loads = _values(row)
    number: Any = scalar
    made = [types["Load"](kind, (number * 4)(*args)) for kind, *args in loads]
    array = (types["Load"] * len(made))(*made)
    return cast(c.Structure, types["StiffnessSpan"](length, e, i, array, len(made)))


def _array(
    name: str, parameter: str, value: Iterable[Any], types: Mapping[str, Any], scalar: type
) -> c.Array[Any]:
    """Marshal one sequence argument into an owned array."""
    rows = list(value)
    item: Any = c.c_uint32 if parameter == "supports" else scalar
    if parameter == "spans" and name.startswith("stiffness"):
        item = types["StiffnessSpan"]
        rows = [_span(v, types, scalar) for v in rows]
    elif parameter == "spans":
        item = types["SpanLoad"]
        rows = [item(*_values(v)) for v in rows]
    return cast(c.Array[Any], (item * len(rows))(*rows))


def factory(name: str, suffix: str = "") -> Callable[..., Any]:
    """Bind Python arguments, marshal owned arrays, and copy immutable results."""
    annotations: dict[str, Any] = {
        p: tuple if p in SEQUENCES else float for p in FUNCTIONS[name].split()
    }
    annotations |= {"span": int} if name in ("continuous_at", "stiffness_at") else {}
    signature = Signature(
        [
            Parameter(p, Parameter.POSITIONAL_OR_KEYWORD, annotation=t)
            for p, t in annotations.items()
        ],
        return_annotation=object,
    )
    scalar: Any = c.c_float if suffix else c.c_double
    types = TYPES[suffix]
    output_name = OUTPUTS.get(name, "MovingMoment")
    function = getattr(LIB, "rm_beams_" + name + suffix)

    def call(*args: object, **kwargs: object) -> object:
        try:
            native: list[Any] = []
            for parameter, value in signature.bind(*args, **kwargs).arguments.items():
                if parameter == "beam":
                    native.append(c.pointer(types["Beam"](value[0], (scalar * 4)(*value[1]))))
                elif parameter in SEQUENCES:
                    array = _array(name, parameter, value, types, scalar)
                    native.extend((array, len(array)))
                else:
                    native.append(value)
            many = name in ("continuous_span_ends", "continuous_extremes", "stiffness_solve")
            output: Any = scalar() if name.startswith("influence") else types[output_name]()
            if many:
                output = (types[output_name] * len(native[0]))()
            detail = Detail()
            pointer = c.cast(c.byref(output), function.argtypes[-2])
            check(function(*native, pointer, c.byref(detail)), detail)
            if name.startswith("influence"):
                return output.value
            fields = FIELDS[output_name].split()
            made = [
                RESULTS[output_name](*(getattr(r, f) for f in fields))
                for r in (output if many else [output])
            ]
            return tuple(made) if many else made[0]
        except (TypeError, c.ArgumentError) as error:
            return sys.modules[f"{__package__}._uncertain"].fallback(
                name, signature.bind(*args, **kwargs).arguments, suffix, error
            )

    for key, value in (
        ("__name__", name + suffix),
        ("__doc__", f"Evaluate {name}; raise BeamsError on C failure."),
        ("__signature__", signature),
    ):
        setattr(call, key, value)
    return call


def pair(name: str) -> tuple[Callable[..., Any], Callable[..., Any]]:
    """Return the f64 function and its f32 twin."""
    return factory(name), factory(name, "_f32")
