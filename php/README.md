# ricemath-beams for PHP

**Languages:** [Rust](https://github.com/ricemath/ricemath-beams/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-beams/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-beams/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-beams/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-beams/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-beams/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-beams/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-beams/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-beams/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-beams/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-beams/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-beams/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-beams/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-beams/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-beams/blob/main/php/README.md) | [Swift (under construction)](https://github.com/ricemath/ricemath-beams/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-beams/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-beams/blob/main/cobol/README.md)

A beam is a long, stiff bar that carries weight, like a joist under a floor or a shelf on a wall. When a weight sits on a beam, the beam bends a little. This library tells you how much it bends and how hard the beam and its supports work. You give it the length of the beam, how it is held and what weight it carries. It gives back numbers that you can check against a limit. Engineers, builders, students and design programs use it. For example, give it a 4 metre beam on two supports with a weight of 10 kilonewtons in the middle (a kilonewton is a force of about 100 kilograms of weight). It answers that each support carries 5 kilonewtons.

This package gives the beam functions to PHP programs. It is a thin layer over the C library
`ricemath-beams-capi`. It uses the PHP FFI extension, so it needs no PHP extension of its own. The package is
`ricemath/beams`, the namespace is `RiceMath\Beams`, and it needs PHP 8.2 or later with `ext-ffi`.

## What it does

Each function calls the C function of the same name. Each function has a `F32` form that uses single precision.
A function that ends in `U` takes `Measured` values (a value and a standard deviation) and tells you how sure the result is.
All methods are static methods of the class `Beams`. The results are `readonly` objects with named fields.

## Install

The package is not on any package index. Build the C library from this repository, copy the `php/` folder into your
project, and use it as a Composer path repository. These commands build the C library:

```sh
cargo build --release -p ricemath-beams-capi
cp target/release/libricemath_beams_capi.so php/lib/
```

The file is `.dylib` on macOS and `ricemath_beams_capi.dll` on Windows. Then add this to the `composer.json` of your project:

```json
{
    "repositories": [{"type": "path", "url": "php"}],
    "require": {"ricemath/beams": "*"}
}
```

The loader looks for the C library in this order: the file named by the environment variable `RICEMATH_BEAMS_LIB`,
then the folder `php/lib/`, then the system search of the operating system. When it finds none, `BeamsException`
names each place that it tried.

### FFI settings

PHP gives FFI to command line programs when `ffi.enable` is `true` or `1`. For a web server, the default value
`preload` allows FFI only in a preloaded script. Choose one of two ways:

- Set `ffi.enable=1` in `php.ini`. Do this only when you trust all PHP code on the server.
- Keep `ffi.enable=preload`, and add `opcache.preload=/path/to/preload.php` to `php.ini`. The preload script
  must load the package: `require_once '/path/to/php/src/autoload.php';`. Call `RiceMath\Beams\Native::ffi()` there,
  so the library is open before the first request.

For a command line program, start PHP with `php -d ffi.enable=1 program.php`.

## Complete example

Save this as `example.php` in the root of a copy of this repository. Set `RICEMATH_BEAMS_LIB` to the C library
(or put the library in `php/lib/`), then run `php -d ffi.enable=1 example.php`.

```php
<?php

declare(strict_types=1);

require 'php/src/autoload.php';

use RiceMath\Beams\Beam;
use RiceMath\Beams\Beams;
use RiceMath\Beams\BeamsException;

$beam = new Beam(0, 4.0, 2.0, 10.0);
$result = Beams::reactions($beam);
echo 'left ', $result->forceA, ' kN, right ', $result->forceB, " kN\n";
try {
    Beams::influenceReactionA(4.0, -1.0);
} catch (BeamsException $e) {
    echo $e->kind->name, ': ', $e->field, ': ', $e->reason, "\n";
}
```

Output:

```text
left 5 kN, right 5 kN
InvalidInput: load_x: must be finite and inside the beam
```

## Inputs and results

Use one set of units. Lengths, positions and deflections have length units; forces and shear have force units;
moments have force times length units. `w` has force per length units, `e` has force per area units, and `i` has
length to the fourth power units. Slope is in radians. A positive load is down, a positive support force is up,
a positive moment sags, and a positive deflection is up.

`new Beam(kind, a0, a1, a2, a3)` and `new Load(kind, a0, a1, a2, a3)` hold the constructor arguments in the order below.
Leave unused arguments at zero. Construction stores values; the computing method checks them.

| kind | name | a0, a1, a2, a3 (unused trailing values are zero) |
|---|---|---|
| 0 | SimplePoint | span, a, p |
| 1 | SimpleUniform | span, w |
| 2 | SimplePartialUniform | span, a1, a2, w |
| 3 | SimpleTriangular | span, w |
| 4 | SimpleCouple | span, a, m |
| 5 | SimpleEndMoments | span, ma, mb |
| 6 | CantileverPoint | length, a, p |
| 7 | CantileverUniform | length, w |
| 8 | CantileverEndCouple | length, m |
| 9 | CantileverPartialUniform | length, a1, a2, w |
| 10 | CantileverTriangular | length, w |
| 11 | FixedPoint | span, a, p |
| 12 | FixedUniform | span, w |
| 13 | ProppedPoint | span, a, p |
| 14 | ProppedUniform | span, w |
| 15 | OverhangPoint | span, overhang, p |
| 16 | OverhangUniform | span, overhang, w |

A `Load` kind is 0 for a point force (`a, p`), 1 for a couple (`a, m`), or 2 for a straight distributed load
(`a1, a2, w1, w2`). `new LoadedBeam(length, supports, loads)` uses support codes 0 for simple-simple, 1 for
fixed-free, 2 for fixed-fixed and 3 for fixed-simple. `new SpanLoad(length, w, p, a)` holds an even load and one
point force. `new StiffnessSpan(length, e, i, loads)` holds one span of the general stiffness method. Node supports
are 0 free, 1 pinned and 2 fixed; a list of n spans needs n+1 nodes. Span indexes start at zero.

A `Reactions` has `forceA`, `forceB`, `momentA`, `momentB`. A `Response` has `shear`, `moment`, `slope`, `deflection`.
An `Extremes` has `momentValue`, `momentX`, `deflectionValue`, `deflectionX`. A `MovingMoment` has `value`,
`section`, `front`. A `SpanEnds` has `momentLeft`, `momentRight`, `shearLeft`, `shearRight`. A `SpanSolution` has
`forceA`, `forceB`, `momentA`, `momentB`, `deflectionA`, `slopeA`, `deflectionB`, `slopeB`.
The `F32` methods compute in single precision and return PHP floats, which hold the single precision value.

## How to read an error

A call that the library rejects throws `BeamsException`. The program goes on when you catch it. `$e->kind` is a case of
the enum `ErrorKind`: `InvalidInput`, `LengthMismatch`, `NoValue`, `NullPointer`, `Panic`, `UnknownError`,
`Unavailable`, `NonFinite`, or `LibraryNotFound` when no C library was found. `$e->field` is the name of the input
that was rejected, and `$e->reason` tells why. The other fields are `detailCode`, `set`, `expected`, `found`,
`index`, `expectedValue` and `foundValue`. The number `set` tells which numeric fields are valid: expected=1,
found=2, index=4, expectedValue=8 and foundValue=16. A count keeps the bits of the C 64-bit number in a PHP integer.
The complete example shows a handled error.

## How to read a result with a standard deviation

Call the method that ends in `U` and give each input as `new Measured(value, stdDev)`. The standard deviation has the
unit of its input. `Measured::exact(x)` is an exact input. The result is a `MeasuredOut`: `value` is the best number,
`stdDev` tells how far it may be from the true number, and `gradient` holds the partial derivatives for the
`Propagate` methods. `note` is 0 when there is nothing to report. A note names an input that is within 2 standard
deviations of its limit; the result is still complete, and `warning()` gives the text. If an output has a jump,
`isAvailable()` is false and `value` and `stdDev` are not a number (NaN).

```php
$plain = Beams::influenceReactionA(4.0, 2.0);
$sure = Beams::influenceReactionAU(new Measured(4.0, 0.001), new Measured(2.0, 0.002));
// $sure->value has the bits of $plain; $sure->stdDev and $sure->warning() tell how sure it is.
```

The methods `reactionsU`, `atU` and `extremesU` take a `new MeasuredBeam(kind, a0, a1, a2, a3)`. The `Propagate`
methods take lists of values and standard deviations, and a row-major correlation matrix or `null`.
There is no single precision form of an uncertain call; the reasons are in `docs/language-coverage.md`.

## PHP functions

Each C function has a PHP method, or a reason is in `docs/language-coverage.md`. The `F32` form and the forms with
`Measured` values share the line of the plain form. The table gives the inputs with their units and the result with its unit.

| Function | Inputs with units | Result with unit |
|---|---|---|
| `reactions()`, `reactionsF32()`, `reactionsU()`, `reactionsPropagate()` | beam (lengths in length units, forces in force units, moments in force times length) | `forceA`, `forceB` support forces (force units), `momentA`, `momentB` support moments (force times length) |
| `at()`, `atF32()`, `atU()`, `atPropagate()` | beam; place `x` (length); `e` (force per area); `i` (length to the fourth power) | `shear` (force), `moment` (force times length), `slope` (radians), `deflection` (length) |
| `extremes()`, `extremesF32()`, `extremesU()`, `extremesPropagate()` | beam; `e`; `i` | `momentValue` (force times length), `momentX` (length), `deflectionValue` (length), `deflectionX` (length) |
| `searchExtremes()`, `searchExtremesF32()` | beam; `e`; `i`; `couples` end moments (force times length) | same fields as `extremes` |
| `loadedReactions()`, `loadedReactionsF32()` | loaded beam: length, support code, list of loads | same fields as `reactions` |
| `loadedAt()`, `loadedAtF32()` | loaded beam; place `x`; `e`; `i` | same fields as `at` |
| `loadedExtremes()`, `loadedExtremesF32()` | loaded beam; `e`; `i` | same fields as `extremes` |
| `influenceReactionA()`, `influenceReactionAF32()`, `influenceReactionAU()`, `influenceReactionAPropagate()` | `span` (length); `loadX` place of the moving weight (length) | left support force for a weight of 1 (no unit; multiply by the weight) |
| `influenceReactionB()`, `influenceReactionBF32()`, `influenceReactionBU()`, `influenceReactionBPropagate()` | `span`; `loadX` (length) | right support force for a weight of 1 (no unit) |
| `influenceShear()`, `influenceShearF32()`, `influenceShearU()`, `influenceShearPropagate()` | `span`; `section` (length); `loadX` (length) | shear at the section for a weight of 1 (no unit) |
| `influenceMoment()`, `influenceMomentF32()`, `influenceMomentU()`, `influenceMomentPropagate()` | `span`; `section`; `loadX` (lengths) | bending moment at the section for a weight of 1 (length) |
| `influenceDeflection()`, `influenceDeflectionF32()`, `influenceDeflectionU()`, `influenceDeflectionPropagate()` | `span`; `section`; `loadX` (lengths); `e` (force per area); `i` (length to the fourth power) | deflection at the section for a weight of 1 (length per force) |
| `influenceSlope()`, `influenceSlopeF32()`, `influenceSlopeU()`, `influenceSlopePropagate()` | `span`; `section`; `loadX` (lengths); `e`; `i` | slope at the section for a weight of 1 (radians per force) |
| `stiffnessSolve()`, `stiffnessSolveF32()` | list of 1 to 16 `StiffnessSpan` (length, `e`, `i`, loads); list of n+1 node codes (0 free, 1 pinned, 2 fixed) | one `SpanSolution` for each span: `forceA`, `forceB` (force), `momentA`, `momentB` (force times length), `deflectionA`, `deflectionB` (length), `slopeA`, `slopeB` (radians) |
| `stiffnessAt()`, `stiffnessAtF32()` | spans; node codes; span index (from 0); place `x` in that span (length) | same fields as `at` |
| `movingMaxMomentAt()`, `movingMaxMomentAtF32()` | `span`; `section` (lengths); `axles` weights (force); `spacings` between axles (length) | `value` (force times length), `section` (length), `front` place of the front axle (length) |
| `movingMaxMoment()`, `movingMaxMomentF32()` | `span`; `axles` (force); `spacings` (length) | same fields as `movingMaxMomentAt` |
| `continuousSpanEnds()`, `continuousSpanEndsF32()` | list of 1 to 16 `SpanLoad` (length, even load `w` as force per length, point force `p`, its place `a`) | one `SpanEnds` for each span: `momentLeft`, `momentRight` (force times length), `shearLeft`, `shearRight` (force) |
| `continuousAt()`, `continuousAtF32()` | spans; span index; place `x`; `e`; `i` | same fields as `at` |
| `continuousExtremes()`, `continuousExtremesF32()` | spans; `e`; `i` | one `Extremes` for each span |
| `noteText()` | a note number (`MeasuredOut->note`) | text of the note (static text) |
| `errorKind()`, `errorKindName()`, `statusName()`, `kindName()`, `version()` | a return code, a status or a beam kind number; none for `version()` | kind number or name text; the version of the C library as text |

## Function guide

The beam names below select the kind in `Beam`. Functions use lowerCamelCase
in PHP, for example `moving_max_moment` is `movingMaxMoment`.

### SimplePoint

**In plain words:** Answers: what happens in a beam that rests on two supports, with one heavy weight on it? Use it for a plank on two blocks with one load.

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `a`: where the force acts. Measured from the left end. From 0 up to the span (or length), finite.
- `p`: the force, in force units. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value. Use `reactions`, `at` and `extremes` on it.

**It fails when:** It gives an error when an input is not a finite number, `span` is 0 or less, or `a` is outside the beam. The error names the input. Inputs are checked in the order of the argument list.

**Method:** Uses the standard textbook equations for a simply supported beam with one point force.

### SimpleUniform

**In plain words:** Answers: what happens in a beam on two supports when a load is spread evenly along its whole length? Use it for a floor joist that carries a floor.

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `w`: the load for each unit of length, in force per length. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value. Use `reactions`, `at` and `extremes` on it.

**It fails when:** It gives an error when an input is not a finite number, or `span` is 0 or less. The error names the input. Inputs are checked in the order of the argument list.

**Method:** Uses the standard textbook equations for a simply supported beam with an even load.

### SimplePartialUniform

**In plain words:** Answers: what happens in a beam on two supports when an even load covers only a part of it? Use it for a pile of bricks that lies on a part of a plank.

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `a1` and `a2`: where the load starts and ends, measured from the left end. They must satisfy 0 <= a1 < a2 <= span. Finite.
- `w`: the load for each unit of length, in force per length. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value. Use `reactions`, `at` and `extremes` on it.

**It fails when:** It gives an error when an input is not a finite number, `span` is 0 or less, a position is outside the beam, or `a2` is not greater than `a1`. The error names the input. Inputs are checked in the order of the argument list.

**Method:** Uses the standard textbook equations for a simply supported beam with an even load on a part of the span.

### SimpleTriangular

**In plain words:** Answers: what happens in a beam on two supports when the load grows in a straight line from zero at the left support to a peak at the right support? Use it for water that pushes on a sloping beam.

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `w`: the load at the right support, in force per length. Positive means down. It is the peak, not the average and not the total. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value. Use `reactions`, `at` and `extremes` on it.

**It fails when:** It gives an error when an input is not a finite number, or `span` is 0 or less. The error names the input. Inputs are checked in the order of the argument list.

**Method:** Uses the standard textbook equations for a simply supported beam with a triangular load.

### SimpleCouple

**In plain words:** Answers: what happens in a beam on two supports when a pure twist (a couple) acts at one point? Use it for a bracket that twists the beam.

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `a`: where the couple acts. Measured from the left end. From 0 up to the span (or length), finite.
- `m`: the couple, in force times length. Positive means clockwise. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value. Use `reactions`, `at` and `extremes` on it.

**It fails when:** It gives an error when an input is not a finite number, `span` is 0 or less, or `a` is outside the beam. The error names the input. Inputs are checked in the order of the argument list.

**Method:** Uses the standard textbook equations for a simply supported beam with one couple.

### SimpleEndMoments

**In plain words:** Answers: what happens in a beam on two supports when the two ends are pushed by given bending moments and nothing else loads the beam? Use it when a joint at each end holds a known bending moment.

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `ma` and `mb`: the bending moments at the left and right end, in force times length. Positive means the beam sags. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value. Use `reactions`, `at` and `extremes` on it.

**It fails when:** It gives an error when an input is not a finite number, or `span` is 0 or less. The error names the input. Inputs are checked in the order of the argument list.

**Method:** Uses the standard textbook equations for a simply supported beam with end moments.

### CantileverPoint

**In plain words:** Answers: what happens in a beam that is built into a wall at one end, with one weight on it? Use it for a shelf bracket with one load.

**Inputs:**
- `length`: length of the beam from the wall to the free end. Above 0, finite.
- `a`: where the force acts, measured from the wall (the fixed end). From 0 up to the length, finite.
- `p`: the force, in force units. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value. Use `reactions`, `at` and `extremes` on it.

**It fails when:** It gives an error when an input is not a finite number, `length` is 0 or less, or `a` is outside the beam. The error names the input. Inputs are checked in the order of the argument list.

**Method:** Uses the standard textbook equations for a cantilever with one point force.

### CantileverUniform

**In plain words:** Answers: what happens in a beam built into a wall when an even load covers its whole length? Use it for a balcony slab that carries its own weight.

**Inputs:**
- `length`: length of the beam. Above 0, finite.
- `w`: the load for each unit of length, in force per length. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value. Use `reactions`, `at` and `extremes` on it.

**It fails when:** It gives an error when an input is not a finite number, or `length` is 0 or less. The error names the input. Inputs are checked in the order of the argument list.

**Method:** Uses the standard textbook equations for a cantilever with an even load.

### CantileverEndCouple

**In plain words:** Answers: what happens in a beam built into a wall when a twist (a couple) acts at the free end? Use it for a lever that you turn at its tip.

**Inputs:**
- `length`: length of the beam. Above 0, finite.
- `m`: the couple at the free end, in force times length. Positive means clockwise. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value. Use `reactions`, `at` and `extremes` on it.

**It fails when:** It gives an error when an input is not a finite number, or `length` is 0 or less. The error names the input. Inputs are checked in the order of the argument list.

**Method:** Uses the standard textbook equations for a cantilever with an end couple.

### CantileverPartialUniform

**In plain words:** Answers: what happens in a beam built into a wall when an even load covers only a part of it? Use it for a shelf with books on the middle part.

**Inputs:**
- `length`: length of the beam. Above 0, finite.
- `a1` and `a2`: where the load starts and ends, measured from the wall. They must satisfy 0 <= a1 < a2 <= length. `a2` is a position, not a width. Finite.
- `w`: the load for each unit of length, in force per length. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value. Use `reactions`, `at` and `extremes` on it.

**It fails when:** It gives an error when an input is not a finite number, `length` is 0 or less, a position is outside the beam, or `a2` is not greater than `a1`. The error names the input. Inputs are checked in the order of the argument list.

**Method:** Uses the standard textbook equations for a cantilever with an even load on a part of it.

### CantileverTriangular

**In plain words:** Answers: what happens in a beam built into a wall when the load is largest at the wall and falls in a straight line to zero at the free end? Use it for loose soil that leans on a short wall.

**Inputs:**
- `length`: length of the beam. Above 0, finite.
- `w`: the load at the wall, in force per length. Positive means down. It is the peak, not the total. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value. Use `reactions`, `at` and `extremes` on it.

**It fails when:** It gives an error when an input is not a finite number, or `length` is 0 or less. The error names the input. Inputs are checked in the order of the argument list.

**Method:** Uses the standard textbook equations for a cantilever with a triangular load.

### FixedPoint

**In plain words:** Answers: what happens in a beam that is held firmly at both ends, with one weight on it? Use it for a beam that is cast into two walls.

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `a`: where the force acts. Measured from the left end. From 0 up to the span (or length), finite.
- `p`: the force, in force units. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value. Use `reactions`, `at` and `extremes` on it.

**It fails when:** It gives an error when an input is not a finite number, `span` is 0 or less, or `a` is outside the beam. The error names the input. Inputs are checked in the order of the argument list.

**Method:** Uses the standard textbook equations for a beam fixed at both ends with one point force.

### FixedUniform

**In plain words:** Answers: what happens in a beam that is held firmly at both ends when an even load covers it? Use it for a slab that is cast into two walls.

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `w`: the load for each unit of length, in force per length. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value. Use `reactions`, `at` and `extremes` on it.

**It fails when:** It gives an error when an input is not a finite number, or `span` is 0 or less. The error names the input. Inputs are checked in the order of the argument list.

**Method:** Uses the standard textbook equations for a beam fixed at both ends with an even load.

### ProppedPoint

**In plain words:** Answers: what happens in a beam that is built into a wall at the left and rests on a support at the right, with one weight on it? Use it for a beam with a post under its far end.

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `a`: where the force acts. Measured from the left end. From 0 up to the span (or length), finite.
- `p`: the force, in force units. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value. Use `reactions`, `at` and `extremes` on it.

**It fails when:** It gives an error when an input is not a finite number, `span` is 0 or less, or `a` is outside the beam. The error names the input. Inputs are checked in the order of the argument list.

**Method:** Uses the standard textbook equations for a propped cantilever with one point force.

### ProppedUniform

**In plain words:** Answers: what happens in a beam that is built into a wall at the left and rests on a support at the right when an even load covers it? Use it for a floor beam with a post at one end.

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `w`: the load for each unit of length, in force per length. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value. Use `reactions`, `at` and `extremes` on it.

**It fails when:** It gives an error when an input is not a finite number, or `span` is 0 or less. The error names the input. Inputs are checked in the order of the argument list.

**Method:** Uses the standard textbook equations for a propped cantilever with an even load.

### OverhangPoint

**In plain words:** Answers: what happens in a beam that rests on two supports and reaches past the right one, with one weight at the tip? Use it for a diving board with a person at the end.

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `overhang`: how far the beam reaches past the right support. Above 0, finite. It is not the total length.
- `p`: the force at the tip, in force units. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value. Use `reactions`, `at` and `extremes` on it.

**It fails when:** It gives an error when an input is not a finite number, `span` or `overhang` is 0 or less. The error names the input. Inputs are checked in the order of the argument list.

**Method:** Uses the standard textbook equations for a beam with one overhang and a force at its tip.

### OverhangUniform

**In plain words:** Answers: what happens in a beam that rests on two supports and reaches past the right one, when an even load covers the whole beam? Use it for a roof beam that sticks out over a porch.

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `overhang`: how far the beam reaches past the right support. Above 0, finite.
- `w`: the load for each unit of length, in force per length. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value. Use `reactions`, `at` and `extremes` on it.

**It fails when:** It gives an error when an input is not a finite number, `span` or `overhang` is 0 or less. The error names the input. Inputs are checked in the order of the argument list.

**Method:** Uses the standard textbook equations for a beam with one overhang and an even load. This type has no exact extremes, so use `search_extremes`.

### LoadedBeam

**In plain words:** Answers: what happens in a beam that carries many loads at the same time? Use it when one load type is not enough. It adds the effect of each load.

**Inputs:**
- `length`: length of the beam. Above 0, finite.
- `supports` (only for `LoadedBeam::new`): how the beam is held. One of `SimpleSimple` (two simple supports), `FixedFree` (a cantilever), `FixedFixed` (fixed at both ends) or `FixedSimple` (a propped cantilever).
- `loads`: a list of loads. Each one is a `Point` (force and position), a `Couple` (twist and position) or a `Distributed` load (start, end and the load at each of them). All positions are from 0 up to the length. For a `Distributed` load the end must be above the start. All numbers are finite. The list may be empty.
- Use one set of units for all inputs, for example metres and kilonewtons. `LoadedBeam::simple(length, loads)` makes a beam on two simple supports.

**Result:** A beam value. Use `reactions` and `at` on it. Use `search_extremes` for its largest values.

**It fails when:** It gives an error when `length` is not finite or is 0 or less; or a load number is not finite, a position is outside the beam, or a distributed load ends before it starts.

**Method:** Adds the effect of each load with the superposition rule: the effects of single loads add up.

### influence_reaction_a

**In plain words:** Answers: how much of a moving weight does the left support carry? You get a number for each place of the weight. Multiply it by the weight.

**Inputs:**
- `span`: length of the simple span. Above 0, finite.
- `load_x`: where the unit force is, measured from the left support. From 0 up to the span.

**Result:** A number for one unit force. 1 means the left support carries all of it.

**It fails when:** It gives an error when `span` is 0 or less or not finite; `load_x` is outside the span or not finite.

**Method:** Uses the statics of a simple span: the two supports share the force by the distance to the force.

### influence_reaction_b

**In plain words:** Answers: how much of a moving weight does the right support carry? You get a number for each place of the weight. Multiply it by the weight.

**Inputs:**
- `span`: length of the simple span. Above 0, finite.
- `load_x`: where the unit force is, measured from the left support (not from the right one). From 0 up to the span.

**Result:** A number for one unit force.

**It fails when:** It gives an error when `span` is 0 or less or not finite; `load_x` is outside the span or not finite.

**Method:** Uses the statics of a simple span: the two supports share the force by the distance to the force.

### influence_shear

**In plain words:** Answers: how much shear (the sideways cutting force) does a moving weight cause at one chosen section of the beam? Multiply the result by the weight.

**Inputs:**
- `span`: length of the simple span. Above 0, finite.
- `section`: the place that you look at, measured from the left support. From 0 up to the span.
- `load_x`: where the unit force is, measured from the left support. From 0 up to the span. Give `section` first, then `load_x`.

**Result:** The shear at the section for one unit force.

**It fails when:** It gives an error when `span` is 0 or less or not finite; `section` or `load_x` is outside the span or not finite.

**Method:** Uses the statics of a simple span: the shear is the left support force, less the unit force when it is left of the section.

### influence_moment

**In plain words:** Answers: how much bending moment does a moving weight cause at one chosen section of the beam? Multiply the result by the weight.

**Inputs:**
- `span`: length of the simple span. Above 0, finite.
- `section`: the place that you look at, measured from the left support. From 0 up to the span.
- `load_x`: where the unit force is, measured from the left support. From 0 up to the span. Give `section` first, then `load_x`.

**Result:** The bending moment at the section for one unit force, in length units.

**It fails when:** It gives an error when `span` is 0 or less or not finite; `section` or `load_x` is outside the span or not finite.

**Method:** Uses the statics of a simple span: the moment is the moment of the forces on one side of the section.

### moving_max_moment_at

**In plain words:** Answers: what is the largest bending moment at one chosen section when a train of wheel loads drives over a beam? Use it to check one place of a bridge.

**Inputs:**
- `span`: length of the simple span. Above 0, finite.
- `section`: the place that you look at, measured from the left support. From 0 up to the span.
- `axles`: the forces of the axles, front axle first. At least one axle. Each is 0 or more, finite.
- `spacings`: the distances between neighbouring axles. One fewer than the axles. Each is above 0, finite. They are not positions.

**Result:** A `MovingMoment` with the largest `value`, the `section` and the position of the first axle (`front`).

**It fails when:** It gives an error when an input is not valid or the train is empty; the number of spacings is not one fewer than the axles (a length mismatch error); or the result is not finite.

**Method:** Tries the train at the places where an axle is at the section or at a support, and keeps the largest moment.

### moving_max_moment

**In plain words:** Answers: what is the largest bending moment anywhere in the beam when a train of wheel loads drives over it, and where is it? The answer is not always at the middle.

**Inputs:**
- `span`: length of the simple span. Above 0, finite.
- `axles`: the forces of the axles, front axle first. At least one axle. Each is 0 or more, finite.
- `spacings`: the distances between neighbouring axles. One fewer than the axles. Each is above 0, finite. They are not positions.

**Result:** A `MovingMoment` with the largest `value`, its `section` and the position of the first axle (`front`).

**It fails when:** It gives an error when an input is not valid or the train is empty; the number of spacings is not one fewer than the axles (a length mismatch error); or the result is not finite.

**Method:** Searches the places of the train that can give the largest moment and keeps the largest one.

### continuous_span_ends

**In plain words:** Answers: what bending moments and shear forces act at the supports of a beam that lies over three or more supports? Use it for a floor beam that rests on several walls.

**Inputs:**
- `spans`: a fixed-size list with one `SpanLoad` for each span. A `SpanLoad` has `length` (above 0), `w` (even load for each unit of length, positive down), `p` (one point force, positive down, 0 for none) and `a` (where `p` acts, from the left support of that span, from 0 up to `length`). All finite. The outer two supports are simple. There must be at least one span.
- Prefer `f64`: long spans can overflow `f32`.

**Result:** One `SpanEnds` for each span: bending moments and shear forces at its left and right ends.

**It fails when:** It gives an error when the list is empty; a length is 0 or less; a number is not finite; `a` is outside its span; or a result is not finite.

**Method:** Uses the three-moment equation: a set of equations that links the moments at neighbouring supports.

### continuous_at

**In plain words:** Answers: what are shear, moment, slope and deflection at one place of a beam over several supports?

**Inputs:**
- `spans`: a fixed-size list with one `SpanLoad` for each span. A `SpanLoad` has `length` (above 0), `w` (even load for each unit of length, positive down), `p` (one point force, positive down, 0 for none) and `a` (where `p` acts, from the left support of that span, from 0 up to `length`). All finite. The outer two supports are simple. There must be at least one span.
- `span`: the number of the span, counted from 0.
- `x`: the place, measured from the left support of that span. From 0 up to its length.
- `e`: modulus of elasticity of the material (its stiffness). Above 0, finite.
- `i`: second moment of area of the cross section (how stiff its shape is). Above 0, finite. Use units that match the loads and lengths.

**Result:** A `Response` with `shear`, `moment`, `slope` and `deflection`.

**It fails when:** It gives an error when the spans are not valid (as for `continuous_span_ends`); `span` is not below the number of spans; `x` is outside the span; or `e` or `i` is not above 0 or not finite.

**Method:** Solves the three-moment equation for all spans, then adds the effect of the loads on the chosen span.

### search_extremes

**In plain words:** Answers: where is the bending moment largest, and where does the beam bend most? Use it for a beam type that has no exact answer.

**Inputs:**
- `beam`: any beam value of this library.
- `e`: modulus of elasticity (stiffness of the material). Above 0, finite.
- `i`: second moment of area (stiffness of the cross-section shape). Above 0, finite.
- `couples`: the positions of all couples on the beam, each from 0 up to the length of the beam. Use an empty list when there are none. If you leave one out, the search can miss a peak.

**Result:** An `Extremes` value: the largest moment and the largest deflection, each with its position.

**It fails when:** It gives an error when `e` or `i` is not above 0 or not finite; a couple position is outside the beam; the beam gives an error; or a result is not finite.

**Method:** Looks at many points of the beam and refines the best ones. It can miss two peaks very close together.

### reactions

**In plain words:** Answers: how hard does each support push or hold the beam? Use it to size a post or a bolt.

**Inputs:**
- No inputs besides the beam.

**Result:** A `Reactions` value: `force_a` and `force_b` (positive means up) and `moment_a` and `moment_b` (the holding moments of fixed ends; 0 for simple supports).

**It fails when:** It gives an error when a result is not finite in the number type (a no-value error).

**Method:** Uses the statics of the beam and the textbook equations of its type.

### at

**In plain words:** Answers: what are shear, bending moment, slope and deflection at one place of the beam? Use it to draw a diagram.

**Inputs:**
- `x`: the place, from 0 up to the length of the beam, finite.
- `e`: modulus of elasticity (stiffness of the material). Above 0, finite.
- `i`: second moment of area (stiffness of the cross-section shape). Above 0, finite.

**Result:** A `Response` with `shear`, `moment`, `slope` (in radians) and `deflection`. A downward load gives a negative deflection.

**It fails when:** It gives an error when `x` is outside the beam or not finite; `e` or `i` is not above 0 or not finite; or a result is not finite.

**Method:** Evaluates the textbook equations of the beam type at `x`.

### extremes

**In plain words:** Answers: what is the largest bending moment, and the largest bend, of this beam, and where are they? Types that have an exact form give it directly.

**Inputs:**
- `e`: modulus of elasticity. Above 0, finite.
- `i`: second moment of area. Above 0, finite.

**Result:** An `Extremes` value: the largest moment and the largest deflection, each with its position `x`.

**It fails when:** It gives an error when `e` or `i` is not above 0 or not finite; or a result is not finite.

**Method:** Uses the exact textbook equations for the peak of that beam type. Types without this method use `search_extremes`.

Not in this language: BatchError, batch_kernel, influence_moment_batch, influence_reaction_a_batch, influence_reaction_b_batch, influence_shear_batch, length 

These Rust-only items have no function in the C header. For batch work, call
an influence method for each item. The total beam length is supplied by the caller.

### influenceDeflection

**In plain words:** Answers: how far does the beam bend at one chosen section when a moving weight stands at a given place? Multiply the result by the weight.

Give span, section, load position, E and I in that order. Span, E and I must be positive; positions must be inside the span. All inputs must be finite.

### influenceSlope

**In plain words:** Answers: how much is the beam tilted at one chosen section when a moving weight stands at a given place? Multiply the result by the weight.

Give span, section, load position, E and I in that order. Span, E and I must be positive; positions must be inside the span. All inputs must be finite.

## Release notes

Version 0.1.2: the PHP package over the C library with FFI, with results as readonly objects, tests for the C headers,
the replay data, errors, the loader and this page.

See the [PHP source folder](https://github.com/ricemath/ricemath-beams/tree/main/php).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-beams/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-beams/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
