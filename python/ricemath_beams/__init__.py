# Copyright (c) 2026 Kevin J. Rice
"""Checked beam calculations through the repository C library (Python 3.10+)."""

from . import _errors, _functions
from ._native import LIB, LibraryNotFoundError

__version__ = LIB.rm_beams_version().decode()
__all__ = list(_functions.RESULTS)
__all__ += ["LibraryNotFoundError", "BeamKind"]
__all__ += [error.__name__ for error in _errors.ERRORS]
globals().update({error.__name__: error for error in _errors.ERRORS})
globals().update(_functions.RESULTS)
BeamKind = _functions.BeamKind
for _suffix in ("", "_f32"):
    for _name, _parameters in _functions.FUNCTIONS.items():
        globals()[_name + _suffix] = _functions.factory(_name, _parameters, _suffix)
        __all__ += [n + _suffix for n in (_name,)]
