"""Independent 50-digit uncertainty reference from spec/influence_*.yaml.

The deflection/slope formulas use the textbook Green function, rather than the
Rust product form. No Rust derivative implementation is imported or inspected.
Run from the repository root with python3 tools/oracle/uncertain_reference.py.
"""

import platform
from collections.abc import Callable, Sequence
from datetime import UTC, datetime
from pathlib import Path

import mpmath as mp


def influence(name: str, args: Sequence[mp.mpf]) -> mp.mpf:
    """Evaluate the influence formulas identified by the corresponding spec."""
    length, load = args[0], args[-1] if len(args) == 2 else args[2]
    if name == "reaction_a":
        return (length - load) / length
    if name == "reaction_b":
        return load / length
    section = args[1]
    if name == "shear":
        return -load / length if load <= section else (length - load) / length
    if name == "moment":
        return (
            load * (length - section) / length
            if load <= section
            else section * (length - load) / length
        )
    young, inertia = args[3:]
    if section < load:
        x, b, sign = section, length - load, -1
    else:
        x, b, sign = length - section, load, 1
    if name == "deflection":
        return -b * x * (length**2 - b**2 - x**2) / (6 * length * young * inertia)
    return sign * b * (length**2 - b**2 - 3 * x**2) / (6 * length * young * inertia)


def variation(
    name: str, values: list[mp.mpf], index: int
) -> Callable[[mp.mpf], mp.mpf]:
    """Bind one input while independently differentiating the scalar formula."""

    def varied(x: mp.mpf) -> mp.mpf:
        args = values.copy()
        args[index] = x
        return influence(name, args)

    return varied


def encode(values: Sequence[mp.mpf]) -> str:
    """Encode high-precision reference values without conversion through float."""
    return ",".join(mp.nstr(x, 48) for x in values)


def beam_reactions(name: str, args: Sequence[mp.mpf]) -> list[mp.mpf]:
    """Independent support equilibrium for the smooth load cases."""
    length, w = args[:2]
    z = mp.mpf(0)
    return {
        "simple_uniform": [w * length / 2, w * length / 2, z, z],
        "simple_triangular": [w * length / 6, w * length / 3, z, z],
        "cantilever_uniform": [w * length, z, -w * length**2 / 2, z],
        "cantilever_triangular": [w * length / 2, z, -w * length**2 / 6, z],
        "cantilever_end_couple": [z, z, -w, z],
        "fixed_uniform": [
            w * length / 2,
            w * length / 2,
            -w * length**2 / 12,
            -w * length**2 / 12,
        ],
        "propped_uniform": [
            5 * w * length / 8,
            3 * w * length / 8,
            -w * length**2 / 8,
            z,
        ],
    }[name]


def beam_at(name: str, args: Sequence[mp.mpf]) -> list[mp.mpf]:
    """Dimensional beam formulas, independent of the Rust derivative operations."""
    length, w, x, e, i = args
    ei = e * i
    z = mp.mpf(0)
    return {
        "simple_uniform": [
            w * (length / 2 - x),
            w * x * (length - x) / 2,
            -w * (length**3 - 6 * length * x * x + 4 * x**3) / (24 * ei),
            -w * x * (length**3 - 2 * length * x * x + x**3) / (24 * ei),
        ],
        "simple_triangular": [
            w * (length * length - 3 * x * x) / (6 * length),
            w * x * (length * length - x * x) / (6 * length),
            -w
            * (7 * length**4 - 30 * length * length * x * x + 15 * x**4)
            / (360 * length * ei),
            -w
            * x
            * (length * length - x * x)
            * (7 * length * length - 3 * x * x)
            / (360 * length * ei),
        ],
        "cantilever_uniform": [
            w * (length - x),
            -w * (length - x) ** 2 / 2,
            -w * x * (3 * length * length - 3 * length * x + x * x) / (6 * ei),
            -w * x * x * (6 * length * length - 4 * length * x + x * x) / (24 * ei),
        ],
        "cantilever_triangular": [
            w * (length - x) ** 2 / (2 * length),
            -w * (length - x) ** 3 / (6 * length),
            -w * (length**4 - (length - x) ** 4) / (24 * length * ei),
            -w
            * x
            * x
            * (10 * length**3 - 10 * length * length * x + 5 * length * x * x - x**3)
            / (120 * length * ei),
        ],
        "cantilever_end_couple": [z, -w, -w * x / ei, -w * x * x / (2 * ei)],
        "fixed_uniform": [
            w * (length / 2 - x),
            -w * (length * length - 6 * length * x + 6 * x * x) / 12,
            -w * x * (length - x) * (length - 2 * x) / (12 * ei),
            -w * x * x * (length - x) ** 2 / (24 * ei),
        ],
        "propped_uniform": [
            w * (5 * length / 8 - x),
            w * (length - x) * (4 * x - length) / 8,
            -w * x * (6 * length * length - 15 * length * x + 8 * x * x) / (48 * ei),
            -w * x * x * (length - x) * (3 * length - 2 * x) / (48 * ei),
        ],
    }[name]


def beam_extremes(name: str, args: Sequence[mp.mpf]) -> list[mp.mpf]:
    """Stationary points and extreme values from the checked spec forms."""
    length, w, e, i = args
    q_tri = mp.sqrt(1 - mp.sqrt(mp.mpf(8) / 15))
    q_prop = (15 - mp.sqrt(33)) / 16
    z = mp.mpf(0)
    return {
        "simple_uniform": [
            w * length**2 / 8,
            length / 2,
            -5 * w * length**4 / (384 * e * i),
            length / 2,
        ],
        "cantilever_uniform": [
            -w * length**2 / 2,
            z,
            -w * length**4 / (8 * e * i),
            length,
        ],
        "cantilever_triangular": [
            -w * length**2 / 6,
            z,
            -w * length**4 / (30 * e * i),
            length,
        ],
        "cantilever_end_couple": [-w, z, -w * length**2 / (2 * e * i), length],
        "fixed_uniform": [
            -w * length**2 / 12,
            z,
            -w * length**4 / (384 * e * i),
            length / 2,
        ],
        "simple_triangular": [
            w * length**2 / (9 * mp.sqrt(3)),
            length / mp.sqrt(3),
            beam_at(name, [length, w, length * q_tri, e, i])[3],
            length * q_tri,
        ],
        "propped_uniform": [
            -w * length**2 / 8,
            z,
            beam_at(name, [length, w, length * q_prop, e, i])[3],
            length * q_prop,
        ],
    }[name]


def beam_variation(
    kind: tuple[str, str, int], values: list[mp.mpf], index: int
) -> Callable[[mp.mpf], mp.mpf]:
    """Bind the spec, component, and all other inputs for an independent derivative."""
    name, operation, component = kind
    function = {"react": beam_reactions, "at": beam_at, "ext": beam_extremes}[operation]

    def varied(x: mp.mpf) -> mp.mpf:
        args = values.copy()
        args[index] = x
        return function(name, args)[component]

    return varied


def point_values(name: str, operation: str, args: Sequence[mp.mpf]) -> list[mp.mpf]:
    """Independent dimensional forms for simply supported and cantilever point loads."""
    length, a, p = args[:3]
    z = mp.mpf(0)
    if operation == "react":
        return (
            [p * (length - a) / length, p * a / length, z, z]
            if name == "simple_point"
            else [p, z, -p * a, z]
        )
    if operation == "ext":
        e, i = args[3:]
        if name == "cantilever_point":
            return [-p * a, z, -p * a * a * (3 * length - a) / (6 * e * i), length]
        alpha = a / length
        beta = 1 - alpha
        q = (
            mp.sqrt(alpha * (1 + beta) / 3)
            if alpha >= beta
            else 1 - mp.sqrt(beta * (1 + alpha) / 3)
        )
        deflection = point_values(name, "at", [length, a, p, length * q, e, i])[3]
        return [p * a * (length - a) / length, a, deflection, length * q]
    x, e, i = args[3:]
    if name == "simple_point":
        common = [length, x, a]
        shear = p * influence("shear", common)
        moment = p * influence("moment", common)
        return [
            shear,
            moment,
            p * influence("slope", [*common, e, i]),
            p * influence("deflection", [*common, e, i]),
        ]
    left = x < a
    shear = p if left else z
    moment = -p * (a - x) if left else z
    slope = -p * x * (2 * a - x) / (2 * e * i) if left else -p * a * a / (2 * e * i)
    deflection = (
        -p * x * x * (3 * a - x) / (6 * e * i)
        if left
        else -p * a * a * (3 * x - a) / (6 * e * i)
    )
    return [shear, moment, slope, deflection]


def point_references() -> list[str]:
    """Generate both smooth branches and extreme gradients away from switches."""
    rows = []
    for name in ["simple_point", "cantilever_point"]:
        for x in [mp.mpf(1), mp.mpf(3)]:
            for operation, extra in [
                ("react", []),
                ("at", [x, 21, 3]),
                ("ext", [21, 3]),
            ]:
                values = list(map(mp.mpf, [4, mp.mpf("1.7"), 8, *extra]))
                deviations = [mp.mpf(j + 1) / 1000 for j in range(len(values))]
                fields = {
                    "react": ["force_a", "force_b", "moment_a", "moment_b"],
                    "at": ["shear", "moment", "slope", "deflection"],
                    "ext": ["moment", "moment_x", "deflection", "deflection_x"],
                }[operation]
                for component, field in enumerate(fields):
                    derivatives = [
                        mp.diff(
                            point_variation((name, operation, component), values, j), v
                        )
                        for j, v in enumerate(values)
                    ]
                    variance = sum(
                        (g * u) ** 2
                        for g, u in zip(derivatives, deviations, strict=True)
                    )
                    operation_name = {
                        "react": "reactions",
                        "at": "at",
                        "ext": "extremes",
                    }[operation]
                    rows.append(
                        "\t".join(
                            [
                                name + ":" + operation_name + ":" + field,
                                encode(values),
                                encode(deviations),
                                "none",
                                encode(derivatives),
                                mp.nstr(mp.sqrt(variance), 48),
                            ]
                        )
                    )
    return rows


def point_variation(
    kind: tuple[str, str, int], values: list[mp.mpf], index: int
) -> Callable[[mp.mpf], mp.mpf]:
    """Bind the point-load formula without importing Rust or its derivatives."""
    name, operation, component = kind

    def varied(x: mp.mpf) -> mp.mpf:
        args = values.copy()
        args[index] = x
        return point_values(name, operation, args)[component]

    return varied


def beam_references() -> list[str]:
    """Differentiate the checked spec forms independently of the Rust adapters."""
    rows = []
    for name in [
        "simple_uniform",
        "simple_triangular",
        "cantilever_uniform",
        "cantilever_triangular",
        "cantilever_end_couple",
        "fixed_uniform",
        "propped_uniform",
    ]:
        for length, load in [(4, 2), (7, -3), (2, 0)]:
            for operation, suffix, extra, fields in [
                (
                    "reactions",
                    "react",
                    [],
                    ["force_a", "force_b", "moment_a", "moment_b"],
                ),
                (
                    "at",
                    "at",
                    [mp.mpf(length) / 3, 21, 3],
                    ["shear", "moment", "slope", "deflection"],
                ),
                (
                    "extremes",
                    "ext",
                    [21, 3],
                    ["moment", "moment_x", "deflection", "deflection_x"],
                ),
            ]:
                values = list(map(mp.mpf, [length, load, *extra]))
                count = len(values)
                deviations = [mp.mpf(j + 1) / 1000 for j in range(count)]
                for component, field in enumerate(fields):
                    derivatives = [
                        mp.diff(
                            beam_variation((name, suffix, component), values, j),
                            values[j],
                        )
                        for j in range(count)
                    ]
                    variance = sum(
                        (g * u) ** 2
                        for g, u in zip(derivatives, deviations, strict=True)
                    )
                    rows.append(
                        "\t".join(
                            [
                                name + ":" + operation + ":" + field,
                                encode(values),
                                encode(deviations),
                                "none",
                                encode(derivatives),
                                mp.nstr(mp.sqrt(variance), 48),
                            ]
                        )
                    )
    return rows


def generate() -> None:
    """Write reproducible derivatives and propagated deviations, not hand values."""
    mp.mp.dps = 50
    lines = [
        "# Generator: tools/oracle/uncertain_reference.py v1",
        (
            f"# Python {platform.python_version()}; mpmath {mp.__version__}; "
            f"date {datetime.now(UTC).date()}; precision 50 digits"
        ),
        (
            "# Relative tolerance 1e-9 for f64 derivatives and std_dev;"
            " influence zeros: absolute 1e-45."
            " Beam gradient roundoff floor: 64 eps times max gradient."
        ),
        "# function\tvalues\tstd_devs\tcorrelation (row-major or none)\tgradient\tstd_dev",
    ]
    for name in ["reaction_a", "reaction_b", "shear", "moment", "deflection", "slope"]:
        for length, section, load in [
            (4, 1, 2),
            (4, 3, 2),
            (7, 2, 5),
            (7, 5, 2),
            (10, 3, 4),
        ]:
            raw = (
                [length, load]
                if name.startswith("reaction")
                else [length, section, load]
            )
            if name in {"deflection", "slope"}:
                raw += [21, 3]
            values = list(map(mp.mpf, raw))
            count = len(values)
            deviations = [mp.mpf(j + 1) / 1000 for j in range(count)]
            derivatives = [
                mp.diff(variation(name, values, j), values[j]) for j in range(count)
            ]
            for linked in [False, True]:
                matrix = [
                    [
                        mp.mpf(1) if i == j else mp.mpf("0.25") if linked else mp.mpf(0)
                        for j in range(count)
                    ]
                    for i in range(count)
                ]
                variance = sum(
                    derivatives[i]
                    * derivatives[j]
                    * deviations[i]
                    * deviations[j]
                    * matrix[i][j]
                    for i in range(count)
                    for j in range(count)
                )
                lines.append(
                    "\t".join(
                        [
                            "influence_" + name,
                            encode(values),
                            encode(deviations),
                            encode([x for row in matrix for x in row])
                            if linked
                            else "none",
                            encode(derivatives),
                            mp.nstr(mp.sqrt(variance), 48),
                        ]
                    )
                )
    lines.extend(beam_references())
    lines.extend(point_references())
    output = Path(__file__).resolve().parents[2] / "tests/data/uncertain_reference.tsv"
    output.write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    generate()
