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


def beam_values(name: str, operation: str, args: Sequence[mp.mpf]) -> list[mp.mpf]:
    """Textbook dimensional forms of the seven smooth cases named by spec/*.yaml."""
    l, w = args[:2]
    zero = mp.mpf(0)
    if operation == "react":
        if name == "simple_uniform":
            return [w * l / 2, w * l / 2, zero, zero]
        if name == "simple_triangular":
            return [w * l / 6, w * l / 3, zero, zero]
        if name == "cantilever_uniform":
            return [w * l, zero, -w * l * l / 2, zero]
        if name == "cantilever_triangular":
            return [w * l / 2, zero, -w * l * l / 6, zero]
        if name == "cantilever_end_couple":
            return [zero, zero, -w, zero]
        if name == "fixed_uniform":
            return [w * l / 2, w * l / 2, -w * l * l / 12, -w * l * l / 12]
        return [5 * w * l / 8, 3 * w * l / 8, -w * l * l / 8, zero]
    if operation == "ext":
        e, i = args[2:]
        if name == "simple_uniform":
            return [w * l**2 / 8, l / 2, -5 * w * l**4 / (384 * e * i), l / 2]
        if name == "cantilever_uniform":
            return [-w * l**2 / 2, zero, -w * l**4 / (8 * e * i), l]
        if name == "cantilever_triangular":
            return [-w * l**2 / 6, zero, -w * l**4 / (30 * e * i), l]
        if name == "cantilever_end_couple":
            return [-w, zero, -w * l**2 / (2 * e * i), l]
        if name == "fixed_uniform":
            return [-w * l**2 / 12, zero, -w * l**4 / (384 * e * i), l / 2]
        if name == "simple_triangular":
            q = mp.sqrt(1 - mp.sqrt(mp.mpf(8) / 15))
            moment, moment_x = w * l**2 / (9 * mp.sqrt(3)), l / mp.sqrt(3)
        else:
            q = (15 - mp.sqrt(33)) / 16
            moment, moment_x = -w * l**2 / 8, zero
        deflection = beam_values(name, "at", [l, w, l * q, e, i])[3]
        return [moment, moment_x, deflection, l * q]
    x, e, i = args[2:]
    ei = e * i
    if name == "simple_uniform":
        return [
            w * (l / 2 - x),
            w * x * (l - x) / 2,
            -w * (l**3 - 6 * l * x * x + 4 * x**3) / (24 * ei),
            -w * x * (l**3 - 2 * l * x * x + x**3) / (24 * ei),
        ]
    if name == "simple_triangular":
        return [
            w * (l * l - 3 * x * x) / (6 * l),
            w * x * (l * l - x * x) / (6 * l),
            -w * (7 * l**4 - 30 * l * l * x * x + 15 * x**4) / (360 * l * ei),
            -w * x * (l * l - x * x) * (7 * l * l - 3 * x * x) / (360 * l * ei),
        ]
    if name == "cantilever_uniform":
        return [
            w * (l - x),
            -w * (l - x) ** 2 / 2,
            -w * x * (3 * l * l - 3 * l * x + x * x) / (6 * ei),
            -w * x * x * (6 * l * l - 4 * l * x + x * x) / (24 * ei),
        ]
    if name == "cantilever_triangular":
        return [
            w * (l - x) ** 2 / (2 * l),
            -w * (l - x) ** 3 / (6 * l),
            -w * (l**4 - (l - x) ** 4) / (24 * l * ei),
            -w
            * x
            * x
            * (10 * l**3 - 10 * l * l * x + 5 * l * x * x - x**3)
            / (120 * l * ei),
        ]
    if name == "cantilever_end_couple":
        return [zero, -w, -w * x / ei, -w * x * x / (2 * ei)]
    if name == "fixed_uniform":
        return [
            w * (l / 2 - x),
            -w * (l * l - 6 * l * x + 6 * x * x) / 12,
            -w * x * (l - x) * (l - 2 * x) / (12 * ei),
            -w * x * x * (l - x) ** 2 / (24 * ei),
        ]
    return [
        w * (5 * l / 8 - x),
        w * (l - x) * (4 * x - l) / 8,
        -w * x * (6 * l * l - 15 * l * x + 8 * x * x) / (48 * ei),
        -w * x * x * (l - x) * (3 * l - 2 * x) / (48 * ei),
    ]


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
                    derivatives = []
                    for j in range(count):

                        def varied(
                            x: mp.mpf,
                            j: int = j,
                            values: list[mp.mpf] = values,
                            name: str = name,
                            suffix: str = suffix,
                            component: int = component,
                        ) -> mp.mpf:
                            args = values.copy()
                            args[j] = x
                            return beam_values(name, suffix, args)[component]

                        derivatives.append(mp.diff(varied, values[j]))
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
            " absolute 1e-45 only for exact zeros."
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
    output = Path(__file__).resolve().parents[2] / "tests/data/uncertain_reference.tsv"
    output.write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    generate()
