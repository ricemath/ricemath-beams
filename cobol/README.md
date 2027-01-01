# ricemath-beams for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-beams/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-beams/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-beams/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-beams/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-beams/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-beams/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-beams/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-beams/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-beams/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-beams/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-beams/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-beams/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-beams/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-beams/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-beams/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-beams/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-beams/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-beams/blob/main/cobol/README.md)

## In plain words

A beam is a long, stiff bar that carries weight, like a joist under a floor or a shelf on a wall. When a weight sits on a beam, the beam bends a little. This library tells you how much it bends and how hard the beam and its supports work. You give it the length of the beam, how it is held and what weight it carries. It gives back numbers that you can check against a limit.

For COBOL, you copy the files of the folder `cobol/copy` into your program. They hold the records and the paragraphs that call the C library of ricemath-beams. The names and the order of the inputs are the same as in C. Each C name has its underscores changed to hyphens.

## Install

You need GnuCOBOL (`cobc`) 3.2 or later, a C compiler and Rust (`cargo`) 1.85 or later.

1. Get the source and build the C library:

```sh
git clone https://github.com/ricemath/ricemath-beams
cd ricemath-beams
cargo build --release -p ricemath-beams-capi
```

2. Copy the books into your program with `copy "rm-types.cpy".` and `copy "rm-functions.cpy".` in `working-storage section`. Put `copy "rm-functions-calls.cpy".` at the end of the procedure division. For uncertain numbers, use `rm-uncertain.cpy` and `rm-uncertain-calls.cpy` the same way.

3. Compile with the free format and link the C library and the helper files. The helper `cobol/c/rm_cobol_f32.c` is needed for the single precision calls, because a COBOL call gives a float as a double. Run it with the folder of the library in the library path:

```sh
cobc -x -free -I cobol/copy cobol/example/loaded.cob cobol/tests/parse.c cobol/c/rm_cobol_f32.c \
    -I capi/include -L "$PWD/target/release" -lricemath_beams_capi -o loaded
LD_LIBRARY_PATH="$PWD/target/release" ./loaded
```

These commands are for Linux.

## Example

This program uses a 6 m beam on two simple supports with a point load of 10 kN, 2 m from the left end. Then it uses a beam of length 0, to show an error. It is the file `cobol/example/loaded.cob`.

```cobol
       >>source format free
*> A 6 m beam on two simple supports with a 10 kN point load 2 m from the left end.
identification division.
program-id. loaded-example.
data division.
working-storage section.
copy "rm-types.cpy".
copy "rm-functions.cpy".
01 shown pic -(5)9.99.
procedure division.
    move 6 to lb-length
    move 0 to lb-supports
    move 1 to lb-count
    set lb-loads to address of rm-fn-loads
    move 0 to fn-load-kind(1)
    move 2 to fn-load-arg(1, 1)
    move 10 to fn-load-arg(1, 2)
    perform rm-beams-loaded-reactions
    if rm-fn-status not = 0 move 1 to return-code stop run end-if
    compute shown rounded = react-force-a end-compute
    display "reaction at the left end:  " shown " kN" end-display
    compute shown rounded = react-force-b end-compute
    display "reaction at the right end: " shown " kN" end-display
    move 3 to rm-fn-x
    move 200 to rm-fn-e
    move 3 to rm-fn-i
    perform rm-beams-loaded-at
    if rm-fn-status not = 0 move 1 to return-code stop run end-if
    compute shown rounded = resp-moment end-compute
    display "moment at 3 m:             " shown " kN m" end-display
    *> A beam of length 0 is not valid. The status is not 0 and rm-field names the input.
    move 0 to lb-length
    perform rm-beams-loaded-reactions
    if rm-fn-status = 0 move 1 to return-code stop run end-if
    inspect rm-field converting x"00" to space
    inspect rm-reason converting x"00" to space
    display "error: " function trim(rm-field) ": " function trim(rm-reason) end-display
    goback.
copy "rm-functions-calls.cpy".
```

It prints:

```text
reaction at the left end:       6.67 kN
reaction at the right end:      3.33 kN
moment at 3 m:                 10.00 kN m
error: length: must be finite and greater than 0
```

## How to read an error

Each call gives back a status in `rm-fn-status` (or `rm-status-u` for the paragraphs that end in `-u`). The value 0 is success. Any other value is an error, and the result record is not changed. The program does not stop; check the status before you use a result.

- The kind of the error is the status modulo 256: 1 `invalid input`, 2 `length mismatch`, 3 `no value`, 4 `null pointer`, 5 `panic` (a fault inside the library, it does not cross the call) and 6 `unknown error`. The books have the names `rm-beams-invalid-input` and so on.
- The status divided by 256 is the number of the wrong argument plus 1, counted from 0 over all the C arguments.
- The record `rm-beams-error-detail` tells you more. `rm-field` is the name of the wrong input and `rm-reason` says what is wrong. Both are padded with zero bytes; the example shows how to change them to spaces.

## Library names

Perform `rm-beams-kind-name` after setting `rm-fn-kind` to a beam-kind number.
It uses `CALL STATIC "rm_beams_kind_name" USING BY VALUE rm-fn-kind RETURNING rm-fn-text`.
An unknown kind returns a null pointer. Perform `rm-beams-version` for the library version;
it uses `CALL STATIC "rm_beams_version" RETURNING rm-fn-text`.
Both return a pointer to a library-owned, zero-terminated string. Do not modify or free it.

## Functions

The library has no units. Use one set of units for all inputs. Positive forces act downward. Positive applied couples act clockwise. A positive bending moment sags. A positive deflection is upward. Support forces are positive upward. Positions are measured from the left end.

Numbers are `comp-2` (double precision). Each computing function also has a single precision form with `comp-1` records, with the names that end in `-f32`. Tables hold at most 16 items.

The beam kinds are chosen by number, in the record `rm-beams-beam`: the books `rm-status.cpy` give the names `rm-beams-simple-point` (0) to `rm-beams-overhang-uniform` (16). There is no separate constructor.

### SimplePoint

**In plain words:** Answers: what happens in a beam that rests on two supports, with one heavy weight on it? Use it for a plank on two blocks with one load.

**Call:** Move `rm-beams-simple-point` to `beam-kind` of `rm-beams-beam` and the arguments, in the order span, a, p, to `beam-arg(1)` to `beam-arg(4)`. Set the unused items to 0.

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `a`: where the force acts. Measured from the left end. From 0 up to the span (or length), finite.
- `p`: the force, in force units. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** The record `rm-beams-beam`. Use it with the calls `reactions`, `at` and `extremes` below.

### SimpleUniform

**In plain words:** Answers: what happens in a beam on two supports when a load is spread evenly along its whole length? Use it for a floor joist that carries a floor.

**Call:** Move `rm-beams-simple-uniform` to `beam-kind` of `rm-beams-beam` and the arguments, in the order span, w, to `beam-arg(1)` to `beam-arg(4)`. Set the unused items to 0.

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `w`: the load for each unit of length, in force per length. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** The record `rm-beams-beam`. Use it with the calls `reactions`, `at` and `extremes` below.

### SimplePartialUniform

**In plain words:** Answers: what happens in a beam on two supports when an even load covers only a part of it? Use it for a pile of bricks that lies on a part of a plank.

**Call:** Move `rm-beams-simple-partial-uniform` to `beam-kind` of `rm-beams-beam` and the arguments, in the order span, a1, a2, w, to `beam-arg(1)` to `beam-arg(4)`. Set the unused items to 0.

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `a1` and `a2`: where the load starts and ends, measured from the left end. They must satisfy 0 <= a1 < a2 <= span. Finite.
- `w`: the load for each unit of length, in force per length. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** The record `rm-beams-beam`. Use it with the calls `reactions`, `at` and `extremes` below.

### SimpleTriangular

**In plain words:** Answers: what happens in a beam on two supports when the load grows in a straight line from zero at the left support to a peak at the right support? Use it for water that pushes on a sloping beam.

**Call:** Move `rm-beams-simple-triangular` to `beam-kind` of `rm-beams-beam` and the arguments, in the order span, w, to `beam-arg(1)` to `beam-arg(4)`. Set the unused items to 0.

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `w`: the load at the right support, in force per length. Positive means down. It is the peak, not the average and not the total. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** The record `rm-beams-beam`. Use it with the calls `reactions`, `at` and `extremes` below.

### SimpleCouple

**In plain words:** Answers: what happens in a beam on two supports when a pure twist (a couple) acts at one point? Use it for a bracket that twists the beam.

**Call:** Move `rm-beams-simple-couple` to `beam-kind` of `rm-beams-beam` and the arguments, in the order span, a, m, to `beam-arg(1)` to `beam-arg(4)`. Set the unused items to 0.

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `a`: where the couple acts. Measured from the left end. From 0 up to the span (or length), finite.
- `m`: the couple, in force times length. Positive means clockwise. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** The record `rm-beams-beam`. Use it with the calls `reactions`, `at` and `extremes` below.

### SimpleEndMoments

**In plain words:** Answers: what happens in a beam on two supports when the two ends are pushed by given bending moments and nothing else loads the beam? Use it when a joint at each end holds a known bending moment.

**Call:** Move `rm-beams-simple-end-moments` to `beam-kind` of `rm-beams-beam` and the arguments, in the order span, ma, mb, to `beam-arg(1)` to `beam-arg(4)`. Set the unused items to 0.

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `ma` and `mb`: the bending moments at the left and right end, in force times length. Positive means the beam sags. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** The record `rm-beams-beam`. Use it with the calls `reactions`, `at` and `extremes` below.

### CantileverPoint

**In plain words:** Answers: what happens in a beam that is built into a wall at one end, with one weight on it? Use it for a shelf bracket with one load.

**Call:** Move `rm-beams-cantilever-point` to `beam-kind` of `rm-beams-beam` and the arguments, in the order length, a, p, to `beam-arg(1)` to `beam-arg(4)`. Set the unused items to 0.

**Inputs:**
- `length`: length of the beam from the wall to the free end. Above 0, finite.
- `a`: where the force acts, measured from the wall (the fixed end). From 0 up to the length, finite.
- `p`: the force, in force units. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** The record `rm-beams-beam`. Use it with the calls `reactions`, `at` and `extremes` below.

### CantileverUniform

**In plain words:** Answers: what happens in a beam built into a wall when an even load covers its whole length? Use it for a balcony slab that carries its own weight.

**Call:** Move `rm-beams-cantilever-uniform` to `beam-kind` of `rm-beams-beam` and the arguments, in the order length, w, to `beam-arg(1)` to `beam-arg(4)`. Set the unused items to 0.

**Inputs:**
- `length`: length of the beam. Above 0, finite.
- `w`: the load for each unit of length, in force per length. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** The record `rm-beams-beam`. Use it with the calls `reactions`, `at` and `extremes` below.

### CantileverEndCouple

**In plain words:** Answers: what happens in a beam built into a wall when a twist (a couple) acts at the free end? Use it for a lever that you turn at its tip.

**Call:** Move `rm-beams-cantilever-end-couple` to `beam-kind` of `rm-beams-beam` and the arguments, in the order length, m, to `beam-arg(1)` to `beam-arg(4)`. Set the unused items to 0.

**Inputs:**
- `length`: length of the beam. Above 0, finite.
- `m`: the couple at the free end, in force times length. Positive means clockwise. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** The record `rm-beams-beam`. Use it with the calls `reactions`, `at` and `extremes` below.

### CantileverPartialUniform

**In plain words:** Answers: what happens in a beam built into a wall when an even load covers only a part of it? Use it for a shelf with books on the middle part.

**Call:** Move `rm-beams-cantilever-partial-uniform` to `beam-kind` of `rm-beams-beam` and the arguments, in the order length, a1, a2, w, to `beam-arg(1)` to `beam-arg(4)`. Set the unused items to 0.

**Inputs:**
- `length`: length of the beam. Above 0, finite.
- `a1` and `a2`: where the load starts and ends, measured from the wall. They must satisfy 0 <= a1 < a2 <= length. `a2` is a position, not a width. Finite.
- `w`: the load for each unit of length, in force per length. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** The record `rm-beams-beam`. Use it with the calls `reactions`, `at` and `extremes` below.

### CantileverTriangular

**In plain words:** Answers: what happens in a beam built into a wall when the load is largest at the wall and falls in a straight line to zero at the free end? Use it for loose soil that leans on a short wall.

**Call:** Move `rm-beams-cantilever-triangular` to `beam-kind` of `rm-beams-beam` and the arguments, in the order length, w, to `beam-arg(1)` to `beam-arg(4)`. Set the unused items to 0.

**Inputs:**
- `length`: length of the beam. Above 0, finite.
- `w`: the load at the wall, in force per length. Positive means down. It is the peak, not the total. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** The record `rm-beams-beam`. Use it with the calls `reactions`, `at` and `extremes` below.

### FixedPoint

**In plain words:** Answers: what happens in a beam that is held firmly at both ends, with one weight on it? Use it for a beam that is cast into two walls.

**Call:** Move `rm-beams-fixed-point` to `beam-kind` of `rm-beams-beam` and the arguments, in the order span, a, p, to `beam-arg(1)` to `beam-arg(4)`. Set the unused items to 0.

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `a`: where the force acts. Measured from the left end. From 0 up to the span (or length), finite.
- `p`: the force, in force units. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** The record `rm-beams-beam`. Use it with the calls `reactions`, `at` and `extremes` below.

### FixedUniform

**In plain words:** Answers: what happens in a beam that is held firmly at both ends when an even load covers it? Use it for a slab that is cast into two walls.

**Call:** Move `rm-beams-fixed-uniform` to `beam-kind` of `rm-beams-beam` and the arguments, in the order span, w, to `beam-arg(1)` to `beam-arg(4)`. Set the unused items to 0.

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `w`: the load for each unit of length, in force per length. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** The record `rm-beams-beam`. Use it with the calls `reactions`, `at` and `extremes` below.

### ProppedPoint

**In plain words:** Answers: what happens in a beam that is built into a wall at the left and rests on a support at the right, with one weight on it? Use it for a beam with a post under its far end.

**Call:** Move `rm-beams-propped-point` to `beam-kind` of `rm-beams-beam` and the arguments, in the order span, a, p, to `beam-arg(1)` to `beam-arg(4)`. Set the unused items to 0.

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `a`: where the force acts. Measured from the left end. From 0 up to the span (or length), finite.
- `p`: the force, in force units. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** The record `rm-beams-beam`. Use it with the calls `reactions`, `at` and `extremes` below.

### ProppedUniform

**In plain words:** Answers: what happens in a beam that is built into a wall at the left and rests on a support at the right when an even load covers it? Use it for a floor beam with a post at one end.

**Call:** Move `rm-beams-propped-uniform` to `beam-kind` of `rm-beams-beam` and the arguments, in the order span, w, to `beam-arg(1)` to `beam-arg(4)`. Set the unused items to 0.

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `w`: the load for each unit of length, in force per length. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** The record `rm-beams-beam`. Use it with the calls `reactions`, `at` and `extremes` below.

### OverhangPoint

**In plain words:** Answers: what happens in a beam that rests on two supports and reaches past the right one, with one weight at the tip? Use it for a diving board with a person at the end.

**Call:** Move `rm-beams-overhang-point` to `beam-kind` of `rm-beams-beam` and the arguments, in the order span, overhang, p, to `beam-arg(1)` to `beam-arg(4)`. Set the unused items to 0.

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `overhang`: how far the beam reaches past the right support. Above 0, finite. It is not the total length.
- `p`: the force at the tip, in force units. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** The record `rm-beams-beam`. Use it with the calls `reactions`, `at` and `extremes` below.

### OverhangUniform

**In plain words:** Answers: what happens in a beam that rests on two supports and reaches past the right one, when an even load covers the whole beam? Use it for a roof beam that sticks out over a porch.

**Call:** Move `rm-beams-overhang-uniform` to `beam-kind` of `rm-beams-beam` and the arguments, in the order span, overhang, w, to `beam-arg(1)` to `beam-arg(4)`. Set the unused items to 0.

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `overhang`: how far the beam reaches past the right support. Above 0, finite.
- `w`: the load for each unit of length, in force per length. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** The record `rm-beams-beam`. Use it with the calls `reactions`, `at` and `extremes` below.

### LoadedBeam

**In plain words:** Answers: what happens in a beam that carries many loads at the same time? Use it when one load type is not enough. It adds the effect of each load.

**Call:** `perform rm-beams-loaded-reactions`, `rm-beams-loaded-at` or `rm-beams-loaded-extremes` (single precision: the same names with `-f32`) with `rm-beams-loaded-beam`. For `loaded-at`, set `rm-fn-x`, `rm-fn-e` and `rm-fn-i`; for `loaded-extremes`, set `rm-fn-e` and `rm-fn-i`.

**Inputs:**
- `length`: length of the beam. Above 0, finite.
- `supports`: move to `lb-supports` one of `rm-beams-simple-simple` (two simple supports), `rm-beams-fixed-free` (a cantilever), `rm-beams-fixed-fixed` (fixed at both ends) or `rm-beams-fixed-simple` (a propped cantilever).
- `loads` and `count`: the table `rm-fn-load` (up to 16 loads). Set `lb-loads` with `set lb-loads to address of rm-fn-loads` and move the number of loads to `lb-count`. A load has `fn-load-kind` and four `fn-load-arg`: `rm-beams-load-point` {position, force}, `rm-beams-load-couple` {position, twist} or `rm-beams-load-distributed` {start, end, load at the start, load at the end}. All positions are from 0 up to the length. The end of a distributed load must be above its start. All numbers are finite. The list may be empty.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** The reactions, the values at one place, or the largest values.

### reactions

**In plain words:** Answers: how hard does each support push or hold the beam? Use it to size a post or a bolt.

**Call:** `call static "rm_beams_reactions"` with the beam, `rm-beams-reactions` and `rm-beams-error-detail` BY REFERENCE. For the form with an uncertainty, `perform rm-beams-reactions-u`.

**Inputs:**
- No inputs besides the beam.

**Result:** `out` is an `rm-beams-reactions`: `force_a` and `force_b` (force, positive means up) and `moment_a` and `moment_b` (force times length, the holding moments of fixed ends; 0 for simple supports).

### at

**In plain words:** Answers: what are shear, bending moment, slope and deflection at one place of the beam? Use it to draw a diagram.

**Call:** `call static "rm_beams_at"` with the beam, then `x`, `e`, `i` BY VALUE, then `rm-beams-response` and `rm-beams-error-detail`. For the form with an uncertainty, `perform rm-beams-at-u`.

**Inputs:**
- `x`: the place, from 0 up to the length of the beam, finite.
- `e`: modulus of elasticity (stiffness of the material). Above 0, finite.
- `i`: second moment of area (stiffness of the cross-section shape). Above 0, finite.

**Result:** `out` is an `rm-beams-response`: `shear` (force), `moment` (force times length), `slope` (radians) and `deflection` (length). A downward load gives a negative deflection.

### extremes

**In plain words:** Answers: what is the largest bending moment, and the largest bend, of this beam, and where are they? Types that have an exact form give it directly.

**Call:** `call static "rm_beams_extremes"` with the beam, then `e`, `i` BY VALUE, then `rm-beams-extremes` and `rm-beams-error-detail`. For the form with an uncertainty, `perform rm-beams-extremes-u`.

**Inputs:**
- `e`: modulus of elasticity. Above 0, finite.
- `i`: second moment of area. Above 0, finite.

**Result:** `out` is an `rm-beams-extremes`: `moment_value` at `moment_x` and `deflection_value` at `deflection_x`.

### influence_reaction_a

**In plain words:** Answers: how much of a moving weight does the left support carry? You get a number for each place of the weight. Multiply it by the weight.

**Call:** `call static "rm_beams_influence_reaction_a"` with the numbers BY VALUE, then the result and `rm-beams-error-detail` BY REFERENCE. For the form with an uncertainty, `perform rm-beams-influence-reaction-a-u`.

**Inputs:**
- `span`: length of the simple span. Above 0, finite.
- `load_x`: where the unit force is, measured from the left support. From 0 up to the span.

**Result:** The force at the left support for one unit force.

### influence_reaction_b

**In plain words:** Answers: how much of a moving weight does the right support carry? You get a number for each place of the weight. Multiply it by the weight.

**Call:** `call static "rm_beams_influence_reaction_b"` with the numbers BY VALUE, then the result and `rm-beams-error-detail` BY REFERENCE. For the form with an uncertainty, `perform rm-beams-influence-reaction-b-u`.

**Inputs:**
- `span`: length of the simple span. Above 0, finite.
- `load_x`: where the unit force is, measured from the left support (not from the right one). From 0 up to the span.

**Result:** The force at the right support for one unit force.

### influence_shear

**In plain words:** Answers: how much shear (the sideways cutting force) does a moving weight cause at one chosen section of the beam? Multiply the result by the weight.

**Call:** `call static "rm_beams_influence_shear"` with the numbers BY VALUE, then the result and `rm-beams-error-detail` BY REFERENCE. For the form with an uncertainty, `perform rm-beams-influence-shear-u`.

**Inputs:**
- `span`: length of the simple span. Above 0, finite.
- `section`: the place that you look at, measured from the left support. From 0 up to the span.
- `load_x`: where the unit force is, measured from the left support. From 0 up to the span. Give `section` first, then `load_x`.

**Result:** The shear at the section for one unit force.

### influence_moment

**In plain words:** Answers: how much bending moment does a moving weight cause at one chosen section of the beam? Multiply the result by the weight.

**Call:** `call static "rm_beams_influence_moment"` with the numbers BY VALUE, then the result and `rm-beams-error-detail` BY REFERENCE. For the form with an uncertainty, `perform rm-beams-influence-moment-u`.

**Inputs:**
- `span`: length of the simple span. Above 0, finite.
- `section`: the place that you look at, measured from the left support. From 0 up to the span.
- `load_x`: where the unit force is, measured from the left support. From 0 up to the span. Give `section` first, then `load_x`.

**Result:** The bending moment at the section for one unit force, in units of length.

### influence_deflection

**In plain words:** Answers: how far does the beam bend at one chosen section when a moving weight stands at a given place? Multiply the result by the weight.

**Call:** `call static "rm_beams_influence_deflection"` with the numbers BY VALUE, then the result and `rm-beams-error-detail` BY REFERENCE. For the form with an uncertainty, `perform rm-beams-influence-deflection-u`.

**Inputs:**
- `span`: length of the simple span. Above 0, finite.
- `section`: the place that you look at, from the left support. From 0 up to the span.
- `load_x`: where the unit force is, from the left support. From 0 up to the span.
- `e`: modulus of elasticity (force per area). Above 0, finite.
- `i`: second moment of area (length to the 4th power). Above 0, finite.

**Result:** The deflection at the section for one unit force (length). A downward force gives a negative value.

### influence_slope

**In plain words:** Answers: how much is the beam tilted at one chosen section when a moving weight stands at a given place? Multiply the result by the weight.

**Call:** `call static "rm_beams_influence_slope"` with the numbers BY VALUE, then the result and `rm-beams-error-detail` BY REFERENCE. For the form with an uncertainty, `perform rm-beams-influence-slope-u`.

**Inputs:**
- `span`: length of the simple span. Above 0, finite.
- `section`: the place that you look at, from the left support. From 0 up to the span.
- `load_x`: where the unit force is, from the left support. From 0 up to the span.
- `e`: modulus of elasticity (force per area). Above 0, finite.
- `i`: second moment of area (length to the 4th power). Above 0, finite.

**Result:** The slope at the section for one unit force (radians).

### moving_max_moment_at

**In plain words:** Answers: what is the largest bending moment at one chosen section when a train of wheel loads drives over a beam? Use it to check one place of a bridge.

**Call:** `perform rm-beams-moving-max-moment-at` (single precision: `rm-beams-moving-max-moment-at-f32`). Set `rm-fn-length`, `rm-fn-section`, the table `fn-axle`, `rm-fn-axle-count`, the table `fn-spacing` and `rm-fn-spacing-count` first.

**Inputs:**
- `span`: length of the simple span. Above 0, finite.
- `section`: the place that you look at, measured from the left support. From 0 up to the span.
- `axles`: the forces of the axles, front axle first. At least one axle. Each is 0 or more, finite.
- `spacings`: the distances between neighbouring axles. One fewer than the axles. Each is above 0, finite. They are not positions.

**Result:** `out` is an `rm-beams-moving-moment`: the largest `value` (force times length), its `section` and the position of the first axle (`front`).

### moving_max_moment

**In plain words:** Answers: what is the largest bending moment anywhere in the beam when a train of wheel loads drives over it, and where is it? The answer is not always at the middle.

**Call:** `perform rm-beams-moving-max-moment` (single precision: `rm-beams-moving-max-moment-f32`). Set `rm-fn-length`, the table `fn-axle`, `rm-fn-axle-count`, the table `fn-spacing` and `rm-fn-spacing-count` first.

**Inputs:**
- `span`: length of the simple span. Above 0, finite.
- `axles`: the forces of the axles, front axle first. At least one axle. Each is 0 or more, finite.
- `spacings`: the distances between neighbouring axles. One fewer than the axles. Each is above 0, finite. They are not positions.

**Result:** `out` is an `rm-beams-moving-moment`: the largest `value` (force times length), its `section` and the position of the first axle (`front`).

### continuous_span_ends

**In plain words:** Answers: what bending moments and shear forces act at the supports of a beam that lies over three or more supports? Use it for a floor beam that rests on several walls.

**Call:** `perform rm-beams-continuous-span-ends` (single precision: `rm-beams-continuous-span-ends-f32`). Fill the table `rm-fn-span` and set `rm-fn-span-count` first.

**Inputs:**
- `spans` and `n`: the table `rm-fn-span` (one item for each span: `fn-span-length`, `fn-span-w`, `fn-span-p`, `fn-span-a`) and its size `rm-fn-span-count`. `fn-span-length` is above 0; `w` (even load for each unit of length, positive down), `p` (one point force, positive down, 0 for none) and `a` (where `p` acts, from the left support of that span, from 0 up to `length`). All finite. The outer two supports are simple. From 1 to 16 spans.

**Result:** `rm-fn-span-ends` is a table of `rm-fn-span-count` items (`fn-end-moment-left`, `fn-end-moment-right`, `fn-end-shear-left`, `fn-end-shear-right`): the bending moments (force times length) and shear forces at the left and right ends of each span.

### continuous_at

**In plain words:** Answers: what are shear, moment, slope and deflection at one place of a beam over several supports?

**Call:** `perform rm-beams-continuous-at` (single precision: `rm-beams-continuous-at-f32`). Fill the table `rm-fn-span`, then set `rm-fn-span-count`, `rm-fn-span-index`, `rm-fn-x`, `rm-fn-e` and `rm-fn-i`.

**Inputs:**
- `spans` and `n`: the table `rm-fn-span` (one item for each span: `fn-span-length`, `fn-span-w`, `fn-span-p`, `fn-span-a`) and its size `rm-fn-span-count`. `fn-span-length` is above 0; `w` (even load for each unit of length, positive down), `p` (one point force, positive down, 0 for none) and `a` (where `p` acts, from the left support of that span, from 0 up to `length`). All finite. The outer two supports are simple. From 1 to 16 spans.
- `span`: the number of the span, counted from 0.
- `x`: the place, measured from the left support of that span. From 0 up to its length.
- `e`: modulus of elasticity. Above 0, finite.
- `i`: second moment of area. Above 0, finite.

**Result:** `out` is an `rm-beams-response`: shear, moment, slope and deflection.

Not in this language: ExactNumber, Fraction, length, search_extremes, continuous_extremes, stiffness_solve, stiffness_at, influence_reaction_a_batch, influence_reaction_b_batch, influence_shear_batch, influence_moment_batch, BatchError, batch_kernel, beam_check

`length` is the field you set yourself. The four batch calls, `BatchError` and `batch_kernel` are for Rust. `search_extremes`, `continuous_extremes`, `stiffness_solve` and `stiffness_at` have no COBOL paragraph yet; call the C function with `call static` and the records of `rm-types.cpy`.

## Release notes

This is the first COBOL user page. The functions `loaded_reactions`, `loaded_at`, `loaded_extremes`, `moving_max_moment`, `moving_max_moment_at`, `continuous_span_ends` and `continuous_at` have paragraphs in `cobol/copy/rm-functions-calls.cpy`, in double and single precision. A test, `cobol/tests/functions_reference.cob`, compares each one with the reference files.

For plain and uncertain calls, see the [uncertainty guide](https://github.com/ricemath/ricemath-beams/blob/main/docs/guide/numbers-with-an-uncertainty.md). The example `cobol/example/uncertain.cob` shows the `-u` paragraphs.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-beams/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-beams/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
