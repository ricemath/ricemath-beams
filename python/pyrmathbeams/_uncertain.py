# Copyright (c) 2026 Kevin J. Rice
"""Optional affine propagation using the caller's arithmetic and the C gradients."""

import ctypes as c
import sys
import warnings
from dataclasses import field, make_dataclass
from typing import TYPE_CHECKING, Any, cast

from ._errors import check
from ._functions import RESULTS, StiffnessSpan, pair
from ._native import FIELDS, LIB, Detail

if TYPE_CHECKING:
    from typing import Any


class NearLimitWarning(UserWarning):
    """The two-standard-deviation input interval reaches a limit or formula seam."""


UNCERTAIN_RESULTS = {
    name: make_dataclass(
        "Uncertain" + name,
        [("unavailable", dict[str, str], field(default_factory=dict))],
        bases=(result,),
        frozen=True,
        namespace={"__module__": "pyrmathbeams"},
    )
    for name, result in RESULTS.items()
}


def measured(value: object) -> bool:
    """Inspect the uncertainty protocol only for nonnumeric inputs."""
    return (
        not isinstance(value, (int, float))
        and hasattr(value, "nominal")
        and hasattr(value, "std_dev")
    )


def covariance(a: object, b: object) -> float:
    """Use the caller's covariance operation without importing its package."""
    if a is b:
        return float(cast(Any, a).std_dev * cast(Any, b).std_dev)
    operation = getattr(a, "covariance", None)
    if callable(operation):
        return float(operation(b))
    module = sys.modules.get(type(a).__module__)
    operation = getattr(module, "covariance", None)
    if callable(operation):
        return cast("float", operation(a, b))
    operation = getattr(module, "covariance_matrix", None)
    if callable(operation):
        matrix = cast(list[list[float]], operation([a, b]))
        return matrix[0][1]
    return 0.0


def propagate(
    name: str,
    inputs: list[Any],
    names: list[str],
    suffix: str = "",
    beam: tuple[Any, Any] | None = None,
) -> object:
    """Call C for the full gradient, then retain the input sources with affine arithmetic."""
    kind, nominal_call = beam if beam is not None else (None, None)
    scalar = c.c_float if suffix else c.c_double
    n = len(inputs)
    nominal = [x.nominal if measured(x) else x for x in inputs]
    std = [x.std_dev if measured(x) else 0 for x in inputs]
    values, deviations = (scalar * n)(*nominal), (scalar * n)(*std)
    corr = [float(i == j) for i in range(n) for j in range(n)]
    for i in range(n):
        for j in range(i):
            if std[i] > 0 and std[j] > 0:
                corr[i * n + j] = corr[j * n + i] = (
                    covariance(inputs[i], inputs[j]) / std[i] / std[j]
                )
    matrix = (scalar * (n * n))(*corr)
    count = 1 if name.startswith("influence") else 4
    out, uncertainty, notes, gradient = (
        (scalar * count)(),
        (scalar * count)(),
        (c.c_int32 * count)(),
        (scalar * (count * n))(),
    )
    function = getattr(LIB, "rm_beams_" + name + suffix + "_propagate")
    pointer = c.POINTER(scalar)
    function.argtypes = (
        ([c.c_uint32] if kind is not None else [])
        + [pointer] * 5
        + [c.POINTER(c.c_int32), pointer, c.POINTER(Detail)]
    )
    # Inputs value/std_dev/corr, then outputs value/std_dev/note/gradient/detail.
    detail = Detail()
    args = ([kind] if kind is not None else []) + [
        values,
        deviations,
        matrix,
        out,
        uncertainty,
        notes,
        gradient,
        c.byref(detail),
    ]
    check(function(*args), detail)
    nominal_output = nominal_call() if nominal_call is not None else None
    result: list[Any] = []
    unavailable: dict[str, str] = {}
    output_name = {"at": "Response", "reactions": "Reactions", "extremes": "Extremes"}.get(name)
    fields = FIELDS[output_name].split() if output_name else ["value"]
    warned = set()
    for row in range(count):
        note = notes[row]
        position = (note >> 8) - 1
        input_name = names[position] if 0 <= position < n else "input"
        if note & 255 == 2:
            result.append(None)
            unavailable[fields[row]] = f"{fields[row]} unavailable: jump near {input_name}"
            continue
        if note and input_name not in warned:
            warnings.warn(f"near_limit: {input_name}", NearLimitWarning, stacklevel=3)
            warned.add(input_name)
        value = out[row] if nominal_output is None else getattr(nominal_output, fields[row])
        for j, x in enumerate(inputs):
            if measured(x):
                value = value + gradient[row * n + j] * (x - x.nominal)
        result.append(value)
    if output_name:
        return UNCERTAIN_RESULTS[output_name](*result, unavailable=unavailable)
    return result[0]


def contains(value: object) -> bool:
    """Find a measured value in a rejected scalar or nested array argument."""
    if measured(value):
        return True
    if isinstance(value, (RESULTS["SpanLoad"], StiffnessSpan)):
        return any(contains(x) for x in vars(value).values())
    return isinstance(value, (list, tuple)) and any(contains(x) for x in value)


def fallback(name: str, arguments: dict[str, Any], suffix: str, error: Exception) -> object:
    """Handle measured scalar arguments after ordinary numeric marshalling failed."""
    if name.startswith("influence") and any(measured(x) for x in arguments.values()):
        return propagate(name, list(arguments.values()), list(arguments), suffix)
    if name == "search_extremes":
        kind, values = arguments["beam"]
        count = 3 if kind in (0, 5, 6) else 2
        inputs = [*values[:count], arguments["e"], arguments["i"]]
        if any(measured(x) for x in inputs):
            if arguments["couples"]:
                message = "uncertain search_extremes requires no couples"
                raise TypeError(message) from error
            if len(values) < count:
                raise error
            names = ["span", "a", "p"] if kind in (0, 6) else ["span", "w"]
            if kind in (6, 7, 8, 10):
                names[0] = "length"
            nominal = [x.nominal if measured(x) else x for x in inputs]

            def nominal_call() -> object:
                return pair(name)[bool(suffix)]((kind, nominal[:count]), *nominal[count:], [])

            return propagate("extremes", inputs, [*names, "e", "i"], suffix, (kind, nominal_call))

    if not any(contains(x) for x in arguments.values()):
        raise error
    message = "uncertain numbers require a scalar propagation call; arrays require plain numbers"
    raise TypeError(message) from error
