# ricemathbeams for R

**Languages:** [Rust](https://github.com/ricemath/ricemath-beams/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-beams/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-beams/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-beams/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-beams/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-beams/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-beams/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-beams/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-beams/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-beams/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-beams/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-beams/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-beams/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-beams/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-beams/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-beams/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-beams/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-beams/blob/main/cobol/README.md)

Use consistent units for all inputs. Positive forces act downward.

## Install

You need R, a C compiler and Rust (`cargo`). The package calls the C library of `capi/`, so build that first. Run these commands in a shell, from the first to the last, in a fresh clone:

```sh
git clone https://github.com/ricemath/ricemath-beams.git
cd ricemath-beams
cargo build --release --locked -p ricemath-beams-capi
RICEMATH_BEAMS_LIB_DIR="$PWD/target/release" R CMD INSTALL r
```

`RICEMATH_BEAMS_LIB_DIR` is the folder of `libricemath_beams_capi.a` (set in `r/src/Makevars`). Then start R and run `library(ricemathbeams)`.

```r
library(ricemathbeams)
influence_reaction_a(4, 2)
reactions(simple_uniform(6, 10))
```

## Functions

Each section gives the words of the main page, the call, the inputs, the result and the errors. An R error stops the call; the R session goes on.

### `simple_point`

**In plain words:** Answers: what happens in a beam that rests on two supports, with one heavy weight on it? Use it for a plank on two blocks with one load.

**Call:** `simple_point(span, a, p)`

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `a`: where the force acts. Measured from the left end. From 0 up to the span (or length), finite.
- `p`: the force, in force units. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam object of class `rm_beam`. Pass it to `reactions`, `at`, `extremes` or `search_extremes`.

**Errors:** It stops with an R error when an input is not a finite number, `span` is 0 or less, or `a` is outside the beam. The error names the input. Inputs are checked in the order of the argument list.

### `simple_uniform`

**In plain words:** Answers: what happens in a beam on two supports when a load is spread evenly along its whole length? Use it for a floor joist that carries a floor.

**Call:** `simple_uniform(span, w)`

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `w`: the load for each unit of length, in force per length. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam object of class `rm_beam`. Pass it to `reactions`, `at`, `extremes` or `search_extremes`.

**Errors:** It stops with an R error when an input is not a finite number, or `span` is 0 or less. The error names the input. Inputs are checked in the order of the argument list.

### `simple_partial_uniform`

**In plain words:** Answers: what happens in a beam on two supports when an even load covers only a part of it? Use it for a pile of bricks that lies on a part of a plank.

**Call:** `simple_partial_uniform(span, a1, a2, w)`

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `a1` and `a2`: where the load starts and ends, measured from the left end. They must satisfy 0 <= a1 < a2 <= span. Finite.
- `w`: the load for each unit of length, in force per length. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam object of class `rm_beam`. Pass it to `reactions`, `at`, `extremes` or `search_extremes`.

**Errors:** It stops with an R error when an input is not a finite number, `span` is 0 or less, a position is outside the beam, or `a2` is not greater than `a1`. The error names the input. Inputs are checked in the order of the argument list.

### `simple_triangular`

**In plain words:** Answers: what happens in a beam on two supports when the load grows in a straight line from zero at the left support to a peak at the right support? Use it for water that pushes on a sloping beam.

**Call:** `simple_triangular(span, w)`

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `w`: the load at the right support, in force per length. Positive means down. It is the peak, not the average and not the total. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam object of class `rm_beam`. Pass it to `reactions`, `at`, `extremes` or `search_extremes`.

**Errors:** It stops with an R error when an input is not a finite number, or `span` is 0 or less. The error names the input. Inputs are checked in the order of the argument list.

### `simple_couple`

**In plain words:** Answers: what happens in a beam on two supports when a pure twist (a couple) acts at one point? Use it for a bracket that twists the beam.

**Call:** `simple_couple(span, a, m)`

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `a`: where the couple acts. Measured from the left end. From 0 up to the span (or length), finite.
- `m`: the couple, in force times length. Positive means clockwise. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam object of class `rm_beam`. Pass it to `reactions`, `at`, `extremes` or `search_extremes`.

**Errors:** It stops with an R error when an input is not a finite number, `span` is 0 or less, or `a` is outside the beam. The error names the input. Inputs are checked in the order of the argument list.

### `simple_end_moments`

**In plain words:** Answers: what happens in a beam on two supports when the two ends are pushed by given bending moments and nothing else loads the beam? Use it when a joint at each end holds a known bending moment.

**Call:** `simple_end_moments(span, ma, mb)`

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `ma` and `mb`: the bending moments at the left and right end, in force times length. Positive means the beam sags. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam object of class `rm_beam`. Pass it to `reactions`, `at`, `extremes` or `search_extremes`.

**Errors:** It stops with an R error when an input is not a finite number, or `span` is 0 or less. The error names the input. Inputs are checked in the order of the argument list.

### `cantilever_point`

**In plain words:** Answers: what happens in a beam that is built into a wall at one end, with one weight on it? Use it for a shelf bracket with one load.

**Call:** `cantilever_point(length, a, p)`

**Inputs:**
- `length`: length of the beam from the wall to the free end. Above 0, finite.
- `a`: where the force acts, measured from the wall (the fixed end). From 0 up to the length, finite.
- `p`: the force, in force units. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam object of class `rm_beam`. Pass it to `reactions`, `at`, `extremes` or `search_extremes`.

**Errors:** It stops with an R error when an input is not a finite number, `length` is 0 or less, or `a` is outside the beam. The error names the input. Inputs are checked in the order of the argument list.

### `cantilever_uniform`

**In plain words:** Answers: what happens in a beam built into a wall when an even load covers its whole length? Use it for a balcony slab that carries its own weight.

**Call:** `cantilever_uniform(length, w)`

**Inputs:**
- `length`: length of the beam. Above 0, finite.
- `w`: the load for each unit of length, in force per length. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam object of class `rm_beam`. Pass it to `reactions`, `at`, `extremes` or `search_extremes`.

**Errors:** It stops with an R error when an input is not a finite number, or `length` is 0 or less. The error names the input. Inputs are checked in the order of the argument list.

### `cantilever_end_couple`

**In plain words:** Answers: what happens in a beam built into a wall when a twist (a couple) acts at the free end? Use it for a lever that you turn at its tip.

**Call:** `cantilever_end_couple(length, m)`

**Inputs:**
- `length`: length of the beam. Above 0, finite.
- `m`: the couple at the free end, in force times length. Positive means clockwise. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam object of class `rm_beam`. Pass it to `reactions`, `at`, `extremes` or `search_extremes`.

**Errors:** It stops with an R error when an input is not a finite number, or `length` is 0 or less. The error names the input. Inputs are checked in the order of the argument list.

### `cantilever_partial_uniform`

**In plain words:** Answers: what happens in a beam built into a wall when an even load covers only a part of it? Use it for a shelf with books on the middle part.

**Call:** `cantilever_partial_uniform(length, a1, a2, w)`

**Inputs:**
- `length`: length of the beam. Above 0, finite.
- `a1` and `a2`: where the load starts and ends, measured from the wall. They must satisfy 0 <= a1 < a2 <= length. `a2` is a position, not a width. Finite.
- `w`: the load for each unit of length, in force per length. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam object of class `rm_beam`. Pass it to `reactions`, `at`, `extremes` or `search_extremes`.

**Errors:** It stops with an R error when an input is not a finite number, `length` is 0 or less, a position is outside the beam, or `a2` is not greater than `a1`. The error names the input. Inputs are checked in the order of the argument list.

### `cantilever_triangular`

**In plain words:** Answers: what happens in a beam built into a wall when the load is largest at the wall and falls in a straight line to zero at the free end? Use it for loose soil that leans on a short wall.

**Call:** `cantilever_triangular(length, w)`

**Inputs:**
- `length`: length of the beam. Above 0, finite.
- `w`: the load at the wall, in force per length. Positive means down. It is the peak, not the total. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam object of class `rm_beam`. Pass it to `reactions`, `at`, `extremes` or `search_extremes`.

**Errors:** It stops with an R error when an input is not a finite number, or `length` is 0 or less. The error names the input. Inputs are checked in the order of the argument list.

### `fixed_point`

**In plain words:** Answers: what happens in a beam that is held firmly at both ends, with one weight on it? Use it for a beam that is cast into two walls.

**Call:** `fixed_point(span, a, p)`

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `a`: where the force acts. Measured from the left end. From 0 up to the span (or length), finite.
- `p`: the force, in force units. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam object of class `rm_beam`. Pass it to `reactions`, `at`, `extremes` or `search_extremes`.

**Errors:** It stops with an R error when an input is not a finite number, `span` is 0 or less, or `a` is outside the beam. The error names the input. Inputs are checked in the order of the argument list.

### `fixed_uniform`

**In plain words:** Answers: what happens in a beam that is held firmly at both ends when an even load covers it? Use it for a slab that is cast into two walls.

**Call:** `fixed_uniform(span, w)`

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `w`: the load for each unit of length, in force per length. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam object of class `rm_beam`. Pass it to `reactions`, `at`, `extremes` or `search_extremes`.

**Errors:** It stops with an R error when an input is not a finite number, or `span` is 0 or less. The error names the input. Inputs are checked in the order of the argument list.

### `propped_point`

**In plain words:** Answers: what happens in a beam that is built into a wall at the left and rests on a support at the right, with one weight on it? Use it for a beam with a post under its far end.

**Call:** `propped_point(span, a, p)`

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `a`: where the force acts. Measured from the left end. From 0 up to the span (or length), finite.
- `p`: the force, in force units. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam object of class `rm_beam`. Pass it to `reactions`, `at`, `extremes` or `search_extremes`.

**Errors:** It stops with an R error when an input is not a finite number, `span` is 0 or less, or `a` is outside the beam. The error names the input. Inputs are checked in the order of the argument list.

### `propped_uniform`

**In plain words:** Answers: what happens in a beam that is built into a wall at the left and rests on a support at the right when an even load covers it? Use it for a floor beam with a post at one end.

**Call:** `propped_uniform(span, w)`

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `w`: the load for each unit of length, in force per length. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam object of class `rm_beam`. Pass it to `reactions`, `at`, `extremes` or `search_extremes`.

**Errors:** It stops with an R error when an input is not a finite number, or `span` is 0 or less. The error names the input. Inputs are checked in the order of the argument list.

### `overhang_point`

**In plain words:** Answers: what happens in a beam that rests on two supports and reaches past the right one, with one weight at the tip? Use it for a diving board with a person at the end.

**Call:** `overhang_point(span, overhang, p)`

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `overhang`: how far the beam reaches past the right support. Above 0, finite. It is not the total length.
- `p`: the force at the tip, in force units. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam object of class `rm_beam`. Pass it to `reactions`, `at`, `extremes` or `search_extremes`.

**Errors:** It stops with an R error when an input is not a finite number, `span` or `overhang` is 0 or less. The error names the input. Inputs are checked in the order of the argument list.

### `overhang_uniform`

**In plain words:** Answers: what happens in a beam that rests on two supports and reaches past the right one, when an even load covers the whole beam? Use it for a roof beam that sticks out over a porch.

**Call:** `overhang_uniform(span, overhang, w)`

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `overhang`: how far the beam reaches past the right support. Above 0, finite.
- `w`: the load for each unit of length, in force per length. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam object of class `rm_beam`. Pass it to `reactions`, `at`, `extremes` or `search_extremes`.

**Errors:** It stops with an R error when an input is not a finite number, `span` or `overhang` is 0 or less. The error names the input. Inputs are checked in the order of the argument list.

### `loaded_beam`

**In plain words:** Answers: what happens in a beam that carries many loads at the same time? Use it when one load type is not enough. It adds the effect of each load.

**Call:** `loaded_beam(length, supports = "simple_simple", loads = list()`

**Inputs:**
- `length`: length of the beam. Above 0, finite.
- `supports`: a text, one of `"simple_simple"` (the default), `"fixed_free"`, `"fixed_fixed"` or `"fixed_simple"`.
- `loads`: a list of loads made with `load_point`, `load_couple` and `load_distributed`. The default is an empty list.

**Result:** A beam object of class `rm_loaded_beam`. Pass it to `reactions`, `at`, `extremes` or `search_extremes`.

**Errors:** It stops with an R error when `length` is not finite or is 0 or less; or a load number is not finite, a position is outside the beam, or a distributed load ends before it starts.

### `influence_reaction_a`

**In plain words:** Answers: how much of a moving weight does the left support carry? You get a number for each place of the weight. Multiply it by the weight.

**Call:** `influence_reaction_a(span, load_x)`

**Inputs:**
- `span`: length of the simple span. Above 0, finite.
- `load_x`: where the unit force is, measured from the left support. From 0 up to the span.

**Result:** A number for one unit force. 1 means the left support carries all of it.

**Errors:** It stops with an R error when `span` is 0 or less or not finite; `load_x` is outside the span or not finite.

### `influence_reaction_b`

**In plain words:** Answers: how much of a moving weight does the right support carry? You get a number for each place of the weight. Multiply it by the weight.

**Call:** `influence_reaction_b(span, load_x)`

**Inputs:**
- `span`: length of the simple span. Above 0, finite.
- `load_x`: where the unit force is, measured from the left support (not from the right one). From 0 up to the span.

**Result:** A number for one unit force.

**Errors:** It stops with an R error when `span` is 0 or less or not finite; `load_x` is outside the span or not finite.

### `influence_shear`

**In plain words:** Answers: how much shear (the sideways cutting force) does a moving weight cause at one chosen section of the beam? Multiply the result by the weight.

**Call:** `influence_shear(span, section, load_x)`

**Inputs:**
- `span`: length of the simple span. Above 0, finite.
- `section`: the place that you look at, measured from the left support. From 0 up to the span.
- `load_x`: where the unit force is, measured from the left support. From 0 up to the span. Give `section` first, then `load_x`.

**Result:** The shear at the section for one unit force.

**Errors:** It stops with an R error when `span` is 0 or less or not finite; `section` or `load_x` is outside the span or not finite.

### `influence_moment`

**In plain words:** Answers: how much bending moment does a moving weight cause at one chosen section of the beam? Multiply the result by the weight.

**Call:** `influence_moment(span, section, load_x)`

**Inputs:**
- `span`: length of the simple span. Above 0, finite.
- `section`: the place that you look at, measured from the left support. From 0 up to the span.
- `load_x`: where the unit force is, measured from the left support. From 0 up to the span. Give `section` first, then `load_x`.

**Result:** The bending moment at the section for one unit force, in length units.

**Errors:** It stops with an R error when `span` is 0 or less or not finite; `section` or `load_x` is outside the span or not finite.

### `influence_deflection`

**In plain words:** Answers: how far does the beam bend at one chosen section when a moving weight stands at a given place? Multiply the result by the weight.

**Call:** `influence_deflection(span, section, load_x, e, i)`

**Inputs:**
- `span`, `section`, `load_x`, `e`, `i`, in that order. All are finite; span, E and I are positive; positions are inside the span.

**Result:** The deflection influence ordinate, in length / force.

**Errors:** An input is outside its range or a result is not finite.

### `influence_slope`

**In plain words:** Answers: how much is the beam tilted at one chosen section when a moving weight stands at a given place? Multiply the result by the weight.

**Call:** `influence_slope(span, section, load_x, e, i)`

**Inputs:**
- `span`, `section`, `load_x`, `e`, `i`, in that order. All are finite; span, E and I are positive; positions are inside the span.

**Result:** The slope influence ordinate, in radians / force.

**Errors:** An input is outside its range or a result is not finite.

### `moving_max_moment_at`

**In plain words:** Answers: what is the largest bending moment at one chosen section when a train of wheel loads drives over a beam? Use it to check one place of a bridge.

**Call:** `moving_max_moment_at(span, section, axles, spacings)`

**Inputs:**
- `span`: length of the simple span. Above 0, finite.
- `section`: the place that you look at, measured from the left support. From 0 up to the span.
- `axles`: the forces of the axles, front axle first. At least one axle. Each is 0 or more, finite.
- `spacings`: the distances between neighbouring axles. One fewer than the axles. Each is above 0, finite. They are not positions.

**Result:** A named numeric vector: `value` (the largest bending moment at the section), `section` and `front` (the place of the first axle).

**Errors:** It stops with an R error when an input is not valid or the train is empty; the number of spacings is not one fewer than the axles (a length mismatch error); or the result is not finite.

### `moving_max_moment`

**In plain words:** Answers: what is the largest bending moment anywhere in the beam when a train of wheel loads drives over it, and where is it? The answer is not always at the middle.

**Call:** `moving_max_moment(span, axles, spacings)`

**Inputs:**
- `span`: length of the simple span. Above 0, finite.
- `axles`: the forces of the axles, front axle first. At least one axle. Each is 0 or more, finite.
- `spacings`: the distances between neighbouring axles. One fewer than the axles. Each is above 0, finite. They are not positions.

**Result:** A named numeric vector: `value` (the largest bending moment), `section` (where it is) and `front` (the place of the first axle).

**Errors:** It stops with an R error when an input is not valid or the train is empty; the number of spacings is not one fewer than the axles (a length mismatch error); or the result is not finite.

### `continuous_span_ends`

**In plain words:** Answers: what bending moments and shear forces act at the supports of a beam that lies over three or more supports? Use it for a floor beam that rests on several walls.

**Call:** `continuous_span_ends(spans)`

**Inputs:**
- `spans`: a data frame or matrix with one row for each span and the columns `length` (above 0), `w` (even load for each unit of length, positive down), `p` (one point force, positive down, 0 for none) and `a` (where `p` acts, from the left support of that span, from 0 up to `length`). All finite.

**Result:** A numeric matrix with one row for each span and the columns `moment_left`, `moment_right`, `shear_left` and `shear_right`.

**Errors:** It stops with an R error when the list is empty; a length is 0 or less; a number is not finite; `a` is outside its span; or a result is not finite.

### `continuous_at`

**In plain words:** Answers: what are shear, moment, slope and deflection at one place of a beam over several supports?

**Call:** `continuous_at(spans, span, x, e, i)`

**Inputs:**
- `spans`: a data frame or matrix with one row for each span and the columns `length` (above 0), `w` (even load for each unit of length, positive down), `p` (one point force, positive down, 0 for none) and `a` (where `p` acts, from the left support of that span, from 0 up to `length`). All finite.
- `span`: the number of the span, counted from 0.
- `x`: the place, measured from the left support of that span. From 0 up to its length.
- `e`: modulus of elasticity of the material (its stiffness). Above 0, finite.
- `i`: second moment of area of the cross section (how stiff its shape is). Above 0, finite. Use units that match the loads and lengths.

**Result:** A named numeric vector: `shear`, `moment`, `slope`, `deflection`.

**Errors:** It stops with an R error when the spans are not valid (as for `continuous_span_ends`); `span` is not below the number of spans; `x` is outside the span; or `e` or `i` is not above 0 or not finite.

### `search_extremes`

**In plain words:** Answers: where is the bending moment largest, and where does the beam bend most? Use it for a beam type that has no exact answer.

**Call:** `search_extremes(beam, e, i, couples = numeric(0)`

**Inputs:**
- `beam`: any beam value of this library.
- `e`: modulus of elasticity (stiffness of the material). Above 0, finite.
- `i`: second moment of area (stiffness of the cross-section shape). Above 0, finite.
- `couples`: the positions of all couples on the beam, each from 0 up to the length of the beam. Use an empty list when there are none. If you leave one out, the search can miss a peak.

**Result:** A named numeric vector: `moment_value`, `moment_x`, `deflection_value`, `deflection_x`.

**Errors:** It stops with an R error when `e` or `i` is not above 0 or not finite; a couple position is outside the beam; the beam gives an error; or a result is not finite.

### `reactions`

**In plain words:** Answers: how hard does each support push or hold the beam? Use it to size a post or a bolt.

**Call:** `reactions(beam)`

**Inputs:**
- No inputs besides the beam.

**Result:** A named numeric vector: `force_a`, `force_b`, `moment_a`, `moment_b`. A positive force acts up. The two moments are the holding moments of fixed ends (0 for simple supports).

**Errors:** It stops with an R error when a result is not finite in the number type (a no-value error).

### `at`

**In plain words:** Answers: what are shear, bending moment, slope and deflection at one place of the beam? Use it to draw a diagram.

**Call:** `at(beam, x, e, i)`

**Inputs:**
- `x`: the place, from 0 up to the length of the beam, finite.
- `e`: modulus of elasticity (stiffness of the material). Above 0, finite.
- `i`: second moment of area (stiffness of the cross-section shape). Above 0, finite.

**Result:** A named numeric vector: `shear`, `moment`, `slope`, `deflection`.

**Errors:** It stops with an R error when `x` is outside the beam or not finite; `e` or `i` is not above 0 or not finite; or a result is not finite.

### `extremes`

**In plain words:** Answers: what is the largest bending moment, and the largest bend, of this beam, and where are they? Types that have an exact form give it directly.

**Call:** `extremes(beam, e, i)`

**Inputs:**
- `e`: modulus of elasticity. Above 0, finite.
- `i`: second moment of area. Above 0, finite.

**Result:** A named numeric vector: `moment_value`, `moment_x`, `deflection_value`, `deflection_x`.

**Errors:** It stops with an R error when `e` or `i` is not above 0 or not finite; or a result is not finite.

Not in this language: ExactNumber, Fraction, `influence_reaction_a_batch`, `influence_reaction_b_batch`, `influence_shear_batch`, `influence_moment_batch`, `BatchError`, `batch_kernel`, `length`.

## Examples

**Beams: reactions**

```r
library(ricemathbeams)
print(reactions(simple_point(4, 2, 10)))
```

It prints:

```text
 force_a  force_b moment_a moment_b 
       5        5        0        0 
```

**Beams: response and extremes**

```r
library(ricemathbeams)
b <- simple_uniform(6, 10)
print(at(b, 3, 200e9, 8e-5))
print(extremes(b, 200e9, 8e-5))
```

It prints:

```text
        shear        moment         slope    deflection 
 0.000000e+00  4.500000e+01  0.000000e+00 -1.054688e-05 
    moment_value         moment_x deflection_value     deflection_x 
    4.500000e+01     3.000000e+00    -1.054687e-05     3.000000e+00 
```

**Search for extremes**

```r
library(ricemathbeams)
print(search_extremes(simple_partial_uniform(6, 1, 3, 10), 200e9, 8e-5))
```

It prints:

```text
    moment_value         moment_x deflection_value     deflection_x 
    2.222222e+01     2.333333e+00    -4.613530e-06     2.784673e+00 
```

**Influence lines**

```r
library(ricemathbeams)
print(influence_reaction_b(10, 4))
print(influence_shear(6, 3, 1))
print(influence_moment(6, 3, 2))
```

It prints:

```text
[1] 0.4
[1] -0.1666667
[1] 1
```

**Moving loads**

```r
library(ricemathbeams)
print(moving_max_moment(6, 10, numeric(0)))
print(moving_max_moment_at(6, 3, c(10, 10), 1.5))
```

It prints:

```text
  value section   front 
     15       3       3 
  value section   front 
  22.5     3.0     3.0 
```

**Continuous beam**

```r
library(ricemathbeams)
sp <- data.frame(length = c(6, 6), w = c(10, 10), p = c(0, 0), a = c(0, 0))
print(continuous_span_ends(sp))
print(continuous_at(sp, 0, 3, 200e9, 8e-5))
```

It prints:

```text
     moment_left moment_right shear_left shear_right
[1,]           0          -45       22.5       -37.5
[2,]         -45            0       37.5       -22.5
       shear       moment        slope   deflection 
-7.50000e+00  2.25000e+01  7.03125e-07 -4.21875e-06 
```

## Numbers with uncertainty

Plain calls do not change. For an S3 class `uncertain`, supply one measurement in place
of a number. No new package is required by this binding. If your measurement package
provides `uncertain(value, std_dev)`, the calls are side by side:

```r
plain <- influence_reaction_a(4, 2)
measured <- influence_reaction_a(4, uncertain(2, 0.01))
```

The class supplies arithmetic and `nominal` and `std_dev` fields, or the accessors
`nominal.uncertain` and `std_dev.uncertain`. A covariance function
`covariance.uncertain(a, b)` supplies input correlations. Shared objects remain linked
through later calls and arithmetic. The binding has no new Imports entry.

The C propagation forms cover the six influence functions and the supported beam
reactions, section responses and closed-form extremes. Supported kinds are simple
point, uniform, triangular and end moments (end moments have no uncertain extremes);
cantilever point, uniform, triangular and end couple; fixed uniform; and propped uniform.
An unsupported kind gives the C error naming `kind`. Batch arrays require plain numbers.

A `near_limit` warning condition names the input whose two-standard-deviation interval
reaches a limit or corner. A nominal outside its range is an error. A negative or
nonfinite standard deviation is an error naming `std_dev`. A jump makes its field `NA`
and adds its reason to `result$unavailable`, shown by printing the result. Other fields
keep their values. A scalar jump, or no remaining output, is an error. Zero standard
deviation is exact; the standard deviation has the unit of its input.

See [Numbers with an uncertainty](https://github.com/ricemath/ricemath-beams/blob/main/docs/guide/numbers-with-an-uncertainty.md) for plain and uncertain calls,
`near_limit` warnings, unavailable outputs and correlated inputs.

### beam_check

**In plain words:** Answers: what do the supports carry, how large is the shear, where and how large are the moment and the deflection, and how large is the bending stress? One call gives one record, so you do not select and join small functions.

Call `beam_check(length, case_kind, a, load, e, i, extreme_fibre)`.
It returns a named numeric vector with the C result fields. `span_ratio` is `NA`
and `has_span_ratio` is zero when deflection is zero. Rejected inputs raise an R error.

Case codes 0 through 7 are simple point, simple uniform, cantilever point,
cantilever uniform, fixed point, fixed uniform, propped point and propped uniform.
`a` is the point position (ignored for uniform cases); `load` is point force or
load per length. Length, `e`, `i` and fibre distance must be positive and finite.
Use one consistent unit system.

## Release notes

The full list is in the [CHANGELOG](https://github.com/ricemath/ricemath-beams/blob/main/CHANGELOG.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-beams/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-beams/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
