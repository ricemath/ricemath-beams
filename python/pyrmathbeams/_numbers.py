# Copyright (c) 2026 Kevin J. Rice
"""Select numeric inputs without importing optional numeric packages."""

import ctypes as c
import math
import sys
from collections.abc import Callable, Iterable
from fractions import Fraction
from functools import wraps
from inspect import Parameter, signature
from typing import Any

from ._errors import check
from ._native import LIB, Detail


class Ratio(c.Structure):
    """The C signed 64-bit numerator and denominator record."""

    _fields_ = [("num", c.c_int64), ("den", c.c_int64)]


def checked_float(value: int | Fraction) -> float:
    """Convert a rounded input, refusing an integer not exactly held by double."""
    result = float(value)
    if not math.isfinite(result) or (isinstance(value, int) and int(result) != value):
        message = "an integer input must be held exactly by float"
        raise ValueError(message)
    if isinstance(value, Fraction) and value.denominator == 1 and int(result) != value.numerator:
        message = "an integer ratio input must be held exactly by float"
        raise ValueError(message)
    return result


def exact_call(name: str, values: list[Any], form: str) -> float:
    """Call a rounded C ratio or integer export with checked caller-owned inputs."""
    native = []
    parts: tuple[int, ...]
    for value in values:
        if isinstance(value, bool) or not isinstance(value, int | Fraction):
            message = "ratio inputs must be int or Fraction; bool is refused"
            raise TypeError(message)
        checked_float(value)
        if form == "i64":
            if not isinstance(value, int):
                message = "the _i64 form takes int inputs"
                raise TypeError(message)
            parts = (value,)
        else:
            fraction = Fraction(value)
            parts = (fraction.numerator, fraction.denominator)
        if any(not -(2**63) <= part < 2**63 for part in parts):
            message = "the C input must fit a signed 64-bit integer"
            raise OverflowError(message)
        native.append(Ratio(*parts) if form == "ratio" else value)
    function = getattr(LIB, f"rm_beams_{name}_{form}")
    result, detail = c.c_double(), Detail()
    check(function(*native, c.byref(result), c.byref(detail)), detail)
    return result.value


def single_inputs(values: list[Any]) -> bool:
    """Detect already-imported numpy scalars and reject mixed precision."""
    np = sys.modules.get("numpy")
    kind = getattr(np, "float32", ())
    singles = [isinstance(v, kind) for v in values]
    if any(singles) and not all(singles):
        message = "numpy.float32 must be used for every real argument"
        raise TypeError(message)
    return all(singles)


def single_values(values: list[Any]) -> list[Any]:
    """Check finite single inputs while preserving optional measured values."""
    converted = [checked_float(v) if isinstance(v, int | Fraction) else v for v in values]
    for value in converted:
        if hasattr(value, "nominal"):
            continue
        if math.isfinite(value) and abs(value) > (2 - 2**-23) * 2**127:
            message = "input exceeds the finite f32 range"
            raise OverflowError(message)
    return converted


def wrapper(
    plain: Callable[..., Any], single: Callable[..., Any], name: str, form: str = ""
) -> Callable[..., Any]:
    """Preserve the visible signature while selecting or enforcing a numeric form."""
    sig = signature(plain)

    @wraps(plain)
    def call(*args: object, **kwargs: object) -> object:
        bound = sig.bind(*args, **kwargs)
        values = list(bound.arguments.values())
        if any(isinstance(v, bool) for v in values):
            message = "bool is not a real-number input"
            raise TypeError(message)
        if form in ("ratio", "i64"):
            return exact_call(name, values, form)
        if form == "f32" or single_inputs(values):
            return single(*single_values(values))
        if any(isinstance(v, int | Fraction) for v in values):
            if all(isinstance(v, int | Fraction) for v in values):
                return exact_call(name, values, "ratio")
            for key, value in bound.arguments.items():
                if isinstance(value, int | Fraction):
                    bound.arguments[key] = checked_float(value)
        return plain(*bound.args, **bound.kwargs)

    call.__name__ = name + ("_" + form if form else "")
    if form == "f32":
        call.__wrapped__ = single  # type: ignore[attr-defined]
    return call


def bind(namespace: dict[str, Any], name: str, params: tuple[str, ...], *, has_f32: bool) -> None:
    """Install one catalogue row using the existing backend and C ratio ABI."""
    plain, single = namespace[name], namespace[name + "_f32"]
    for form, scalar in (("ratio", Ratio), ("i64", c.c_int64)):
        function = getattr(LIB, f"rm_beams_{name}_{form}")
        function.argtypes = [*([scalar] * len(params)), c.POINTER(c.c_double), c.POINTER(Detail)]
        function.restype = c.c_int32
        namespace[name + "_" + form] = wrapper(plain, single, name, form)
        namespace["__all__"].append(name + "_" + form)
    namespace[name] = wrapper(plain, single, name)
    if has_f32:
        namespace[name + "_f32"] = wrapper(plain, single, name, "f32")


def input_leaves(value: object) -> list[object]:
    """Read scalar leaves of existing moving-load sequences without changing ownership."""
    if isinstance(value, Iterable) and not isinstance(value, (str, bytes)):
        return [leaf for part in value for leaf in input_leaves(part)]
    return [value]


def checked_input(value: object) -> object:
    """Check structured-call scalars without manufacturing a ratio ABI."""
    if isinstance(value, Iterable) and not isinstance(value, (str, bytes)):
        return [checked_input(part) for part in value]
    if isinstance(value, Fraction):
        message = "this list or structure binding has no ratio input form"
        raise TypeError(message)
    if isinstance(value, bool):
        message = "bool is not a real-number input"
        raise TypeError(message)
    return checked_float(value) if isinstance(value, int) else value


def structured_wrapper(
    plain: Callable[..., Any], single: Callable[..., Any], *, force_single: bool = False
) -> Callable[..., Any]:
    """Select existing f32 calls for moving loads or a beam check; keep ratio exclusions."""
    sig = signature(plain)
    if plain.__name__ == "beam_check":
        sig = sig.replace(
            parameters=[*sig.parameters.values(), Parameter("load", Parameter.VAR_KEYWORD)]
        )

    @wraps(plain)
    def call(*args: object, **kwargs: object) -> object:
        bound = sig.bind(*args, **kwargs)
        for key, value in bound.arguments.items():
            if key == "case":
                continue
            if key == "load":
                bound.arguments[key] = {k: checked_input(v) for k, v in value.items()}
            else:
                bound.arguments[key] = checked_input(value)
        values = []
        for key, value in bound.arguments.items():
            if key != "case":
                values.extend(input_leaves(list(value.values()) if key == "load" else value))
        use_single = force_single or single_inputs(values)
        if use_single:
            single_values(values)
        return (single if use_single else plain)(*bound.args, **bound.kwargs)

    return call


def bind_structured(namespace: dict[str, Any], name: str) -> None:
    """Install dispatch only where the catalogue already has a native f32 form."""
    plain, single = namespace[name], namespace[name + "_f32"]
    namespace[name] = structured_wrapper(plain, single)
    namespace[name + "_f32"] = structured_wrapper(plain, single, force_single=True)
