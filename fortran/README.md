# ricemath-beams for Fortran

**Languages:** [Rust](https://github.com/ricemath/ricemath-beams/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-beams/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-beams/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-beams/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-beams/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-beams/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-beams/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-beams/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-beams/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-beams/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-beams/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-beams/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-beams/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-beams/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-beams/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-beams/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-beams/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-beams/blob/main/cobol/README.md)

## In plain words

A beam is a long, stiff bar that carries weight, like a joist under a floor or a shelf on a wall. When a weight sits on a beam, the beam bends a little. This library tells you how much it bends and how hard the beam and its supports work. You give it the length of the beam, how it is held and what weight it carries. It gives back numbers that you can check against a limit.

This is the Fortran module `ricemath_beams`. It calls the C library of ricemath-beams through `iso_c_binding`. The names and the order of the inputs are the same as in C.

## Install

You need `gfortran`, [fpm](https://fpm.fortran-lang.org) (the Fortran package manager) and Rust (`cargo`) 1.85 or later.

1. Get the source and build the C library:

```sh
git clone https://github.com/ricemath/ricemath-beams
cd ricemath-beams
cargo build --release -p ricemath-beams-capi
```

2. In the `fpm.toml` of your program, add the module:

```toml
[dependencies]
ricemath_beams = { path = "../ricemath-beams/fortran" }
```

3. Run your program. Tell the linker and the system where the C library is:

```sh
export RM_LIB="$PWD/../ricemath-beams/target/release"
export LD_LIBRARY_PATH="$RM_LIB"
fpm run --link-flag "-L$RM_LIB"
```

These commands are for Linux.

## Example

This program uses a 6 m beam on two supports with an even load of 10 kN/m. Then it asks for a place that is outside a beam, to show an error.

```fortran
! A 6 m beam on two supports with an even load of 10 kN/m.
program beam_example
  use, intrinsic :: iso_c_binding
  use ricemath_beams
  implicit none
  type(rm_beams_beam) :: beam
  type(rm_beams_extremes_t) :: peak
  type(rm_beams_error_detail) :: detail
  real(c_double) :: force
  integer(c_int32_t) :: status

  beam = rm_beams_beam(RM_BEAMS_SIMPLE_UNIFORM, [6.0_c_double, 10.0_c_double, 0.0_c_double, &
                                                 0.0_c_double])
  status = rm_beams_extremes(beam, 210.0e6_c_double, 8.0e-5_c_double, peak, detail)
  if (status /= RM_BEAMS_OK) error stop 'extremes failed'
  print '(a, f0.1, a, f0.1, a)', 'moment ', peak%moment_value, ' kN m at ', peak%moment_x, ' m'
  print '(a, f8.5, a, f0.1, a)', 'deflection ', peak%deflection_value, ' m at ', &
      peak%deflection_x, ' m'

  ! The position 12 is outside the span of 10.
  status = rm_beams_influence_reaction_a(10.0_c_double, 12.0_c_double, force, detail)
  if (status /= RM_BEAMS_OK) then
    print '(5a)', 'error: ', rm_beams_text(rm_beams_error_kind_name(status)), ': ', &
        rm_beams_chars(detail%field), ': ' // rm_beams_chars(detail%reason)
  end if
end program beam_example
```

To run it from the folder `ricemath-beams/fortran`:

```sh
export LD_LIBRARY_PATH="$PWD/../target/release"
fpm run --example beam_example --link-flag "-L$PWD/../target/release"
```

It prints:

```text
moment 45.0 kN m at 3.0 m
deflection -0.01004 m at 3.0 m
error: invalid_input: load_x: must be finite and inside the beam
```

## How to read an error

Each computing function gives back a status. `RM_BEAMS_OK` (0) is success. Any other value is an error, and the output is not changed. The program does not stop; check the status before you use a result.

- `rm_beams_error_kind(status)` gives the kind: `RM_BEAMS_INVALID_INPUT`, `RM_BEAMS_LENGTH_MISMATCH`, `RM_BEAMS_NO_VALUE`, `RM_BEAMS_NULL_POINTER`, `RM_BEAMS_PANIC` (a fault inside the library) or `RM_BEAMS_UNKNOWN_ERROR`.
- `rm_beams_text(rm_beams_error_kind_name(status))` gives the name of the kind as text.
- The last argument, `detail`, is optional. Give an `rm_beams_error_detail` to learn more. `rm_beams_chars(detail%field)` is the name of the wrong input, and `rm_beams_chars(detail%reason)` says what is wrong.

## Functions

The library has no units. Use one set of units for all inputs. Positive forces act downward. Positive applied couples act clockwise. A positive bending moment sags. A positive deflection is upward. Support forces are positive upward. Positions are measured from the left end.

Numbers are `real(c_double)`. Counts are `integer(c_size_t)`. Each computing function also has a single precision form with `_f32` at the end of its name, with `real(c_float)` numbers and types that end in `_f32` (for results, `rm_beams_reactions_f32_t` and `rm_beams_extremes_f32_t`).

Other functions give text: `rm_beams_version()`, `rm_beams_status_name(kind)` and `rm_beams_kind_name(beam_kind)`. Read the text with `rm_beams_text`.

## Whole-beam check

`rm_beams_beam_check(length, case_kind, a, load, e, i, extreme_fibre, out, detail)`
returns a status and fills `type(rm_beams_beam_check_t)` on success only. `detail` is optional.
Cases 0/1 are simple supports, 2/3 cantilever, 4/5 fixed and 6/7 propped;
even codes take a point force at `a`, odd codes take a uniform load and ignore `a`.
The result contains reactions, largest shear, moment and deflection extremes, stress,
and `span_ratio`. Read the ratio only when `has_span_ratio` is nonzero; zero deflection
has no ratio. The output stays unchanged on error.

## Beam types

### SimplePoint

**In plain words:** Answers: what happens in a beam that rests on two supports, with one heavy weight on it? Use it for a plank on two blocks with one load.

**Call:** `rm_beams_beam` with kind `RM_BEAMS_SIMPLE_POINT` and `args` in the order span, a, p. Fill the unused items of the four with 0.

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `a`: where the force acts. Measured from the left end. From 0 up to the span (or length), finite.
- `p`: the force, in force units. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value of type `rm_beams_beam`. Use it with `rm_beams_reactions`, `rm_beams_at` and `rm_beams_extremes`.

### SimpleUniform

**In plain words:** Answers: what happens in a beam on two supports when a load is spread evenly along its whole length? Use it for a floor joist that carries a floor.

**Call:** `rm_beams_beam` with kind `RM_BEAMS_SIMPLE_UNIFORM` and `args` in the order span, w. Fill the unused items of the four with 0.

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `w`: the load for each unit of length, in force per length. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value of type `rm_beams_beam`. Use it with `rm_beams_reactions`, `rm_beams_at` and `rm_beams_extremes`.

### SimplePartialUniform

**In plain words:** Answers: what happens in a beam on two supports when an even load covers only a part of it? Use it for a pile of bricks that lies on a part of a plank.

**Call:** `rm_beams_beam` with kind `RM_BEAMS_SIMPLE_PARTIAL_UNIFORM` and `args` in the order span, a1, a2, w. Fill the unused items of the four with 0.

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `a1` and `a2`: where the load starts and ends, measured from the left end. They must satisfy 0 <= a1 < a2 <= span. Finite.
- `w`: the load for each unit of length, in force per length. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value of type `rm_beams_beam`. Use it with `rm_beams_reactions`, `rm_beams_at` and `rm_beams_extremes`.

### SimpleTriangular

**In plain words:** Answers: what happens in a beam on two supports when the load grows in a straight line from zero at the left support to a peak at the right support? Use it for water that pushes on a sloping beam.

**Call:** `rm_beams_beam` with kind `RM_BEAMS_SIMPLE_TRIANGULAR` and `args` in the order span, w. Fill the unused items of the four with 0.

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `w`: the load at the right support, in force per length. Positive means down. It is the peak, not the average and not the total. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value of type `rm_beams_beam`. Use it with `rm_beams_reactions`, `rm_beams_at` and `rm_beams_extremes`.

### SimpleCouple

**In plain words:** Answers: what happens in a beam on two supports when a pure twist (a couple) acts at one point? Use it for a bracket that twists the beam.

**Call:** `rm_beams_beam` with kind `RM_BEAMS_SIMPLE_COUPLE` and `args` in the order span, a, m. Fill the unused items of the four with 0.

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `a`: where the couple acts. Measured from the left end. From 0 up to the span (or length), finite.
- `m`: the couple, in force times length. Positive means clockwise. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value of type `rm_beams_beam`. Use it with `rm_beams_reactions`, `rm_beams_at` and `rm_beams_extremes`.

### SimpleEndMoments

**In plain words:** Answers: what happens in a beam on two supports when the two ends are pushed by given bending moments and nothing else loads the beam? Use it when a joint at each end holds a known bending moment.

**Call:** `rm_beams_beam` with kind `RM_BEAMS_SIMPLE_END_MOMENTS` and `args` in the order span, ma, mb. Fill the unused items of the four with 0.

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `ma` and `mb`: the bending moments at the left and right end, in force times length. Positive means the beam sags. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value of type `rm_beams_beam`. Use it with `rm_beams_reactions`, `rm_beams_at` and `rm_beams_extremes`.

### CantileverPoint

**In plain words:** Answers: what happens in a beam that is built into a wall at one end, with one weight on it? Use it for a shelf bracket with one load.

**Call:** `rm_beams_beam` with kind `RM_BEAMS_CANTILEVER_POINT` and `args` in the order length, a, p. Fill the unused items of the four with 0.

**Inputs:**
- `length`: length of the beam from the wall to the free end. Above 0, finite.
- `a`: where the force acts, measured from the wall (the fixed end). From 0 up to the length, finite.
- `p`: the force, in force units. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value of type `rm_beams_beam`. Use it with `rm_beams_reactions`, `rm_beams_at` and `rm_beams_extremes`.

### CantileverUniform

**In plain words:** Answers: what happens in a beam built into a wall when an even load covers its whole length? Use it for a balcony slab that carries its own weight.

**Call:** `rm_beams_beam` with kind `RM_BEAMS_CANTILEVER_UNIFORM` and `args` in the order length, w. Fill the unused items of the four with 0.

**Inputs:**
- `length`: length of the beam. Above 0, finite.
- `w`: the load for each unit of length, in force per length. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value of type `rm_beams_beam`. Use it with `rm_beams_reactions`, `rm_beams_at` and `rm_beams_extremes`.

### CantileverEndCouple

**In plain words:** Answers: what happens in a beam built into a wall when a twist (a couple) acts at the free end? Use it for a lever that you turn at its tip.

**Call:** `rm_beams_beam` with kind `RM_BEAMS_CANTILEVER_END_COUPLE` and `args` in the order length, m. Fill the unused items of the four with 0.

**Inputs:**
- `length`: length of the beam. Above 0, finite.
- `m`: the couple at the free end, in force times length. Positive means clockwise. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value of type `rm_beams_beam`. Use it with `rm_beams_reactions`, `rm_beams_at` and `rm_beams_extremes`.

### CantileverPartialUniform

**In plain words:** Answers: what happens in a beam built into a wall when an even load covers only a part of it? Use it for a shelf with books on the middle part.

**Call:** `rm_beams_beam` with kind `RM_BEAMS_CANTILEVER_PARTIAL_UNIFORM` and `args` in the order length, a1, a2, w. Fill the unused items of the four with 0.

**Inputs:**
- `length`: length of the beam. Above 0, finite.
- `a1` and `a2`: where the load starts and ends, measured from the wall. They must satisfy 0 <= a1 < a2 <= length. `a2` is a position, not a width. Finite.
- `w`: the load for each unit of length, in force per length. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value of type `rm_beams_beam`. Use it with `rm_beams_reactions`, `rm_beams_at` and `rm_beams_extremes`.

### CantileverTriangular

**In plain words:** Answers: what happens in a beam built into a wall when the load is largest at the wall and falls in a straight line to zero at the free end? Use it for loose soil that leans on a short wall.

**Call:** `rm_beams_beam` with kind `RM_BEAMS_CANTILEVER_TRIANGULAR` and `args` in the order length, w. Fill the unused items of the four with 0.

**Inputs:**
- `length`: length of the beam. Above 0, finite.
- `w`: the load at the wall, in force per length. Positive means down. It is the peak, not the total. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value of type `rm_beams_beam`. Use it with `rm_beams_reactions`, `rm_beams_at` and `rm_beams_extremes`.

### FixedPoint

**In plain words:** Answers: what happens in a beam that is held firmly at both ends, with one weight on it? Use it for a beam that is cast into two walls.

**Call:** `rm_beams_beam` with kind `RM_BEAMS_FIXED_POINT` and `args` in the order span, a, p. Fill the unused items of the four with 0.

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `a`: where the force acts. Measured from the left end. From 0 up to the span (or length), finite.
- `p`: the force, in force units. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value of type `rm_beams_beam`. Use it with `rm_beams_reactions`, `rm_beams_at` and `rm_beams_extremes`.

### FixedUniform

**In plain words:** Answers: what happens in a beam that is held firmly at both ends when an even load covers it? Use it for a slab that is cast into two walls.

**Call:** `rm_beams_beam` with kind `RM_BEAMS_FIXED_UNIFORM` and `args` in the order span, w. Fill the unused items of the four with 0.

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `w`: the load for each unit of length, in force per length. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value of type `rm_beams_beam`. Use it with `rm_beams_reactions`, `rm_beams_at` and `rm_beams_extremes`.

### ProppedPoint

**In plain words:** Answers: what happens in a beam that is built into a wall at the left and rests on a support at the right, with one weight on it? Use it for a beam with a post under its far end.

**Call:** `rm_beams_beam` with kind `RM_BEAMS_PROPPED_POINT` and `args` in the order span, a, p. Fill the unused items of the four with 0.

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `a`: where the force acts. Measured from the left end. From 0 up to the span (or length), finite.
- `p`: the force, in force units. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value of type `rm_beams_beam`. Use it with `rm_beams_reactions`, `rm_beams_at` and `rm_beams_extremes`.

### ProppedUniform

**In plain words:** Answers: what happens in a beam that is built into a wall at the left and rests on a support at the right when an even load covers it? Use it for a floor beam with a post at one end.

**Call:** `rm_beams_beam` with kind `RM_BEAMS_PROPPED_UNIFORM` and `args` in the order span, w. Fill the unused items of the four with 0.

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `w`: the load for each unit of length, in force per length. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value of type `rm_beams_beam`. Use it with `rm_beams_reactions`, `rm_beams_at` and `rm_beams_extremes`.

### OverhangPoint

**In plain words:** Answers: what happens in a beam that rests on two supports and reaches past the right one, with one weight at the tip? Use it for a diving board with a person at the end.

**Call:** `rm_beams_beam` with kind `RM_BEAMS_OVERHANG_POINT` and `args` in the order span, overhang, p. Fill the unused items of the four with 0.

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `overhang`: how far the beam reaches past the right support. Above 0, finite. It is not the total length.
- `p`: the force at the tip, in force units. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value of type `rm_beams_beam`. Use it with `rm_beams_reactions`, `rm_beams_at` and `rm_beams_extremes`.

### OverhangUniform

**In plain words:** Answers: what happens in a beam that rests on two supports and reaches past the right one, when an even load covers the whole beam? Use it for a roof beam that sticks out over a porch.

**Call:** `rm_beams_beam` with kind `RM_BEAMS_OVERHANG_UNIFORM` and `args` in the order span, overhang, w. Fill the unused items of the four with 0.

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `overhang`: how far the beam reaches past the right support. Above 0, finite.
- `w`: the load for each unit of length, in force per length. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value of type `rm_beams_beam`. Use it with `rm_beams_reactions`, `rm_beams_at` and `rm_beams_extremes`.

### LoadedBeam

**In plain words:** Answers: what happens in a beam that carries many loads at the same time? Use it when one load type is not enough. It adds the effect of each load.

**Call:** `rm_beams_loaded_reactions`, `rm_beams_loaded_at` or `rm_beams_loaded_extremes` with an `rm_beams_loaded_beam`.

**Inputs:**
- `length`: length of the beam. Above 0, finite.
- `supports`: how the beam is held. One of `RM_BEAMS_SIMPLE_SIMPLE` (two simple supports), `RM_BEAMS_FIXED_FREE` (a cantilever), `RM_BEAMS_FIXED_FIXED` (fixed at both ends) or `RM_BEAMS_FIXED_SIMPLE` (a propped cantilever).
- `loads` and `count`: `c_loc` of an array of `rm_beams_load` with the `target` attribute, and its size. A load has a `kind` and four `args`: `RM_BEAMS_LOAD_POINT` {position, force}, `RM_BEAMS_LOAD_COUPLE` {position, twist} or `RM_BEAMS_LOAD_DISTRIBUTED` {start, end, load at the start, load at the end}. All positions are from 0 up to the length. The end of a distributed load must be above its start. All numbers are finite.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** The reactions, the values at one place, or the largest values.

## Reading the results of a beam

### reactions

**In plain words:** Answers: how hard does each support push or hold the beam? Use it to size a post or a bolt.

**Call:** `status = rm_beams_reactions(beam, out, detail)`

**Inputs:**
- No inputs besides the beam.

**Result:** `out` is an `rm_beams_reactions_t`: `force_a` and `force_b` (force, positive means up) and `moment_a` and `moment_b` (force times length, the holding moments of fixed ends; 0 for simple supports).

### at

**In plain words:** Answers: what are shear, bending moment, slope and deflection at one place of the beam? Use it to draw a diagram.

**Call:** `status = rm_beams_at(beam, x, e, i, out, detail)`

**Inputs:**
- `x`: the place, from 0 up to the length of the beam, finite.
- `e`: modulus of elasticity (stiffness of the material). Above 0, finite.
- `i`: second moment of area (stiffness of the cross-section shape). Above 0, finite.

**Result:** `out` is an `rm_beams_response`: `shear` (force), `moment` (force times length), `slope` (radians) and `deflection` (length). A downward load gives a negative deflection.

### extremes

**In plain words:** Answers: what is the largest bending moment, and the largest bend, of this beam, and where are they? Types that have an exact form give it directly.

**Call:** `status = rm_beams_extremes(beam, e, i, out, detail)`

**Inputs:**
- `e`: modulus of elasticity. Above 0, finite.
- `i`: second moment of area. Above 0, finite.

**Result:** `out` is an `rm_beams_extremes_t`: `moment_value` at `moment_x` and `deflection_value` at `deflection_x`.

### search_extremes

**In plain words:** Answers: where is the bending moment largest, and where does the beam bend most? Use it for a beam type that has no exact answer.

**Call:** `status = rm_beams_search_extremes(beam, e, i, couples, count, out, detail)`

**Inputs:**
- `beam`: any beam value of this library.
- `e`: modulus of elasticity (stiffness of the material). Above 0, finite.
- `i`: second moment of area (stiffness of the cross-section shape). Above 0, finite.
- `couples`: the positions of all couples on the beam, each from 0 up to the length of the beam. Use an empty list when there are none. If you leave one out, the search can miss a peak.

**Result:** `out` is an `rm_beams_extremes_t`: `moment_value` at `moment_x` and `deflection_value` at `deflection_x`.

## Influence lines (one unit force that moves along the beam)

### influence_reaction_a

**In plain words:** Answers: how much of a moving weight does the left support carry? You get a number for each place of the weight. Multiply it by the weight.

**Call:** `status = rm_beams_influence_reaction_a(span, load_x, out, detail)`

**Inputs:**
- `span`: length of the simple span. Above 0, finite.
- `load_x`: where the unit force is, measured from the left support. From 0 up to the span.

**Result:** The force at the left support for one unit force.

### influence_reaction_b

**In plain words:** Answers: how much of a moving weight does the right support carry? You get a number for each place of the weight. Multiply it by the weight.

**Call:** `status = rm_beams_influence_reaction_b(span, load_x, out, detail)`

**Inputs:**
- `span`: length of the simple span. Above 0, finite.
- `load_x`: where the unit force is, measured from the left support (not from the right one). From 0 up to the span.

**Result:** The force at the right support for one unit force.

### influence_shear

**In plain words:** Answers: how much shear (the sideways cutting force) does a moving weight cause at one chosen section of the beam? Multiply the result by the weight.

**Call:** `status = rm_beams_influence_shear(span, section, load_x, out, detail)`

**Inputs:**
- `span`: length of the simple span. Above 0, finite.
- `section`: the place that you look at, measured from the left support. From 0 up to the span.
- `load_x`: where the unit force is, measured from the left support. From 0 up to the span. Give `section` first, then `load_x`.

**Result:** The shear at the section for one unit force.

### influence_moment

**In plain words:** Answers: how much bending moment does a moving weight cause at one chosen section of the beam? Multiply the result by the weight.

**Call:** `status = rm_beams_influence_moment(span, section, load_x, out, detail)`

**Inputs:**
- `span`: length of the simple span. Above 0, finite.
- `section`: the place that you look at, measured from the left support. From 0 up to the span.
- `load_x`: where the unit force is, measured from the left support. From 0 up to the span. Give `section` first, then `load_x`.

**Result:** The bending moment at the section for one unit force, in units of length.

### influence_deflection

**In plain words:** Answers: how far does the beam bend at one chosen section when a moving weight stands at a given place? Multiply the result by the weight.

**Call:** `status = rm_beams_influence_deflection(span, section, load_x, e, i, out, detail)`

**Inputs:**
- `span`: length of the simple span. Above 0, finite.
- `section`: the place that you look at, from the left support. From 0 up to the span.
- `load_x`: where the unit force is, from the left support. From 0 up to the span.
- `e`: modulus of elasticity (force per area). Above 0, finite.
- `i`: second moment of area (length to the 4th power). Above 0, finite.

**Result:** The deflection at the section for one unit force (length). A downward force gives a negative value.

### influence_slope

**In plain words:** Answers: how much is the beam tilted at one chosen section when a moving weight stands at a given place? Multiply the result by the weight.

**Call:** `status = rm_beams_influence_slope(span, section, load_x, e, i, out, detail)`

**Inputs:**
- `span`: length of the simple span. Above 0, finite.
- `section`: the place that you look at, from the left support. From 0 up to the span.
- `load_x`: where the unit force is, from the left support. From 0 up to the span.
- `e`: modulus of elasticity (force per area). Above 0, finite.
- `i`: second moment of area (length to the 4th power). Above 0, finite.

**Result:** The slope at the section for one unit force (radians).

## Moving loads and continuous beams

### moving_max_moment_at

**In plain words:** Answers: what is the largest bending moment at one chosen section when a train of wheel loads drives over a beam? Use it to check one place of a bridge.

**Call:** `status = rm_beams_moving_max_moment_at(span, section, axles, axle_count, spacings, spacing_count, out, detail)`

**Inputs:**
- `span`: length of the simple span. Above 0, finite.
- `section`: the place that you look at, measured from the left support. From 0 up to the span.
- `axles`: the forces of the axles, front axle first. At least one axle. Each is 0 or more, finite.
- `spacings`: the distances between neighbouring axles. One fewer than the axles. Each is above 0, finite. They are not positions.

**Result:** `out` is an `rm_beams_moving_moment`: the largest `value` (force times length), its `section` and the position of the first axle (`front`).

### moving_max_moment

**In plain words:** Answers: what is the largest bending moment anywhere in the beam when a train of wheel loads drives over it, and where is it? The answer is not always at the middle.

**Call:** `status = rm_beams_moving_max_moment(span, axles, axle_count, spacings, spacing_count, out, detail)`

**Inputs:**
- `span`: length of the simple span. Above 0, finite.
- `axles`: the forces of the axles, front axle first. At least one axle. Each is 0 or more, finite.
- `spacings`: the distances between neighbouring axles. One fewer than the axles. Each is above 0, finite. They are not positions.

**Result:** `out` is an `rm_beams_moving_moment`: the largest `value` (force times length), its `section` and the position of the first axle (`front`).

### continuous_span_ends

**In plain words:** Answers: what bending moments and shear forces act at the supports of a beam that lies over three or more supports? Use it for a floor beam that rests on several walls.

**Call:** `status = rm_beams_continuous_span_ends(spans, n, out, detail)`

**Inputs:**
- `spans` and `n`: an array of `rm_beams_span_load`, one for each span, and its size. Each has `length` (above 0), `w` (even load for each unit of length, positive down), `p` (one point force, positive down, 0 for none) and `a` (where `p` acts, from the left support of that span, from 0 up to `length`). All finite. The outer two supports are simple. From 1 to 16 spans.

**Result:** `out` is an array of `n` `rm_beams_span_ends`: the bending moments (force times length) and shear forces at the left and right ends of each span.

### continuous_at

**In plain words:** Answers: what are shear, moment, slope and deflection at one place of a beam over several supports?

**Call:** `status = rm_beams_continuous_at(spans, n, span, x, e, i, out, detail)`

**Inputs:**
- `spans` and `n`: an array of `rm_beams_span_load`, one for each span, and its size. Each has `length` (above 0), `w` (even load for each unit of length, positive down), `p` (one point force, positive down, 0 for none) and `a` (where `p` acts, from the left support of that span, from 0 up to `length`). All finite. The outer two supports are simple. From 1 to 16 spans.
- `span`: the number of the span, counted from 0.
- `x`: the place, measured from the left support of that span. From 0 up to its length.
- `e`: modulus of elasticity. Above 0, finite.
- `i`: second moment of area. Above 0, finite.

**Result:** `out` is an `rm_beams_response`: shear, moment, slope and deflection.

### continuous_extremes

**In plain words:** Answers: where is each span of a beam over several supports bent the most?

**Call:** `status = rm_beams_continuous_extremes(spans, n, e, i, out, detail)`

**Inputs:** `spans` and `n` as for `continuous_span_ends`; `e` (modulus of elasticity) and `i` (second moment of area), both above 0.

**Result:** `out` is an array of `n` `rm_beams_extremes_t`, one for each span.

## Spans with different stiffness

### stiffness_solve

**In plain words:** Answers: what forces, moments and movements does a row of spans have at the ends of each span?

**Call:** `status = rm_beams_stiffness_solve(spans, n, supports, support_count, out, detail)`

**Inputs:**
- `spans` and `n`: an array of 1 to 16 `rm_beams_stiffness_span`. Each has `length`, `e`, `i`, and `loads` and `count` as for `LoadedBeam`. Positions are measured from the left end of the span.
- `supports` and `support_count`: `n` + 1 codes, each `RM_BEAMS_NODE_FREE`, `RM_BEAMS_NODE_PINNED` or `RM_BEAMS_NODE_FIXED`.

**Result:** `out` is an array of `n` `rm_beams_span_solution`: `force_a`, `force_b`, `moment_a`, `moment_b`, `deflection_a`, `slope_a`, `deflection_b` and `slope_b`.

### stiffness_at

**In plain words:** Answers: what are shear, moment, slope and deflection at one place of such a row of spans?

**Call:** `status = rm_beams_stiffness_at(spans, n, supports, support_count, span, x, out, detail)`

**Inputs:** As for `stiffness_solve`, and `span` (counted from 0) and `x` (from the left end of that span).

**Result:** `out` is an `rm_beams_response`.

Not in this language: ExactNumber, Fraction, length, influence_reaction_a_batch, influence_reaction_b_batch, influence_shear_batch, influence_moment_batch, BatchError, batch_kernel, beam_check

See [Numbers with an uncertainty](https://github.com/ricemath/ricemath-beams/blob/main/docs/guide/numbers-with-an-uncertainty.md) for plain and uncertain calls,
`near_limit` warnings, unavailable outputs and correlated inputs.

## Release notes

- Fortran module `ricemath_beams` 0.1.1: the first version, for the C library 0.1.1.

## Source

The source is in the [fortran folder](https://github.com/ricemath/ricemath-beams/tree/main/fortran).

## Numbers with uncertainty

Plain calls do not change. Use the same generic name with `measured(value, std_dev)`
for each input, in the order of the plain call:

```fortran
status = rm_beams_influence_moment(4.0_c_double, 1.0_c_double, 2.0_c_double, plain)
status = rm_beams_influence_moment(measured(4.0_c_double, 0.001_c_double), &
  measured(1.0_c_double, 0.002_c_double), measured(2.0_c_double, 0.003_c_double), result)
```

Declare `plain` as `real(c_double)` and `result` as `type(uncertain_value)`.
Check `status`, then read `result%value`, `%std_dev`, `%gradient` in input order,
and `note_text(result)`. The text names the input; `%note` zero means no warning.
A `near_limit` note retains success and the complete result. A jump leaves that
output unavailable (note kind 2); do not read its NaN value or deviation.
A single unavailable output returns an error. Named errors use the optional `detail`.

`measured_beam` holds the same `kind` and `args` as `rm_beams_beam`, with measured
arguments. Use it with `rm_beams_reactions`, `rm_beams_at` and `rm_beams_extremes`;
outputs are `uncertain_reactions`, `uncertain_at` and `uncertain_extremes`.
The supported kinds are 0, 1, 3, 5, 6, 7, 8, 10, 12 and 14 (kind 5 has no extremes).
Each output component has its own note. Partial jump failures leave the other
outputs available. The optional `correlation` matrix is in input order and defaults
to identity. A zero deviation is exact; invalid deviations name `std_dev`.
The `_f32` names use `measured_f32` and result types with `_f32`.
All measured calls use the C `_propagate` ABI; no new library is required.


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-beams/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-beams/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
