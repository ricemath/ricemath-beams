# Copyright (c) 2026 Kevin J. Rice
"""Table-driven public calls; arrays, results and detail belong to each call."""

import ctypes as c
from collections.abc import Callable
from dataclasses import astuple, make_dataclass
from enum import IntEnum
from inspect import Parameter, Signature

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


def factory(name: str, parameters: str, suffix: str) -> Callable:
    """Bind Python arguments, marshal owned arrays, and copy immutable results."""
    sequence_names = {"beam", "spans", "axles", "spacings", "couples"}
    annotations = {p: tuple if p in sequence_names else float for p in parameters.split()}
    if name == "continuous_at":
        annotations["span"] = int
    signature = Signature(
        [
            Parameter(p, Parameter.POSITIONAL_OR_KEYWORD, annotation=t)
            for p, t in annotations.items()
        ],
        return_annotation=object,
    )
    scalar, types = (c.c_float if suffix else c.c_double), TYPES[suffix]
    output_name = {
        "continuous_span_ends": "SpanEnds",
        "continuous_at": "Response",
        "search_extremes": "Extremes",
    }.get(name, "MovingMoment")

    def call(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs).arguments
        native = []
        for parameter, value in bound.items():
            if parameter == "beam":
                kind, values = value
                native.append(c.pointer(types["Beam"](kind, (scalar * 4)(*values))))
            elif parameter in {"spans", "axles", "spacings", "couples"}:
                item = types["SpanLoad"] if parameter == "spans" else scalar
                values = value
                if parameter == "spans":
                    values = [
                        item(*(astuple(v) if isinstance(v, RESULTS["SpanLoad"]) else v))
                        for v in value
                    ]
                native.extend(((item * len(values))(*values), len(values)))
            else:
                native.append(value)
        output = scalar() if name.startswith("influence") else types[output_name]()
        if name == "continuous_span_ends":
            output = (types[output_name] * len(bound["spans"]))()
        detail = Detail()
        function = getattr(LIB, "rm_beams_" + name + suffix)
        pointer = c.cast(c.byref(output), function.argtypes[-2])
        check(function(*native, pointer, c.byref(detail)), detail)
        if name.startswith("influence"):
            return output.value
        records = output if name == "continuous_span_ends" else (output,)
        result = tuple(
            RESULTS[output_name](*(getattr(r, f) for f in FIELDS[output_name].split()))
            for r in records
        )
        return result if name == "continuous_span_ends" else result[0]

    call.__name__, call.__doc__ = name + suffix, f"Evaluate {name}; raise BeamsError on C failure."
    call.__signature__ = signature
    return call
