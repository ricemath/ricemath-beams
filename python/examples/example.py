#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Example of docs/python.md: prints the lines of capi/examples/example.c in the same formats."""

import sys

import ricemath_beams as beams
from ricemath_beams import _native as native

# The package has no public name for the beam types or the loaded beam: those C exports are
# called through the native layer. ctypes converts a structure argument to its pointer type.


def out(text: str) -> None:
    """Write one line to standard output."""
    sys.stdout.write(text + "\n")


def row(*values: float, digits: int = 15) -> str:
    """Format values like the C format %.15g (or %.6g)."""
    return " ".join(f"{v:.{digits}g}" for v in values)


def main() -> int:
    """Print every line of the C example."""
    e, i = 210e6, 8.0e-5
    lib, types, f32 = native.LIB, native.TYPES[""], native.TYPES["_f32"]
    uniform = types["Beam"](beams.BeamKind.SIMPLE_UNIFORM, (6.0, 10.0, 0.0, 0.0))
    point = types["Beam"](beams.BeamKind.SIMPLE_POINT, (6.0, 2.0, 10.0, 0.0))
    bad = types["Beam"](beams.BeamKind.SIMPLE_POINT, (0.0, 2.0, 10.0, 0.0))
    point32 = f32["Beam"](beams.BeamKind.SIMPLE_POINT, (6.0, 2.0, 10.0, 0.0))
    loads = (types["Load"] * 2)(
        types["Load"](0, (2.0, 10.0, 0.0, 0.0)),
        types["Load"](2, (0.0, 6.0, 4.0, 4.0)),
    )
    fixed_fixed = 2
    loaded = types["LoadedBeam"](6.0, fixed_fixed, loads, 2)
    r, x, s = types["Reactions"](), types["Extremes"](), types["Response"]()
    s32, detail = f32["Response"](), native.Detail()

    lib.rm_beams_reactions(uniform, r, None)
    out("reactions " + row(r.force_a, r.force_b))
    lib.rm_beams_extremes(uniform, e, i, x, None)
    out("extremes " + row(x.moment_value, x.moment_x, x.deflection_value, x.deflection_x))
    lib.rm_beams_at(point, 3.0, e, i, s, None)
    out("at " + row(s.shear, s.moment, s.slope, s.deflection))
    lib.rm_beams_at_f32(point32, 3.0, 210e6, 8.0e-5, s32, None)
    out("at_f32 " + row(s32.shear, s32.moment, s32.slope, s32.deflection, digits=6))
    lib.rm_beams_loaded_reactions(loaded, r, None)
    out("loaded reactions " + row(r.force_a, r.force_b, r.moment_a, r.moment_b))
    lib.rm_beams_loaded_extremes(loaded, e, i, x, None)
    out("loaded extremes " + row(x.moment_value, x.moment_x, x.deflection_value, x.deflection_x))
    m = beams.moving_max_moment(10.0, [8.0, 32.0, 32.0], [14.0, 14.0])
    out("moving " + row(m.value, m.section, m.front))
    ends = beams.continuous_span_ends([(4.0, 3.0, 0.0, 0.0), (4.0, 3.0, 0.0, 0.0)])
    for k, end in enumerate(ends):
        values = (end.moment_left, end.moment_right, end.shear_left, end.shear_right)
        out(f"span {k} ends " + row(*values))
    status = lib.rm_beams_reactions(bad, r, detail)
    kind = lib.rm_beams_error_kind(status)
    out(f"status {status} {lib.rm_beams_status_name(kind).decode()}")
    position = (status >> 8) - 1
    name = lib.rm_beams_error_kind_name(status).decode()
    out(f"error code {status} kind {name} position {position}")
    out(f"error detail {detail.field.decode()}: {detail.reason.decode()}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
