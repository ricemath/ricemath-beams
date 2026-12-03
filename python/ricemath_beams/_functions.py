# Copyright (c) 2026 Kevin J. Rice
"""Table-driven public calls; arrays, results and detail belong to each call."""

import ctypes as c
from collections.abc import Callable
from dataclasses import make_dataclass
from enum import IntEnum
from inspect import Parameter, Signature
from typing import Any

from ._errors import check
from ._native import FIELDS, LIB, TYPES, Detail

BeamKind = IntEnum("BeamKind", {LIB.rm_beams_kind_name(n).decode().upper(): n for n in range(17)})
RESULTS = {
    name: make_dataclass(
        name,
        [(f, float) for f in fields.split()],
        frozen=True,
        namespace={"__module__": "ricemath_beams"},
    )
    for name, fields in FIELDS.items()
}
FUNCTIONS = {
    "influence_reaction_a": "span load_x",
    "influence_reaction_b": "span load_x",
    "influence_shear": "span section load_x",
    "influence_moment": "span section load_x",
    "moving_max_moment_at": "span section axles spacings",
    "moving_max_moment": "span axles spacings",
    "search_extremes": "beam e i couples",
    "continuous_span_ends": "spans",
    "continuous_at": "spans span x e i",
}
OUTPUTS = {"continuous_span_ends": "SpanEnds", "continuous_at": "Response"}
OUTPUTS |= {"search_extremes": "Extremes"}
SEQUENCES = {"beam", "spans", "axles", "spacings", "couples"}


def factory(name: str, suffix: str = "") -> Callable[..., Any]:
    """Bind Python arguments, marshal owned arrays, and copy immutable results."""
    annotations = {p: tuple if p in SEQUENCES else float for p in FUNCTIONS[name].split()}
    annotations |= {"span": int} if name == "continuous_at" else {}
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
        native: list[Any] = []
        for parameter, value in signature.bind(*args, **kwargs).arguments.items():
            if parameter == "beam":
                native.append(c.pointer(types["Beam"](value[0], (scalar * 4)(*value[1]))))
            elif parameter in SEQUENCES:
                item = types["SpanLoad"] if parameter == "spans" else scalar
                rows = list(value)
                if parameter == "spans":
                    rows = [
                        item(*(vars(v).values() if hasattr(v, "__dict__") else v)) for v in rows
                    ]
                native.extend(((item * len(rows))(*rows), len(rows)))
            else:
                native.append(value)
        many = name == "continuous_span_ends"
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
