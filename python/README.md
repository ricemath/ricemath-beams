# pyrmathbeams

`pyrmathbeams` calculates influence values, moving-load moments, continuous beams and beam extremes.
It is for engineers and scientists who use Python.
It uses closed-form Euler-Bernoulli beam theory and Macaulay singularity functions.
Continuous beams use Clapeyron's three-moment equation.

## Install

```sh
pip install pyrmathbeams
```

The package needs Python 3.11 or later.
A wheel has no runtime dependency.
The wheel build makes wheels for these platforms:

- Linux x86_64 and aarch64 (built on Ubuntu 24.04)
- macOS x86_64 and arm64
- Windows x86_64 (AMD64)

For a build from source, see
[the install instructions](https://github.com/ricemath/ricemath-beams/blob/main/docs/python.md#install).

See also [Install](https://github.com/ricemath/ricemath-beams/blob/main/docs/python-install.md),
[Wheels](https://github.com/ricemath/ricemath-beams/blob/main/docs/python-wheels.md) and
[Python notes](https://github.com/ricemath/ricemath-beams/blob/main/docs/python-notes.md).

## Example

This example uses a 6 m simple span with a uniform load of 10 kN/m.
The modulus `e` is in kN/m² and the second moment of area `i` is in m⁴.

```python
import pyrmathbeams as beams

beam = (beams.BeamKind.SIMPLE_UNIFORM, (6.0, 10.0))
extremes = beams.search_extremes(beam, 210e6, 8.0e-5, [])
print(f"moment {extremes.moment_value:.4g} kN·m at {extremes.moment_x:.4g} m")
print(f"deflection {extremes.deflection_value:.4g} m at {extremes.deflection_x:.4g} m")

ends = beams.continuous_span_ends([(4.0, 3.0, 0.0, 0.0), (4.0, 3.0, 0.0, 0.0)])
print(f"middle support moment {ends[0].moment_right:.4g} kN·m")
```

The example prints:

```text
moment 45 kN·m at 3 m
deflection -0.01004 m at 3 m
middle support moment -6 kN·m
```

## What you can calculate

The package has no built-in units.
Use consistent units.
Each function also has a single precision form with the suffix `_f32`.

Influence values on a simply supported span, for one unit force:

- `influence_reaction_a`: reaction at the left support.
- `influence_reaction_b`: reaction at the right support.
- `influence_shear`: shear at a section.
- `influence_moment`: bending moment at a section.

Moving axle loads on a simple span:

- `moving_max_moment_at`: largest moment at a given section.
- `moving_max_moment`: largest moment anywhere on the span.

Continuous beams on simple supports, with a uniform load and one point force in each span:

- `continuous_span_ends`: end moments and shears of each span.
- `continuous_at`: shear, moment, slope and deflection at a position in one span.

Extremes of one beam:

- `search_extremes`: largest moment and deflection, with their positions, by a bounded search.

`BeamKind` names the 17 beam kinds for `search_extremes`.
`SpanLoad` holds the `length`, `w`, `p` and `a` values of one span.
The result types are `Extremes`, `MovingMoment`, `Reactions`, `Response` and `SpanEnds`.

Positive forces act downward.
Positive applied couples act clockwise.
Positive bending moment sags.
Positive deflection is upward.

## Errors and number types

The arguments are Python floats, integers and sequences.
A function copies its arguments.
The standard functions use double precision (f64).
The `_f32` functions take and give single precision values.

| Exception | Base classes | Cause |
|---|---|---|
| `BeamsError` | `Exception` | Base class of every error of the calculation library. |
| `InvalidInputError` | `BeamsError`, `ValueError` | An input is not permitted. |
| `LengthMismatchError` | `BeamsError`, `ValueError` | The spacing count is not the axle count minus one. |
| `NullPointerError` | `BeamsError`, `ValueError` | The C library got a null pointer. |
| `NoValueError` | `BeamsError`, `ArithmeticError` | A calculated result is not finite. |
| `PanicError` | `BeamsError` | The calculation library had an internal failure. |
| `UnknownError` | `BeamsError` | The error status is not known. |
| `LibraryNotFoundError` | `OSError` | The C library did not load. |

An input is not permitted when it is not finite, or a length, `e` or `i` is not positive.
A position outside the beam is not permitted.
Empty axle or span sequences, negative axle loads, nonpositive spacings and an invalid span index are also errors.

A `BeamsError` has the fields `status`, `kind`, `kind_name`, `name`, `reason` and `position`.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-beams/blob/main/docs/validation-report.json)
records 27 fixture groups of the Rust core.
They have 5,489 f64 rows and 5,374 f32 rows, with 396 expected-error rows for each type.
The report compares closed forms with mpmath at 80 digits.
The largest reported error is 1.135 for f64 and 1.123 for f32, in eps × scale units.
These values are measured on the fixtures.
They are not global bounds.

## Rust core

The package calls the Rust crate [ricemath-beams](https://crates.io/crates/ricemath-beams).
The numbers are the numbers of the Rust core.

## Licence

`MIT OR Apache-2.0`
