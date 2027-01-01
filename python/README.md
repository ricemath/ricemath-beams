# pyrmathbeams

**Languages:** [Rust](https://github.com/ricemath/ricemath-beams/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-beams/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-beams/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-beams/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-beams/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-beams/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-beams/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-beams/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-beams/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-beams/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-beams/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-beams/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-beams/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-beams/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-beams/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-beams/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-beams/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-beams/blob/main/cobol/README.md)

A beam is a long, stiff bar that carries weight, like a joist under a floor or a shelf on a wall. When a weight sits on a beam, the beam bends a little. This library tells you how much it bends and how hard the beam and its supports work. You give it the length of the beam, how it is held and what weight it carries. It gives back numbers that you can check against a limit. Engineers, builders, students and design programs use it. For example, give it a 4 metre beam on two supports with a weight of 10 kilonewtons in the middle (a kilonewton is a force of about 100 kilograms of weight). It answers that each support carries 5 kilonewtons.

`pyrmathbeams` is the Python package of this library. You need no knowledge of Rust to use it.

## Install

```sh
pip install pyrmathbeams
```

- The package needs Python 3.11 or later.
- A wheel (a ready-to-install file) has no other package to install.
- The machine kinds below are part of release 0.2.0, not of 0.1.2.

| Machine kind | Package |
| --- | --- |
| manylinux x86_64, aarch64, i686, armv7, s390x, riscv64 and ppc64le | wheel |
| musllinux x86_64 and aarch64 | wheel |
| macOS x86_64 and arm64 | wheel |
| Windows x86_64 and arm64 | wheel |

| Platform | Package | State |
| --- | --- | --- |
| The machine kinds above | wheel for Python 3.11 and later | release 0.2.0 |
| Any (source) | source package (`.tar.gz`), built with Rust and maturin | release 0.2.0 |
| Free-threaded Python 3.14t | wheel on Linux x86_64, macOS arm64, Windows x86_64 | release 0.2.0 |
| Pyodide 314 (Python 3.14) | wheel, `pyemscripten_2026_0_wasm32` | built by the release workflow, see [Python notes](https://github.com/ricemath/ricemath-beams/blob/main/docs/python-notes.md) |

- Pyodide (Python in the browser, JupyterLite): install the wheel with micropip, then use it as usual.

```python
# not run: it needs a browser with Pyodide
import micropip

await micropip.install("pyrmathbeams")
import pyrmathbeams as beams

print(beams.__name__)
```

- For a build from source, see [the install guide](https://github.com/ricemath/ricemath-beams/blob/main/docs/python.md#install).
- More help: [Install](https://github.com/ricemath/ricemath-beams/blob/main/docs/python-install.md), [Wheels](https://github.com/ricemath/ricemath-beams/blob/main/docs/python-wheels.md) and [Python notes](https://github.com/ricemath/ricemath-beams/blob/main/docs/python-notes.md).

Import the package like this:

```python
import pyrmathbeams as beams
```

## Quick start

This program uses a 6 m simple span with an even load of 10 kN/m. The modulus `e` is in kN/m² and the second moment of area `i` is in m⁴. It then reads the moment at the middle support of a beam with two equal spans.

```python
import pyrmathbeams as beams

beam = (beams.BeamKind.SIMPLE_UNIFORM, (6.0, 10.0))
extremes = beams.search_extremes(beam, 210e6, 8.0e-5, [])
print(f"moment {extremes.moment_value:.4g} kN·m at {extremes.moment_x:.4g} m")
print(f"deflection {extremes.deflection_value:.4g} m at {extremes.deflection_x:.4g} m")

ends = beams.continuous_span_ends([(4.0, 3.0, 0.0, 0.0), (4.0, 3.0, 0.0, 0.0)])
print(f"middle support moment {ends[0].moment_right:.4g} kN·m")
```

It prints:

```text
moment 45 kN·m at 3 m
deflection -0.01004 m at 3 m
middle support moment -6 kN·m
```

This program shows an error. The position `12.0` is outside the span of 10 m.

```python
import pyrmathbeams as beams

try:
    beams.influence_reaction_a(10.0, 12.0)
except beams.InvalidInputError as error:
    print("error:", error)
```

It prints:

```text
error: invalid_input: load_x: must be finite and inside the beam
```

Try it in a notebook: [first steps notebook](https://colab.research.google.com/github/ricemath/ricemath-beams/blob/main/notebooks/first_steps.ipynb)

## Functions

The package has no units. Use one set of units for all inputs. Positive forces act downward. Positive applied couples act clockwise. A positive bending moment sags. A positive deflection is upward.

- [`influence_reaction_a`](#influence_reaction_a): Answers: how much of a moving weight does the left support carry?
- [`influence_reaction_b`](#influence_reaction_b): Answers: how much of a moving weight does the right support carry?
- [`influence_shear`](#influence_shear): Answers: how much shear (the sideways cutting force) does a moving weight cause at one chosen section of the beam?
- [`influence_moment`](#influence_moment): Answers: how much bending moment does a moving weight cause at one chosen section of the beam?
- [`moving_max_moment_at`](#moving_max_moment_at): Answers: what is the largest bending moment at one chosen section when a train of wheel loads drives over a beam?
- [`moving_max_moment`](#moving_max_moment): Answers: what is the largest bending moment anywhere in the beam when a train of wheel loads drives over it, and where is it?
- [`continuous_span_ends`](#continuous_span_ends): Answers: what bending moments and shear forces act at the supports of a beam that lies over three or more supports?
- [`continuous_at`](#continuous_at): Answers: what are shear, moment, slope and deflection at one place of a beam over several supports?
- [`influence_deflection`](#influence_deflection): Answers: how far does the beam bend at one chosen section when a moving weight stands at a given place?
- [`influence_slope`](#influence_slope): Answers: how much is the beam tilted at one chosen section when a moving weight stands at a given place?
- [`continuous_extremes`](#continuous_extremes): Answers: where are the largest bending moment and the largest deflection in each span of a beam over several supports?
- [`search_extremes`](#search_extremes): Answers: where is the bending moment largest, and where does the beam bend most?
- [`stiffness_solve`](#stiffness_solve): Answers: what are the forces, moments, deflections and slopes at the ends of each span of a beam over several supports, with different stiffness and loads in each span?
- [`beam_check`](#beam_check): Answers: what do the supports carry, how large is the shear, where and how large are the moment and the deflection, and how large is the bending stress? One call gives one record, so you do not select and join small functions..
- [`stiffness_at`](#stiffness_at): Answers: what are shear, moment, slope and deflection at one place of such a beam?

Each function also has a single precision form with the suffix `_f32`.

### `influence_reaction_a`

- **In plain words:** Answers: how much of a moving weight does the left support carry? You get a number for each place of the weight. Multiply it by the weight.

- **Call:** `influence_reaction_a(span: float, load_x: float) -> float`. The single precision form is `influence_reaction_a_f32`, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `span` | `float` | length | Length of the simple span. | Above 0, finite. |
| `load_x` | `float` | length | Where the unit force is, from the left support. | From 0 up to `span`. |

- **Result:** `float`, no unit: the part of one unit force. 1 means that the left support carries all of it.
- **Errors:**
  - `InvalidInputError` (a `ValueError`): `span` is 0 or less or not finite, or a position is outside the span or not finite. Correct the value.
- **Example:**

```python
import pyrmathbeams as beams

print(beams.influence_reaction_a(10.0, 4.0))
```

It prints:

```text
0.6
```

- **Method:** The statics of a simple span: the two supports share the force by the distance to the force.

### `influence_reaction_b`

- **In plain words:** Answers: how much of a moving weight does the right support carry? You get a number for each place of the weight. Multiply it by the weight.

- **Call:** `influence_reaction_b(span: float, load_x: float) -> float`. The single precision form is `influence_reaction_b_f32`, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `span` | `float` | length | Length of the simple span. | Above 0, finite. |
| `load_x` | `float` | length | Where the unit force is, from the left support (not from the right one). | From 0 up to `span`. |

- **Result:** `float`, no unit: the part of one unit force.
- **Errors:**
  - `InvalidInputError` (a `ValueError`): `span` is 0 or less or not finite, or a position is outside the span or not finite. Correct the value.
- **Example:**

```python
import pyrmathbeams as beams

print(beams.influence_reaction_b(10.0, 4.0))
```

It prints:

```text
0.4
```

- **Method:** The statics of a simple span: the two supports share the force by the distance to the force.

### `influence_shear`

- **In plain words:** Answers: how much shear (the sideways cutting force) does a moving weight cause at one chosen section of the beam? Multiply the result by the weight.

- **Call:** `influence_shear(span: float, section: float, load_x: float) -> float`. The single precision form is `influence_shear_f32`, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `span` | `float` | length | Length of the simple span. | Above 0, finite. |
| `section` | `float` | length | The place that you look at, from the left support. | From 0 up to `span`. |
| `load_x` | `float` | length | Where the unit force is, from the left support. | From 0 up to `span`. |

- **Result:** `float`, no unit: the shear at the section for one unit force.
- **Errors:**
  - `InvalidInputError` (a `ValueError`): `span` is 0 or less or not finite, or a position is outside the span or not finite. Correct the value.
- **Example:**

```python
import pyrmathbeams as beams

print(beams.influence_shear(10.0, 5.0, 2.0))
print(beams.influence_shear(10.0, 5.0, 8.0))
```

It prints:

```text
-0.2
0.2
```

- **Method:** The statics of a simple span: the shear is the left support force, less the unit force when it is left of the section.

### `influence_moment`

- **In plain words:** Answers: how much bending moment does a moving weight cause at one chosen section of the beam? Multiply the result by the weight.

- **Call:** `influence_moment(span: float, section: float, load_x: float) -> float`. The single precision form is `influence_moment_f32`, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `span` | `float` | length | Length of the simple span. | Above 0, finite. |
| `section` | `float` | length | The place that you look at, from the left support. | From 0 up to `span`. |
| `load_x` | `float` | length | Where the unit force is, from the left support. | From 0 up to `span`. |

- **Result:** `float`, in length units: the bending moment at the section for one unit force.
- **Errors:**
  - `InvalidInputError` (a `ValueError`): `span` is 0 or less or not finite, or a position is outside the span or not finite. Correct the value.
- **Example:**

```python
import pyrmathbeams as beams

print(beams.influence_moment(10.0, 5.0, 5.0))
```

It prints:

```text
2.5
```

- **Method:** The statics of a simple span: the moment is the moment of the forces on one side of the section.

### `moving_max_moment_at`

- **In plain words:** Answers: what is the largest bending moment at one chosen section when a train of wheel loads drives over a beam? Use it to check one place of a bridge.

- **Call:** `moving_max_moment_at(span: float, section: float, axles: Sequence[float], spacings: Sequence[float]) -> MovingMoment`. The single precision form is `moving_max_moment_at_f32`, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `span` | `float` | length | Length of the simple span. | Above 0, finite. |
| `section` | `float` | length | The place that you look at, from the left support. | From 0 up to `span`. |
| `axles` | sequence of `float` | force | The forces of the axles, front axle first. | At least one axle. Each is 0 or more, finite. |
| `spacings` | sequence of `float` | length | The distances between neighbouring axles. They are not positions. | One fewer than the axles. Each is above 0, finite. |

- **Result:** `MovingMoment`. Its fields are `value` (the largest moment, force times length), `section` (the place, length) and `front` (the position of the first axle, length).
- **Errors:**
  - `InvalidInputError` (a `ValueError`): an input is not valid, or `axles` is empty. Correct the value.
  - `LengthMismatchError` (a `ValueError`): `spacings` has not one item fewer than `axles`. Give one spacing for each pair of neighbouring axles.
  - `NoValueError` (an `ArithmeticError`): a result is not finite. Use smaller or more reasonable numbers.
- **Example:**

```python
import pyrmathbeams as beams

m = beams.moving_max_moment_at(12.0, 6.0, [100.0, 100.0], [3.0])
print(m)
```

It prints:

```text
MovingMoment(value=450.0, section=6.0, front=6.0)
```

- **Method:** It tries the train at the places where an axle is at the section or at a support, and keeps the largest moment.

### `moving_max_moment`

- **In plain words:** Answers: what is the largest bending moment anywhere in the beam when a train of wheel loads drives over it, and where is it? The answer is not always at the middle.

- **Call:** `moving_max_moment(span: float, axles: Sequence[float], spacings: Sequence[float]) -> MovingMoment`. The single precision form is `moving_max_moment_f32`, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `span` | `float` | length | Length of the simple span. | Above 0, finite. |
| `axles` | sequence of `float` | force | The forces of the axles, front axle first. | At least one axle. Each is 0 or more, finite. |
| `spacings` | sequence of `float` | length | The distances between neighbouring axles. They are not positions. | One fewer than the axles. Each is above 0, finite. |

- **Result:** `MovingMoment`: `value` (the largest moment), `section` (where it is) and `front` (the position of the first axle).
- **Errors:**
  - `InvalidInputError` (a `ValueError`): an input is not valid, or `axles` is empty. Correct the value.
  - `LengthMismatchError` (a `ValueError`): `spacings` has not one item fewer than `axles`. Give one spacing for each pair of neighbouring axles.
  - `NoValueError` (an `ArithmeticError`): a result is not finite. Use smaller or more reasonable numbers.
- **Example:**

```python
import pyrmathbeams as beams

m = beams.moving_max_moment(12.0, [100.0, 100.0], [3.0])
print(m)
```

It prints:

```text
MovingMoment(value=459.375, section=6.75, front=6.75)
```

- **Method:** It searches the places of the train that can give the largest moment and keeps the largest one.

### `continuous_span_ends`

- **In plain words:** Answers: what bending moments and shear forces act at the supports of a beam that lies over three or more supports? Use it for a floor beam that rests on several walls.

- **Call:** `continuous_span_ends(spans: Sequence[SpanLoad | Sequence[float]]) -> tuple[SpanEnds, ...]`. The single precision form is `continuous_span_ends_f32`, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `spans` | sequence of `SpanLoad` or of 4-item sequences | see meaning | One item for each span: `length`, `w` (even load for each unit of length, positive down), `p` (one point force, positive down, 0 for none) and `a` (where `p` acts, from the left support of that span). The outer two supports are simple. | At least one span. `length` above 0. `a` from 0 up to `length`. All finite. |

- **Result:** A `tuple` with one `SpanEnds` for each span. A `SpanEnds` has the fields `moment_left` and `moment_right` (the bending moments at the left and right ends of the span) and `shear_left` and `shear_right` (the shear forces at those ends). A `SpanLoad` has the fields `length`, `w`, `p` and `a`. You can give a plain 4-item sequence instead.
- **Errors:**
  - `InvalidInputError` (a `ValueError`): the list is empty, a length is 0 or less, a number is not finite, or `a` is outside its span. Correct the value.
  - `NoValueError` (an `ArithmeticError`): a result is not finite. Use smaller or more reasonable numbers.
- **Example:**

```python
import pyrmathbeams as beams

ends = beams.continuous_span_ends([(4.0, 3.0, 0.0, 0.0), (4.0, 3.0, 0.0, 0.0)])
for end in ends:
    print(end)
```

It prints:

```text
SpanEnds(moment_left=0.0, moment_right=-6.0, shear_left=4.5, shear_right=-7.5)
SpanEnds(moment_left=-6.0, moment_right=0.0, shear_left=7.5, shear_right=-4.5)
```

- **Method:** The three-moment equation: a set of equations that links the moments at neighbouring supports. Use the double precision form for long spans: the `_f32` form can overflow.

### `continuous_at`

- **In plain words:** Answers: what are shear, moment, slope and deflection at one place of a beam over several supports?

- **Call:** `continuous_at(spans: Sequence[SpanLoad | Sequence[float]], span: int, x: float, e: float, i: float) -> Response`. The single precision form is `continuous_at_f32`, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `spans` | sequence of `SpanLoad` or of 4-item sequences | see meaning | The spans, as for `continuous_span_ends`. | As for `continuous_span_ends`. |
| `span` | `int` | none | The number of the span, counted from 0. | Below the number of spans. |
| `x` | `float` | length | The place, from the left support of that span. | From 0 up to the length of that span. |
| `e` | `float` | force per area | Modulus of elasticity: how stiff the material is. | Above 0, finite. |
| `i` | `float` | length to the fourth power | Second moment of area: how stiff the shape of the cross section is. | Above 0, finite. |

- **Result:** `Response`: `shear` (force), `moment` (force times length), `slope` (radians) and `deflection` (length; negative when the beam bends down).
- **Errors:**
  - `InvalidInputError` (a `ValueError`): the spans are not valid (as for `continuous_span_ends`), `span` is not below the number of spans, `x` is outside the span, or `e` or `i` is not above 0 or not finite. Correct the value.
  - `NoValueError` (an `ArithmeticError`): a result is not finite. Use smaller or more reasonable numbers.
- **Example:**

```python
import pyrmathbeams as beams

r = beams.continuous_at([(4.0, 3.0, 0.0, 0.0), (4.0, 3.0, 0.0, 0.0)], 0, 2.0, 210e6, 8.0e-5)
print(r)
```

It prints:

```text
Response(shear=-1.5, moment=3.0, slope=5.952380952380951e-05, deflection=-0.0002380952380952381)
```

- **Method:** It solves the three-moment equation for all spans, then adds the effect of the loads on the chosen span.

### `influence_deflection`

- **In plain words:** Answers: how far does the beam bend at one chosen section when a moving weight stands at a given place? Multiply the result by the weight.

- **Call:** `influence_deflection(span: float, section: float, load_x: float, e: float, i: float) -> float`. The single precision form is `influence_deflection_f32`, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `span` | `float` | length | Length of the simple span. | Above 0, finite. |
| `section` | `float` | length | The place that you look at, from the left support. | From 0 up to `span`. |
| `load_x` | `float` | length | Where the unit force is, from the left support. | From 0 up to `span`. |
| `e` | `float` | force / length² | Modulus of elasticity. | Above 0, finite. |
| `i` | `float` | length⁴ | Second moment of area. | Above 0, finite. |

- **Result:** `float`, in length per force: the deflection at the section for one unit force (down is negative).
- **Errors:**
  - `InvalidInputError` (a `ValueError`): `span`, `e` or `i` is 0 or less or not finite, or a position is outside the span or not finite. Correct the value.
  - `NoValueError` (an `ArithmeticError`): a result is not finite. Use smaller or more reasonable numbers.
- **Example:**

```python
import pyrmathbeams as beams

print(beams.influence_deflection(10.0, 5.0, 5.0, 1.0, 1.0))
```

It prints:

```text
-20.833333333333332
```

- **Method:** The point-load equations of the simple span (Maxwell's reciprocity gives the same value when `section` and `load_x` swap). A measured number (an object with `nominal` and `std_dev`) in any argument gives a result with uncertainty, as for the other influence functions.

### `influence_slope`

- **In plain words:** Answers: how much is the beam tilted at one chosen section when a moving weight stands at a given place? Multiply the result by the weight.

- **Call:** `influence_slope(span: float, section: float, load_x: float, e: float, i: float) -> float`. The single precision form is `influence_slope_f32`, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `span` | `float` | length | Length of the simple span. | Above 0, finite. |
| `section` | `float` | length | The place that you look at, from the left support. | From 0 up to `span`. |
| `load_x` | `float` | length | Where the unit force is, from the left support. | From 0 up to `span`. |
| `e` | `float` | force / length² | Modulus of elasticity. | Above 0, finite. |
| `i` | `float` | length⁴ | Second moment of area. | Above 0, finite. |

- **Result:** `float`, in 1 per force: the slope at the section for one unit force.
- **Errors:**
  - `InvalidInputError` (a `ValueError`): `span`, `e` or `i` is 0 or less or not finite, or a position is outside the span or not finite. Correct the value.
  - `NoValueError` (an `ArithmeticError`): a result is not finite. Use smaller or more reasonable numbers.
- **Example:**

```python
import pyrmathbeams as beams

print(beams.influence_slope(10.0, 0.0, 5.0, 1.0, 1.0))
```

It prints:

```text
-6.25
```

- **Method:** The point-load equations of the simple span. A measured number (an object with `nominal` and `std_dev`) in any argument gives a result with uncertainty, as for the other influence functions.

### `continuous_extremes`

- **In plain words:** Answers: where are the largest bending moment and the largest deflection in each span of a beam over several supports?

- **Call:** `continuous_extremes(spans: Sequence[SpanLoad | Sequence[float]], e: float, i: float) -> tuple[Extremes, ...]`. The single precision form is `continuous_extremes_f32`, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `spans` | sequence of `SpanLoad` or of 4-item sequences | see meaning | The spans, as for `continuous_span_ends`. | At most 16 spans, at least one. |
| `e` | `float` | force / length² | Modulus of elasticity. | Above 0, finite. |
| `i` | `float` | length⁴ | Second moment of area. | Above 0, finite. |

- **Result:** A `tuple` with one `Extremes` for each span. An `Extremes` has the fields `moment_value`, `moment_x`, `deflection_value` and `deflection_x`. The `x` values are from the left end of that span.
- **Errors:**
  - `InvalidInputError` (a `ValueError`): the spans are not valid (as for `continuous_span_ends`), or `e` or `i` is not above 0 or not finite. Correct the value.
  - `NoValueError` (an `ArithmeticError`): a result is not finite.
- **Example:**

```python
import pyrmathbeams as beams

for item in beams.continuous_extremes([(4.0, 3.0, 0.0, 0.0), (4.0, 3.0, 0.0, 0.0)], 1.0, 1.0):
    print(item)
```

It prints:

```text
Extremes(moment_value=-6.0, moment_x=4.0, deflection_value=-4.159581393276461, deflection_x=1.6861406616345067)
Extremes(moment_value=-6.0, moment_x=0.0, deflection_value=-4.159581393276463, deflection_x=2.313859338365493)
```

- **Method:** It solves the three-moment equation for all spans, then finds the extremes of each span from the closed form.

### `search_extremes`

- **In plain words:** Answers: where is the bending moment largest, and where does the beam bend most? Use it for a beam type that has no exact answer.

- **Call:** `search_extremes(beam: Beam, e: float, i: float, couples: Sequence[float]) -> Extremes`. The single precision form is `search_extremes_f32`, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `beam` | `tuple`: a `BeamKind` (or `int`) and a sequence of numbers | see meaning | The beam: its kind and its numbers. For `SIMPLE_UNIFORM` the numbers are the span, then the even load. | The numbers must be valid for the kind. |
| `e` | `float` | force per area | Modulus of elasticity: how stiff the material is. | Above 0, finite. |
| `i` | `float` | length to the fourth power | Second moment of area: how stiff the shape of the cross section is. | Above 0, finite. |
| `couples` | sequence of `float` | length | The positions of all couples on the beam. Use an empty list when there are none. If you leave one out, the search can miss a peak. | Each from 0 up to the length of the beam. |

- **Result:** `Extremes`: `moment_value` (the largest bending moment), `moment_x` (where it is), `deflection_value` (the largest deflection) and `deflection_x` (where it is). The positions are lengths.
- **Errors:**
  - `InvalidInputError` (a `ValueError`): `e` or `i` is not above 0 or not finite, a couple position is outside the beam, or the beam numbers are not valid. Correct the value.
  - `NoValueError` (an `ArithmeticError`): a result is not finite. Use smaller or more reasonable numbers.
- **Example:**

```python
import pyrmathbeams as beams

beam = (beams.BeamKind.SIMPLE_UNIFORM, (6.0, 10.0))
print(beams.search_extremes(beam, 210e6, 8.0e-5, []))
```

It prints:

```text
Extremes(moment_value=45.0, moment_x=2.9999999999999996, deflection_value=-0.010044642857142856, deflection_x=2.9999999999999996)
```

- **Method:** It looks at many points of the beam and refines the best ones. It can miss two peaks very close together.

### `stiffness_solve`
- **In plain words:** Answers: what are the forces, moments, deflections and slopes at the ends of each span of a beam over several supports, with different stiffness and loads in each span?
- **Call:** `stiffness_solve(spans: Sequence[StiffnessSpan], supports: Sequence[int]) -> tuple[SpanSolution, ...]`. The single precision form is `stiffness_solve_f32`, with the same arguments.
- **Inputs:** `spans` holds 1 to 16 `StiffnessSpan(length, e, i, loads)`, left to right; `length`, `e` and `i` are above 0. A load is `(LoadKind.POINT, a, p)`, `(LoadKind.COUPLE, a, m)` or `(LoadKind.DISTRIBUTED, a1, a2, w1, w2)`, with positions from the left end of the span. `supports` holds one `NodeSupport` (`FREE`, `PINNED` or `FIXED`) for each node: one more than the spans.
- **Result:** one `SpanSolution` for each span: `force_a`, `force_b`, `moment_a`, `moment_b`, `deflection_a`, `slope_a`, `deflection_b`, `slope_b` (`a` is the left end).
- **Errors:** `InvalidInputError` (a value is outside its limits, or the beam can move freely), `LengthMismatchError` (`supports` has the wrong length), `NoValueError` (a result is not finite).
- **Example:**
```python
import pyrmathbeams as beams

load = (beams.LoadKind.DISTRIBUTED, 0.0, 4.0, 10.0, 10.0)
span = beams.StiffnessSpan(4.0, 210e6, 8.0e-5, (load,))
pinned = beams.NodeSupport.PINNED
for solution in beams.stiffness_solve([span, span], [pinned, pinned, pinned]):
    print(solution.force_a, solution.force_b, solution.moment_b)
```
It prints:
```text
15.0 25.0 -19.999999999999996
24.999999999999996 15.000000000000004 0.0
```
- **Method:** The direct stiffness method for Euler-Bernoulli spans.

### `stiffness_at`
- **In plain words:** Answers: what are shear, moment, slope and deflection at one place of such a beam?
- **Call:** `stiffness_at(spans: Sequence[StiffnessSpan], supports: Sequence[int], span: int, x: float) -> Response`. The single precision form is `stiffness_at_f32`, with the same arguments.
- **Inputs:** `spans` and `supports` as for `stiffness_solve`; `span` counts from 0; `x` is measured from the left end of that span.
- **Result:** `Response`: `shear`, `moment`, `slope` and `deflection`.
- **Errors:** `InvalidInputError` (a value is outside its limits, or the beam can move freely), `LengthMismatchError` (`supports` has the wrong length), `NoValueError` (a result is not finite).
- **Example:**
```python
import pyrmathbeams as beams

load = (beams.LoadKind.POINT, 2.0, 10.0)
span = beams.StiffnessSpan(4.0, 210e6, 8.0e-5, (load,))
supports = [beams.NodeSupport.FIXED, beams.NodeSupport.FIXED]
print(beams.stiffness_at([span], supports, 0, 2.0))
```
It prints:
```text
Response(shear=-5.0, moment=5.0, slope=0.0, deflection=-0.00019841269841269839)
```
- **Method:** The direct stiffness method for Euler-Bernoulli spans.

### `beam_check`

- **In plain words:** Answers: what do the supports carry, how large is the shear, where and how large are the moment and the deflection, and how large is the bending stress? One call gives one record, so you do not select and join small functions.

- **Call:** `beam_check(length: float, case: BeamCase, e: float, i: float, extreme_fibre: float, **load: float) -> BeamCheck`. The single precision form is `beam_check_f32`, with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `length` | `float` | length | Length of the beam. | Above 0, finite. |
| `case` | `BeamCase` | none | One of `SIMPLE_POINT`, `SIMPLE_UNIFORM`, `CANTILEVER_POINT`, `CANTILEVER_UNIFORM`, `FIXED_POINT`, `FIXED_UNIFORM`, `PROPPED_POINT`, `PROPPED_UNIFORM`. | A member of `BeamCase`. |
| `e` | `float` | force per area | Modulus of elasticity. | Above 0, finite. |
| `i` | `float` | length to the fourth power | Second moment of area. | Above 0, finite. |
| `extreme_fibre` | `float` | length | Distance from the neutral axis to the outer edge. | Above 0, finite. |
| `a`, `p` | `float` | length, force | Keywords of a point case: where the force acts and the force. Positive means down. | `a` from 0 up to `length`. |
| `w` | `float` | force per length | Keyword of a uniform case. Positive means down. | Any finite number. |

- **Result:** `BeamCheck`: `reactions` (a `Reactions`), `largest_shear`, `extremes` (an `Extremes`), `stress` and `span_ratio`. `span_ratio` is `None` when the deflection is 0. A downward load gives a negative deflection.
- **Errors:**
  - `InvalidInputError` (a `ValueError`): an input is not finite or is outside its limits (the error names the argument: `length`, `a`, `p` or `w`, `e`, `i`, `extreme_fibre`). Its `name` names the argument.
  - `NoValueError` (an `ArithmeticError`): a result is not finite.
  - `TypeError`: the keywords do not fit the case.
- **Uncertainty:** Plain numbers only. A caller with measured inputs uses the measured beam types (`new_u`, `reactions_u`, `extremes_u`) where the language has them.
- **Example:**

```python
import pyrmathbeams as beams

check = beams.beam_check(6.0, beams.BeamCase.SIMPLE_UNIFORM, 210e9, 8.356e-5, 0.15, w=10000.0)
print(check.reactions.force_a, check.largest_shear, check.extremes.moment_value)
print(check.stress, check.span_ratio)
```
It prints:
```text
30000.0 30000.0 45000.0
80780277.64480612 623.9146666666666
```
- **Method:** Joins the single functions of this library; no formula is written twice.

Not in this language: ExactNumber, Fraction, SimplePoint, SimpleUniform, SimplePartialUniform, SimpleTriangular, SimpleCouple, SimpleEndMoments, CantileverPoint, CantileverUniform, CantileverEndCouple, CantileverPartialUniform, CantileverTriangular, FixedPoint, FixedUniform, ProppedPoint, ProppedUniform, OverhangPoint, OverhangUniform, LoadedBeam, length, reactions, at, extremes

The beam kinds of `search_extremes` are the 17 names of `BeamKind`: `SIMPLE_POINT`, `SIMPLE_UNIFORM`, `SIMPLE_PARTIAL_UNIFORM`, `SIMPLE_TRIANGULAR`, `SIMPLE_COUPLE`, `SIMPLE_END_MOMENTS`, `CANTILEVER_POINT`, `CANTILEVER_UNIFORM`, `CANTILEVER_END_COUPLE`, `CANTILEVER_PARTIAL_UNIFORM`, `CANTILEVER_TRIANGULAR`, `FIXED_POINT`, `FIXED_UNIFORM`, `PROPPED_POINT`, `PROPPED_UNIFORM`, `OVERHANG_POINT` and `OVERHANG_UNIFORM`.

## Errors

Each error of the calculation is a `BeamsError`. This table lists the exceptions and their base classes.

| Exception | Base classes | Cause |
|---|---|---|
| `BeamsError` | `Exception` | Base class of every error of the calculation library. |
| `InvalidInputError` | `BeamsError`, `ValueError` | An input is not permitted. |
| `LengthMismatchError` | `BeamsError`, `ValueError` | The spacing count is not the axle count minus one. |
| `NullPointerError` | `BeamsError`, `ValueError` | The library got a null pointer. |
| `NoValueError` | `BeamsError`, `ArithmeticError` | A calculated result is not finite. |
| `PanicError` | `BeamsError` | The library had an internal failure. |
| `UnknownError` | `BeamsError` | The error status is not known. |
| `LibraryNotFoundError` | `OSError` | The compiled library did not load. See the [guide](https://github.com/ricemath/ricemath-beams/blob/main/docs/python.md). |

An input is not permitted when it is not finite, or when a length, `e` or `i` is not positive. A position outside the beam is not permitted. Empty axle or span lists, negative axle loads, spacings of 0 or less and a wrong span number are also errors.

A `BeamsError` has these attributes:

- `status`: the number of the status.
- `kind` and `kind_name`: the kind of error, as a number and as a name.
- `name`: the name of the argument that is wrong.
- `reason`: a short text with the cause.
- `position`: the number of the argument, counted from 0 (or `None`).
- `expected` and `found`: the wanted and the found count, for a length mismatch.

```python
import pyrmathbeams as beams

try:
    beams.moving_max_moment(10.0, [100.0, 100.0], [])
except beams.BeamsError as error:
    print(type(error).__name__)
    print(error.kind_name, error.name, error.position)
    print(error.expected, error.found)
    print(isinstance(error, ValueError))
```

It prints:

```text
LengthMismatchError
length_mismatch spacings 3
1 0
True
```

## Number types

The influence functions, moving-load functions and `beam_check` select their number
form from all their real arguments (including load and spacing elements).
Python floats use the same double precision calls and result bits as before.
Integers and `fractions.Fraction` inputs use the rounded ratio form. A float beside
an integer or Fraction uses double precision after checking each integer. An
integer that double precision cannot hold exactly, such as `2**53 + 1`, raises an
error. `bool` is refused. The `_ratio` and `_i64` endings select these forms explicitly;
the C inputs must fit signed 64-bit integers. A zero denominator raises an error
when `Fraction` is made.

```python
from fractions import Fraction
import pyrmathbeams as beams

print(beams.influence_reaction_a(4.0, 2.0))
print(beams.influence_reaction_a(4, 2))
print(beams.influence_reaction_a(Fraction(4), Fraction(2)))
print(beams.influence_reaction_a_f32(4.0, 2.0))
```

It prints:

```text
0.5
0.5
0.5
0.5
```

When numpy is already imported, `numpy.float32` in every real argument selects the
single precision form. For example, `influence_reaction_a(numpy.float32(4),
numpy.float32(2))` returns `0.5`. Mixing float32 with other types is refused.
The package never imports numpy. The `_f32` ending also selects single precision;
an input above its finite range raises an error. Results are Python floats or
frozen result records. Every ratio form in the current catalogue is **rounded**:
there is no exact-result form here. An exact-result form would return a `Fraction`.

The list and structure functions retain their current float and `_f32` bindings.
Moving loads and `beam_check` reject Fraction inputs because their C bindings have
no ratio input export. Their integer inputs use checked double precision.
The following table records the catalogue forms they cannot carry, and the Rust
batch functions that have no Python binding. It is generated from the catalogue.

<!-- @generated by tools/gen_python_number_forms.py -->
| Function | Forms not added | Reason |
|---|---|---|
| `influence_reaction_a_batch` | ratio, integer from the catalogue | batch: a nested Result and a slice of outputs, no `_f32` or `_ratio` form |
| `influence_reaction_b_batch` | ratio, integer from the catalogue | batch: a nested Result and a slice of outputs, no `_f32` or `_ratio` form |
| `influence_shear_batch` | ratio, integer from the catalogue | batch: a nested Result and a slice of outputs, no `_f32` or `_ratio` form |
| `influence_moment_batch` | ratio, integer from the catalogue | batch: a nested Result and a slice of outputs, no `_f32` or `_ratio` form |
| `continuous_span_ends` | ratio, integer from the catalogue | f32: the tool cannot write the const generic span count N; ratio: the result is an array of structs, not one number; integer: the result is an array of structs, not one number; uncertain: list input, use Monte Carlo of the caller |
| `continuous_at` | ratio, integer from the catalogue | f32: the tool cannot write the const generic span count N; ratio: the tool cannot write the const generic span count N; integer: the tool cannot write the const generic span count N; uncertain: list input, use Monte Carlo of the caller |
| `continuous_extremes` | ratio, integer from the catalogue | f32: the tool cannot write the const generic span count N; ratio: the tool cannot write the const generic span count N; integer: the tool cannot write the const generic span count N; uncertain: list input, use Monte Carlo of the caller |
| `moving_max_moment_at` | ratio, integer from the catalogue | The C binding takes lists or structures and has no ratio input export; converting them needs work memory. Existing float and _f32 calls remain. |
| `moving_max_moment` | ratio, integer from the catalogue | The C binding takes lists or structures and has no ratio input export; converting them needs work memory. Existing float and _f32 calls remain. |
| `search_extremes` | ratio, integer from the catalogue | f32: the tool cannot write the generic beam type B; ratio: the tool cannot write the generic beam type B; integer: the tool cannot write the generic beam type B; uncertain: list input, use Monte Carlo of the caller |
| `stiffness_solve` | ratio, integer from the catalogue | f32: the tool cannot write the const generic span count N; ratio: the tool cannot write the const generic span count N; integer: the tool cannot write the const generic span count N; uncertain: list input, use Monte Carlo of the caller |
| `stiffness_at` | ratio, integer from the catalogue | f32: the tool cannot write the const generic span count N; ratio: the tool cannot write the const generic span count N; integer: the tool cannot write the const generic span count N; uncertain: list input, use Monte Carlo of the caller |
| `beam_check` | ratio, integer from the catalogue | The C binding takes lists or structures and has no ratio input export; converting them needs work memory. Existing float and _f32 calls remain. |
<!-- end Python number exclusions -->

For the way that the package loads its library, see [the Python guide](https://github.com/ricemath/ricemath-beams/blob/main/docs/python.md).

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-beams/blob/main/docs/validation-report.json) records 27 groups of checks of the Rust core. They have 5,489 double precision rows and 5,374 single precision rows, with 396 error rows for each type. The report compares the closed forms with a reference calculation of 80 digits. The largest error is 1.135 for double precision and 1.123 for single precision, in units of machine epsilon times the size of the values. These values are measured on the checks. They are not bounds for all inputs.

Not in this language: influence_reaction_a_batch, influence_reaction_b_batch, influence_shear_batch, influence_moment_batch, BatchError, batch_kernel

The batch functions are in the Rust library only.

## Numbers with uncertainty

Plain calls do not change. To carry a measurement through a scalar call, replace a number
with an object that has `nominal` and `std_dev` number attributes and supports arithmetic.
The package does not import or require `pyrmathuncertain`. If you use that package, the
calls are side by side below:

```python
# not run: requires the optional measurement package
import pyrmathbeams as beams
from pyrmathuncertain import Uncertain

plain = beams.influence_reaction_a(4.0, 2.0)
measured = beams.influence_reaction_a(4.0, Uncertain(2.0, 0.01))
```

Standard deviation has the unit of its input; zero marks an exact input.
The result keeps the caller's arithmetic and shared sources across calls.
The C library supplies the full gradient and checks limits and formula seams.
`NearLimitWarning` names the input when its two-standard-deviation interval reaches
a limit or a corner. A jump makes that output unavailable. An unavailable scalar
raises `BeamsError`; a record has `None` in that field and an `unavailable` map of reasons.
The map is shown when the record is printed. Invalid standard deviations name `std_dev`.

The four influence calls and `search_extremes` use the uncertainty forms of the C library.
Python has no public `reactions` or `at` call in this version; use influence
ordinates for a point-load response.
The beam kinds available there are simple point, uniform, triangular and end moments; cantilever
point, uniform, triangular and end couple; fixed uniform; and propped uniform.
End moments have no uncertain extremes.
Array inputs require plain numbers. A measured number in a batch array raises `TypeError`.

See [Numbers with an uncertainty](https://github.com/ricemath/ricemath-beams/blob/main/docs/guide/numbers-with-an-uncertainty.md) for plain and uncertain calls,
`near_limit` warnings, unavailable outputs and correlated inputs.

## Release notes

- Python `pyrmathbeams` 0.1.1 (2026-12-09): the first release on PyPI. It has a thread test, a checked example and the guide `docs/python.md`.
- Rust `ricemath-beams` 0.1.1 (2026-12-08): a new README for users of the crate. No change to the functions or their results.
- Rust `ricemath-beams` 0.1.0 (2026-12-07): the first release on crates.io. The Python package gives the same numbers as this core.

The full list is in the [CHANGELOG](https://github.com/ricemath/ricemath-beams/blob/main/CHANGELOG.md).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-beams/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-beams/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-beams/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
