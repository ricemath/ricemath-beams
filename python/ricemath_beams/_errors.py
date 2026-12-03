# Copyright (c) 2026 Kevin J. Rice
"""Exceptions retain the caller-owned C error detail."""

from ._native import LIB, Detail


class BeamsError(Exception):
    """A C status and its independent detail record."""

    def __init__(self, status: int, detail: Detail) -> None:
        """Copy valid detail fields before the call record expires."""
        self.status, self.kind = status, status & 255
        self.kind_name = LIB.rm_beams_error_kind_name(status).decode()
        self.name, self.reason = detail.field.decode(), detail.reason.decode()
        self.position = (status >> 8) - 1 if status >> 8 else None
        for bit, name in enumerate(("expected", "found", "index", "expected_value", "found_value")):
            if detail.set & (1 << bit):
                setattr(self, name, getattr(detail, name))
        super().__init__(f"{self.kind_name}: {self.name}: {self.reason}")


InvalidInputError = type("InvalidInputError", (BeamsError, ValueError), {})
LengthMismatchError = type("LengthMismatchError", (BeamsError, ValueError), {})
NoValueError = type("NoValueError", (BeamsError, ArithmeticError), {})
NullPointerError = type("NullPointerError", (BeamsError, ValueError), {})
PanicError = type("PanicError", (BeamsError,), {})
UnknownError = type("UnknownError", (BeamsError,), {})
ERRORS = (
    BeamsError,
    InvalidInputError,
    LengthMismatchError,
    NoValueError,
    NullPointerError,
    PanicError,
    UnknownError,
)


def check(code: int, detail: Detail) -> None:
    """Raise the subclass selected by a nonzero C status."""
    if code:
        raise ERRORS[code & 255 if code & 255 < len(ERRORS) else 6](code, detail)
