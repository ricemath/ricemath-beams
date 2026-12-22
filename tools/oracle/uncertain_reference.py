"""Independent 50-digit uncertainty reference from spec/influence_*.yaml.

The deflection/slope formulas use the textbook Green function, rather than the
Rust product form. No Rust derivative implementation is imported or inspected.
Run from the repository root with python3 tools/oracle/uncertain_reference.py.
"""

import platform
from collections.abc import Callable, Sequence
from datetime import UTC, datetime
from pathlib import Path

import formulas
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
                function = getattr(formulas, name + "_" + suffix)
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
                            function: Callable = function,
                            component: int = component,
                        ) -> mp.mpf:
                            args = values.copy()
                            args[j] = x
                            return function(formulas.MP, args)[component]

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
