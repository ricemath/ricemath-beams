# Copyright (c) 2026 Kevin J. Rice
"""Given measured inputs, preserve correlations through ordinary public calls."""

import math
import struct
import sys
from itertools import starmap
from pathlib import Path
from typing import TYPE_CHECKING, assert_type, cast

if TYPE_CHECKING:
    from typing import Any

import pyrmathbeams as beams
import pytest
from pyrmathbeams import _uncertain


class Measured:
    """Small affine test number; coefficients refer to shared independent sources."""

    def __init__(self, nominal: float, std_dev: float = 0, terms: dict | None = None) -> None:
        """Keep source identity across subsequent arithmetic."""
        self.nominal = nominal
        self.terms = {id(self): std_dev} if terms is None else terms

    @property
    def std_dev(self) -> float:
        """Return the norm of the independent source coefficients."""
        return math.hypot(*self.terms.values())

    def covariance(self, other: "Measured") -> float:
        """Return covariance from shared source coefficients."""
        return sum(v * other.terms.get(k, 0) for k, v in self.terms.items())

    def __add__(self, other: "Measured | float") -> "Measured":
        """Add affine coefficients without discarding source identities."""
        if not isinstance(other, Measured):
            other = Measured(other)
        keys = self.terms.keys() | other.terms.keys()
        return Measured(
            self.nominal + other.nominal,
            terms={k: self.terms.get(k, 0) + other.terms.get(k, 0) for k in keys},
        )

    __radd__ = __add__

    def __sub__(self, other: "Measured | float") -> "Measured":
        """Subtract another affine number."""
        return self + (-1 * other)

    def __mul__(self, other: float) -> "Measured":
        """Scale all source coefficients."""
        return Measured(self.nominal * other, terms={k: v * other for k, v in self.terms.items()})

    __rmul__ = __mul__


def test_shared_input() -> None:
    """Given one source in two calls, subtraction uses the combined derivative."""
    x = Measured(2, 0.01)
    a = assert_type(beams.influence_reaction_a(4, x), Measured)
    b = assert_type(beams.influence_reaction_b(4, x), Measured)
    assert a.nominal == beams.influence_reaction_a(4, 2)
    assert (a - b).std_dev == pytest.approx(0.005)
    assert (a - a).std_dev == 0
    assert "pyrmathuncertain" not in sys.modules


def test_limits_errors_and_jump() -> None:
    """Given a limit, corner or jump, expose C diagnostics with names."""
    with pytest.warns(beams.NearLimitWarning, match="load_x"):
        beams.influence_reaction_a(4, Measured(0.001, 0.01))
    with pytest.warns(beams.NearLimitWarning):
        beams.influence_moment(4, 2, Measured(2, 0.01))
    with pytest.raises(beams.BeamsError, match="load_x"):
        beams.influence_reaction_a(4, Measured(-1, 0.01))
    with pytest.raises(beams.BeamsError):
        beams.influence_shear(4, 2, Measured(2, 0.01))
    with pytest.raises(TypeError, match="uncertain"):
        beams.moving_max_moment(4, [cast("float", Measured(2, 0.01))], [])


def test_reference() -> None:
    """Given oracle rows, propagated derivatives and deviations match the reference."""
    path = Path(__file__).resolve().parents[2] / "tests/data/uncertain_reference.tsv"
    for row in path.read_text().splitlines():
        if row.startswith("#"):
            continue
        name, values, deviations, corr, gradient, expected = row.split("\t")
        if not name.startswith("influence") or not hasattr(beams, name):
            continue
        v = list(map(float, values.split(",")))
        u = list(map(float, deviations.split(",")))
        inputs = list(starmap(Measured, zip(v, u, strict=True)))
        if corr != "none":
            matrix = list(map(float, corr.split(",")))
            n = len(v)
            factor = [[0.0] * n for _ in range(n)]
            for i in range(n):
                for j in range(i + 1):
                    residual = matrix[i * n + j] - sum(
                        factor[i][k] * factor[j][k] for k in range(j)
                    )
                    factor[i][j] = (
                        math.sqrt(max(0, residual)) if i == j else residual / factor[j][j]
                    )
            inputs = [
                Measured(v[i], terms={j: factor[i][j] * u[i] for j in range(n)}) for i in range(n)
            ]
        result = getattr(beams, name)(*inputs)
        assert result.std_dev == pytest.approx(float(expected), rel=1e-9, abs=1e-45)
        for x, g in zip(inputs, map(float, gradient.split(",")), strict=True):
            # Recover derivatives with an independent perturbation source.
            fresh = list(starmap(Measured, zip(v, u, strict=True)))
            index = inputs.index(x)
            y = getattr(beams, name)(*fresh)
            assert y.terms[id(fresh[index])] / u[index] == pytest.approx(g, rel=1e-9, abs=1e-45)


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_exact_and_search_bits(suffix: str) -> None:
    """Given exact measured inputs, scalar and record nominal bits match plain calls."""
    for name, args in (
        ("influence_reaction_a", [4.1, 1.3]),
        ("influence_reaction_b", [4.1, 1.3]),
        ("influence_moment", [4.1, 1.3, 2.7]),
        ("influence_shear", [4.1, 1.3, 2.7]),
    ):
        function = getattr(beams, name + suffix)
        plain = function(*args)
        uncertain = function(*(Measured(x) for x in args))
        assert struct.pack("d", uncertain.nominal) == struct.pack("d", plain)
        assert uncertain.std_dev == 0
    function = getattr(beams, "search_extremes" + suffix)
    for kind, values in ((0, [4.1, 1.3, 8]), (1, [4.1, 8]), (7, [4.1, 8])):
        plain = function((kind, values), 2, 3, [])
        uncertain = function((kind, [Measured(x) for x in values]), 2, 3, [])
        for name, value in vars(plain).items():
            assert struct.pack("d", getattr(uncertain, name).nominal) == struct.pack("d", value)
            assert getattr(uncertain, name).std_dev == 0


@pytest.mark.parametrize("bad", [-1.0, math.inf, -math.inf, math.nan])
def test_invalid_deviation(bad: float) -> None:
    """Given a negative or nonfinite deviation, C reports std_dev by name."""

    class InvalidMeasured(Measured):
        """Expose an invalid deviation without normalizing it in the test number."""

        @property
        def std_dev(self) -> float:
            """Return the invalid deviation to test the public boundary."""
            return bad

    with pytest.raises(beams.InvalidInputError, match="std_dev"):
        beams.influence_reaction_a(4, InvalidMeasured(2))


def test_numeric_path_never_inspects_uncertainty() -> None:
    """Given numeric arguments, no uncertainty attribute is read on the ordinary path."""

    class Plain(float):
        """A number whose optional attributes must never be inspected."""

        @property
        def nominal(self) -> float:
            """Fail if ordinary numeric conversion inspects this attribute."""
            pytest.fail("plain numeric call read nominal")

    assert beams.influence_reaction_a(Plain(4), Plain(2)) == 0.5


def test_partial_unavailable_record() -> None:
    """Given a point-load seam, preserve the available fields and display the jump reason."""
    with pytest.warns(beams.NearLimitWarning):
        result = _uncertain.propagate(
            "at",
            [4, Measured(2, 0.01), 8, 2.001, 2, 3],
            ["span", "a", "p", "x", "e", "i"],
            beam=(0, None),
        )
    result = cast("Any", result)
    assert result.shear is None
    assert "jump" in result.unavailable["shear"]
    assert isinstance(result.moment, Measured)
    assert "unavailable" in repr(result)


def test_scalar_overload_types() -> None:
    """Given each mixed argument position, preserve the caller type and plain float type."""
    span, section, load_x = Measured(4), Measured(1), Measured(2)
    assert_type(beams.influence_reaction_a(4, 2), float)
    assert_type(beams.influence_reaction_a(span, 2), Measured)
    assert_type(beams.influence_reaction_a(4, load_x), Measured)
    assert_type(beams.influence_reaction_b(span, load_x), Measured)
    assert_type(beams.influence_shear(span, 1, 2), Measured)
    assert_type(beams.influence_shear(4, section, 2), Measured)
    assert_type(beams.influence_shear(4, 1, load_x), Measured)
    assert_type(beams.influence_moment(span, section, load_x), Measured)
    assert_type(beams.influence_moment(4, section, 2), Measured)
    assert_type(beams.influence_moment(4, 1, load_x), Measured)
    assert_type(beams.influence_reaction_a_f32(4, 2), float)
    assert_type(beams.influence_reaction_a_f32(span, 2), Measured)
    assert_type(beams.influence_reaction_a_f32(4, load_x), Measured)
    assert_type(beams.influence_reaction_b_f32(span, load_x), Measured)
    assert_type(beams.influence_shear_f32(span, 1, 2), Measured)
    assert_type(beams.influence_shear_f32(4, section, 2), Measured)
    assert_type(beams.influence_shear_f32(4, 1, load_x), Measured)
    assert_type(beams.influence_moment_f32(span, section, load_x), Measured)
    assert_type(beams.influence_moment_f32(4, section, 2), Measured)
    assert_type(beams.influence_moment_f32(4, 1, load_x), Measured)
    assert_type(beams.search_extremes((0, [4.0, 2.0, 8.0]), 2, 3, []), beams.Extremes)
    if TYPE_CHECKING:
        assert_type(
            beams.search_extremes((0, [span, section, load_x]), 2, 3, []),
            beams.Extremes | beams.UncertainExtremes[Measured],
        )
    assert_type(beams.search_extremes_f32((0, [4.0, 2.0, 8.0]), 2, 3, []), beams.Extremes)
    if TYPE_CHECKING:
        assert_type(
            beams.search_extremes_f32((0, [span, section, load_x]), 2, 3, []),
            beams.Extremes | beams.UncertainExtremes[Measured],
        )


@pytest.mark.parametrize(
    ("name", "arguments"),
    [
        ("continuous_span_ends", ([beams.SpanLoad(cast("float", Measured(4)), 1, 2, 1)],)),
        (
            "stiffness_solve",
            ([beams.StiffnessSpan(cast("float", Measured(4)), 2, 3, [])], [1, 1]),
        ),
    ],
)
def test_uncertain_array_records_have_clear_error(name: str, arguments: tuple) -> None:
    """Given measured fields in batch records, reject them with the scalar-only explanation."""
    with pytest.raises(TypeError, match="arrays require plain numbers"):
        getattr(beams, name)(*arguments)
