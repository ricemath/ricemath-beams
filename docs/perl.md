# Math::RiceMath::Beams, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-beams/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-beams/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-beams/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-beams/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-beams/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-beams/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-beams/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-beams/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-beams/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-beams/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-beams/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-beams/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-beams/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-beams/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-beams/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-beams/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-beams/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-beams/blob/main/cobol/README.md)

A beam is a long, stiff bar that carries weight, like a joist under a floor or a shelf on a wall. When a weight sits on a beam, the beam bends a little. This library tells you how much it bends and how hard the beam and its supports work. You give it the length of the beam, how it is held and what weight it carries. It gives back numbers that you can check against a limit. Engineers, builders, students and design programs use it. For example, give it a 4 metre beam on two supports with a weight of 10 kilonewtons in the middle (a kilonewton is a force of about 100 kilograms of weight). It answers that each support carries 5 kilonewtons.

`Math::RiceMath::Beams` is the Perl module of the Rust crate `ricemath-beams`. It calls the shared C library through FFI::Platypus. It has the influence-line, moving-load, extreme-value and continuous-beam functions in `f64` and in `f32`.

## Install

Install the package from CPAN with `cpanm Math::RiceMath::Beams`. This also installs the C library through Alien::RiceMath.

To build it from the source instead, run these steps from the repository root:

```sh
cargo build --offline --locked --release -j 2 -p ricemath-beams-capi
export PERL5LIB="$PWD/perl/lib${PERL5LIB:+:$PERL5LIB}"
export RICEMATH_BEAMS_LIB="$PWD/target/release/libricemath_beams_capi.so"
perl perl/examples/example.pl
```


`cpanm` then installs the C library through `Alien::RiceMath`. To use another copy, download the prebuilt C library from the [release page](https://github.com/ricemath/ricemath-beams/releases). Set `RICEMATH_BEAMS_LIB` to its full path. You can also install the C library on your system and make it available to the loader.

- Perl version: 5.20 or later.
- Platforms: Linux and macOS. On macOS the library suffix is `.dylib`.
- Needs: Alien::RiceMath and FFI::Platypus 2.00 or later.
- The module calls the shared C library, which calls the Rust core. The Perl code has no beam formulas of its own. The module tarball does not hold the C library.

- `RICEMATH_BEAMS_LIB` is the absolute path of the shared library. Set it when you use an installed copy or another build. Without it, the loader looks for the release library of the repository.
- A missing library raises `Math::RiceMath::Beams::Error::LibraryNotFound`. Its message names the path that was tried.
- The import line is `use Math::RiceMath::Beams qw(influence_moment);`. Name each function that you need. There are no default exports.

## Quick start

Run `perl -I perl/lib perl/examples/example.pl` from the repository root after the install steps. This one complete program gets results from five calls (influence line, single precision, moving load, beam extremes, continuous beam) and then catches one input error. The last line of its output shows the error.

Run `perl -I perl/lib perl/examples/example.pl` from the repository root after
setup. These five calls cover influence lines (including f32), moving loads,
beam extrema and continuous beams, followed by one caught input error.

```perl
#!/usr/bin/env perl
use 5.020;
use strict;
use warnings;
use Carp                  qw(croak);
use Math::RiceMath::Beams qw(
    influence_moment influence_reaction_a_f32 moving_max_moment_at
    search_extremes continuous_at
);

# Lengths in m, forces in kN, e in kN/m^2 and i in m^4.
printf "influence moment %.6f\n", influence_moment( 6, 3, 2 );
printf "reaction_f32 %.6f\n",     influence_reaction_a_f32( 6, 2 );
my $moving = moving_max_moment_at( 20, 5, [ 10, 10 ], [2] );
printf "moving %.6f at %.6f front %.6f\n", @{$moving}{qw(value section front)};
my $extremes = search_extremes( { kind => 1, args => [ 6, 10, 0, 0 ] }, 210.0e6, 8.0e-5, [] );
printf "extremes %.6f at %.6f deflection %.6f at %.6f\n",
    @{$extremes}{qw(moment_value moment_x deflection_value deflection_x)};
my $spans    = [ { length => 3, w => 2, p => 0, a => 0 }, { length => 3, w => 2, p => 0, a => 0 } ];
my $response = continuous_at( $spans, 0, 1.5, 210.0e6, 8.0e-5 );
printf "continuous moment %.6f deflection %.6f\n", @{$response}{qw(moment deflection)};

my $success = eval { influence_moment( 0, 0, 0 ); 1; };
if ( !$success ) {
    my $error = $@;
    if ( ref $error && $error->isa('Math::RiceMath::Beams::Error::InvalidInput') ) {
        printf "error %s field %s position %d\n", $error->kind_name, $error->field,
            $error->position;
    }
    else { croak $error; }
}
```

<!-- expected output of perl/examples/example.pl -->
```text
influence moment 1.000000
reaction_f32 0.666667
moving 70.000000 at 5.000000 front 7.000000
extremes 45.000000 at 3.000000 deflection -0.010045 at 3.000000
continuous moment 1.125000 deflection -0.000050
error invalid_input field span position 0
```

## Functions

Import each function by name, as in `use Math::RiceMath::Beams qw(influence_moment);`. There are no default exports. Every function has an `_f32` form with the same arguments. Arrays are array refs and records are hash refs. Each call returns one scalar, hash ref or array ref, in any context. Each example below is a complete script that the tests run.

| Function | Use |
|---|---|
| [`influence_reaction_a`](#influence_reaction_a) | how much of a moving weight does the left support carry? |
| [`influence_reaction_b`](#influence_reaction_b) | how much of a moving weight does the right support carry? |
| [`influence_shear`](#influence_shear) | how much shear (the sideways cutting force) does a moving weight cause at one chosen section of the beam? |
| [`influence_moment`](#influence_moment) | how much bending moment does a moving weight cause at one chosen section of the beam? |
| [`influence_deflection`](#influence_deflection) | how much does the beam bend at one chosen section when a unit force stands at one place? |
| [`influence_slope`](#influence_slope) | how much does the beam turn at one chosen section when a unit force stands at one place? |
| [`moving_max_moment_at`](#moving_max_moment_at) | what is the largest bending moment at one chosen section when a train of wheel loads drives over a beam? |
| [`moving_max_moment`](#moving_max_moment) | what is the largest bending moment anywhere in the beam when a train of wheel loads drives over it, and where is it? |
| [`continuous_span_ends`](#continuous_span_ends) | what bending moments and shear forces act at the supports of a beam that lies over three or more supports? |
| [`continuous_at`](#continuous_at) | what are shear, moment, slope and deflection at one place of a beam over several supports? |
| [`stiffness_solve`](#stiffness_solve) | what forces and moments act at the ends of each span of a continuous beam with any supports? |
| [`stiffness_at`](#stiffness_at) | what are shear, moment, slope and deflection at one place of such a beam? |
| [`continuous_extremes`](#continuous_extremes) | what is the largest bending moment, and the largest bend, in each span of a beam over several supports, and where are they? |
| [`search_extremes`](#search_extremes) | where is the bending moment largest, and where does the beam bend most? |

Not in this language: ExactNumber, Fraction, SimplePoint, SimpleUniform, SimplePartialUniform, SimpleTriangular, SimpleCouple, SimpleEndMoments, CantileverPoint, CantileverUniform, CantileverEndCouple, CantileverPartialUniform, CantileverTriangular, FixedPoint, FixedUniform, ProppedPoint, ProppedUniform, OverhangPoint, OverhangUniform, LoadedBeam, length, reactions, at, extremes

The line above names the beam types and the reading methods of the Rust crate. In Perl, name a beam type with `kind` and `args` in `search_extremes`.

### `influence_reaction_a`

**In plain words:** Answers: how much of a moving weight does the left support carry? You get a number for each place of the weight. Multiply it by the weight.

- **Call:** `influence_reaction_a($span, $load_x)`, from the module `Math::RiceMath::Beams`. Import it first: `use Math::RiceMath::Beams qw(influence_reaction_a);`.
- **Inputs:** the arguments are positional, in this order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `span` | number | length | length of the simple span. | Above 0, finite. |
| `load_x` | number | length | where the unit force is, measured from the left support. | From 0 up to the span. |

- **Result:** A number (a Perl scalar). A number for one unit force. 1 means the left support carries all of it.
- **Errors:**
  - Cause: `span` is 0 or less or not finite; `load_x` is outside the span or not finite.
  - The call throws an object of `Math::RiceMath::Beams::Error::InvalidInput`, `::LengthMismatch` or `::NoValue`. Catch it with `eval` and keep `$@` at once. `$error->field` names the wrong input and `$error->reason` gives the reason.
  - Correct the input that `field` names, then call again.
- **Example:**

```perl
use Math::RiceMath::Beams qw(influence_reaction_a influence_reaction_a_f32);
printf "value %.6f\n", influence_reaction_a(6, 2);
printf "value f32 %.6f\n", influence_reaction_a_f32(6, 2);
```

```text
value 0.666667
value f32 0.666667
```
- **Single precision:** call `influence_reaction_a_f32` with the same arguments. It rounds the inputs and the result through a C `float`.
- **Method:** Uses the statics of a simple span: the two supports share the force by the distance to the force.

### `influence_reaction_b`

**In plain words:** Answers: how much of a moving weight does the right support carry? You get a number for each place of the weight. Multiply it by the weight.

- **Call:** `influence_reaction_b($span, $load_x)`, from the module `Math::RiceMath::Beams`. Import it first: `use Math::RiceMath::Beams qw(influence_reaction_b);`.
- **Inputs:** the arguments are positional, in this order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `span` | number | length | length of the simple span. | Above 0, finite. |
| `load_x` | number | length | where the unit force is, measured from the left support (not from the right one). | From 0 up to the span. |

- **Result:** A number (a Perl scalar). A number for one unit force.
- **Errors:**
  - Cause: `span` is 0 or less or not finite; `load_x` is outside the span or not finite.
  - The call throws an object of `Math::RiceMath::Beams::Error::InvalidInput`, `::LengthMismatch` or `::NoValue`. Catch it with `eval` and keep `$@` at once. `$error->field` names the wrong input and `$error->reason` gives the reason.
  - Correct the input that `field` names, then call again.
- **Example:**

```perl
use Math::RiceMath::Beams qw(influence_reaction_b influence_reaction_b_f32);
printf "value %.6f\n", influence_reaction_b(6, 2);
printf "value f32 %.6f\n", influence_reaction_b_f32(6, 2);
```

```text
value 0.333333
value f32 0.333333
```
- **Single precision:** call `influence_reaction_b_f32` with the same arguments. It rounds the inputs and the result through a C `float`.
- **Method:** Uses the statics of a simple span: the two supports share the force by the distance to the force.

### `influence_shear`

**In plain words:** Answers: how much shear (the sideways cutting force) does a moving weight cause at one chosen section of the beam? Multiply the result by the weight.

- **Call:** `influence_shear($span, $section, $load_x)`, from the module `Math::RiceMath::Beams`. Import it first: `use Math::RiceMath::Beams qw(influence_shear);`.
- **Inputs:** the arguments are positional, in this order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `span` | number | length | length of the simple span. | Above 0, finite. |
| `section` | number | length | the place that you look at, measured from the left support. | From 0 up to the span. |
| `load_x` | number | length | where the unit force is, measured from the left support. From 0 up to the span. | Give `section` first, then `load_x`. |

- **Result:** A number (a Perl scalar). The shear at the section for one unit force.
- **Errors:**
  - Cause: `span` is 0 or less or not finite; `section` or `load_x` is outside the span or not finite.
  - The call throws an object of `Math::RiceMath::Beams::Error::InvalidInput`, `::LengthMismatch` or `::NoValue`. Catch it with `eval` and keep `$@` at once. `$error->field` names the wrong input and `$error->reason` gives the reason.
  - Correct the input that `field` names, then call again.
- **Example:**

```perl
use Math::RiceMath::Beams qw(influence_shear influence_shear_f32);
printf "value %.6f\n", influence_shear(6, 3, 2);
printf "value f32 %.6f\n", influence_shear_f32(6, 3, 2);
```

```text
value -0.333333
value f32 -0.333333
```
- **Single precision:** call `influence_shear_f32` with the same arguments. It rounds the inputs and the result through a C `float`.
- **Method:** Uses the statics of a simple span: the shear is the left support force, less the unit force when it is left of the section.

### `influence_moment`

**In plain words:** Answers: how much bending moment does a moving weight cause at one chosen section of the beam? Multiply the result by the weight.

- **Call:** `influence_moment($span, $section, $load_x)`, from the module `Math::RiceMath::Beams`. Import it first: `use Math::RiceMath::Beams qw(influence_moment);`.
- **Inputs:** the arguments are positional, in this order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `span` | number | length | length of the simple span. | Above 0, finite. |
| `section` | number | length | the place that you look at, measured from the left support. | From 0 up to the span. |
| `load_x` | number | length | where the unit force is, measured from the left support. From 0 up to the span. | Give `section` first, then `load_x`. |

- **Result:** A number (a Perl scalar). The bending moment at the section for one unit force, in length units.
- **Errors:**
  - Cause: `span` is 0 or less or not finite; `section` or `load_x` is outside the span or not finite.
  - The call throws an object of `Math::RiceMath::Beams::Error::InvalidInput`, `::LengthMismatch` or `::NoValue`. Catch it with `eval` and keep `$@` at once. `$error->field` names the wrong input and `$error->reason` gives the reason.
  - Correct the input that `field` names, then call again.
- **Example:**

```perl
use Math::RiceMath::Beams qw(influence_moment influence_moment_f32);
printf "value %.6f\n", influence_moment(6, 3, 2);
printf "value f32 %.6f\n", influence_moment_f32(6, 3, 2);
```

```text
value 1.000000
value f32 1.000000
```
- **Single precision:** call `influence_moment_f32` with the same arguments. It rounds the inputs and the result through a C `float`.
- **Method:** Uses the statics of a simple span: the moment is the moment of the forces on one side of the section.

### `influence_deflection`

**In plain words:** Answers: how far does the beam bend at one chosen section when a moving weight stands at a given place? Multiply the result by the weight.

- **Call:** `influence_deflection($span, $section, $load_x, $e, $i)`, from the module `Math::RiceMath::Beams`. Import it first: `use Math::RiceMath::Beams qw(influence_deflection);`.
- **Inputs:** the arguments are positional, in this order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `span` | number | length | length of the simple span. | Above 0, finite. |
| `section` | number | length | the place that you look at, measured from the left support. | From 0 up to the span. |
| `load_x` | number | length | where the unit force is, measured from the left support. | From 0 up to the span. |
| `e` | number | force per length squared | modulus of elasticity of the material (its stiffness). | Above 0, finite. |
| `i` | number | length to the fourth power | second moment of area of the cross section (how stiff its shape is). | Above 0, finite. |

- **Result:** A number (a Perl scalar). The deflection at the section for one unit force, in length units. A downward force gives a negative value.
- **Errors:**
  - Cause: `span` is 0 or less or not finite; `section` or `load_x` is outside the span or not finite; `e` or `i` is 0 or less or not finite.
  - The call throws an object of `Math::RiceMath::Beams::Error::InvalidInput`, `::LengthMismatch` or `::NoValue`. Catch it with `eval` and keep `$@` at once. `$error->field` names the wrong input and `$error->reason` gives the reason.
  - Correct the input that `field` names, then call again.
- **Example:**

```perl
use Math::RiceMath::Beams qw(influence_deflection);
printf "value %.6f\n", influence_deflection(6, 3, 2, 210.0e6, 8.0e-5);
```

```text
value -0.000228
```
- **Single precision:** call `influence_deflection_f32` with the same arguments. It rounds the inputs and the result through a C `float`.
- **Method:** Uses the textbook equations of a simply supported beam with one point force.

### `influence_slope`

**In plain words:** Answers: how much is the beam tilted at one chosen section when a moving weight stands at a given place? Multiply the result by the weight.

- **Call:** `influence_slope($span, $section, $load_x, $e, $i)`, from the module `Math::RiceMath::Beams`. Import it first: `use Math::RiceMath::Beams qw(influence_slope);`.
- **Inputs:** the arguments are positional, in this order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `span` | number | length | length of the simple span. | Above 0, finite. |
| `section` | number | length | the place that you look at, measured from the left support. | From 0 up to the span. |
| `load_x` | number | length | where the unit force is, measured from the left support. | From 0 up to the span. |
| `e` | number | force per length squared | modulus of elasticity of the material (its stiffness). | Above 0, finite. |
| `i` | number | length to the fourth power | second moment of area of the cross section (how stiff its shape is). | Above 0, finite. |

- **Result:** A number (a Perl scalar). The slope at the section for one unit force, in radians.
- **Errors:**
  - Cause: `span` is 0 or less or not finite; `section` or `load_x` is outside the span or not finite; `e` or `i` is 0 or less or not finite.
  - The call throws an object of `Math::RiceMath::Beams::Error::InvalidInput`, `::LengthMismatch` or `::NoValue`. Catch it with `eval` and keep `$@` at once. `$error->field` names the wrong input and `$error->reason` gives the reason.
  - Correct the input that `field` names, then call again.
- **Example:**

```perl
use Math::RiceMath::Beams qw(influence_slope);
printf "value %.6f\n", influence_slope(6, 3, 2, 210.0e6, 8.0e-5);
```

```text
value 0.000017
```
- **Single precision:** call `influence_slope_f32` with the same arguments. It rounds the inputs and the result through a C `float`.
- **Method:** Uses the textbook equations of a simply supported beam with one point force.

### `moving_max_moment_at`

**In plain words:** Answers: what is the largest bending moment at one chosen section when a train of wheel loads drives over a beam? Use it to check one place of a bridge.

- **Call:** `moving_max_moment_at($span, $section, $axles, $spacings)`, from the module `Math::RiceMath::Beams`. Import it first: `use Math::RiceMath::Beams qw(moving_max_moment_at);`.
- **Inputs:** the arguments are positional, in this order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `span` | number | length | length of the simple span. | Above 0, finite. |
| `section` | number | length | the place that you look at, measured from the left support. | From 0 up to the span. |
| `axles` | array ref of numbers | force | the forces of the axles, front axle first. At least one axle. | Each is 0 or more, finite. |
| `spacings` | array ref of numbers | length | the distances between neighbouring axles. One fewer than the axles. Each is above 0, finite. | They are not positions. |

- **Result:** A hash ref. Keys: `value`, `section`, `front`. A `MovingMoment` with the largest `value`, the `section` and the position of the first axle (`front`).
- **Errors:**
  - Cause: An input is not valid or the train is empty; the number of spacings is not one fewer than the axles (a length mismatch error); or the result is not finite.
  - The call throws an object of `Math::RiceMath::Beams::Error::InvalidInput`, `::LengthMismatch` or `::NoValue`. Catch it with `eval` and keep `$@` at once. `$error->field` names the wrong input and `$error->reason` gives the reason.
  - Correct the input that `field` names, then call again.
- **Example:**

```perl
use Math::RiceMath::Beams qw(moving_max_moment_at);
my $r = moving_max_moment_at(20, 5, [10, 10], [2]);
printf "value %.6f\n", $r->{value};
printf "section %.6f\n", $r->{section};
printf "front %.6f\n", $r->{front};
```

```text
value 70.000000
section 5.000000
front 7.000000
```
- **Single precision:** call `moving_max_moment_at_f32` with the same arguments. It rounds the inputs and the result through a C `float`.
- **Method:** Tries the train at the places where an axle is at the section or at a support, and keeps the largest moment.

### `moving_max_moment`

**In plain words:** Answers: what is the largest bending moment anywhere in the beam when a train of wheel loads drives over it, and where is it? The answer is not always at the middle.

- **Call:** `moving_max_moment($span, $axles, $spacings)`, from the module `Math::RiceMath::Beams`. Import it first: `use Math::RiceMath::Beams qw(moving_max_moment);`.
- **Inputs:** the arguments are positional, in this order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `span` | number | length | length of the simple span. | Above 0, finite. |
| `axles` | array ref of numbers | force | the forces of the axles, front axle first. At least one axle. | Each is 0 or more, finite. |
| `spacings` | array ref of numbers | length | the distances between neighbouring axles. One fewer than the axles. Each is above 0, finite. | They are not positions. |

- **Result:** A hash ref. Keys: `value`, `section`, `front`. A `MovingMoment` with the largest `value`, its `section` and the position of the first axle (`front`).
- **Errors:**
  - Cause: An input is not valid or the train is empty; the number of spacings is not one fewer than the axles (a length mismatch error); or the result is not finite.
  - The call throws an object of `Math::RiceMath::Beams::Error::InvalidInput`, `::LengthMismatch` or `::NoValue`. Catch it with `eval` and keep `$@` at once. `$error->field` names the wrong input and `$error->reason` gives the reason.
  - Correct the input that `field` names, then call again.
- **Example:**

```perl
use Math::RiceMath::Beams qw(moving_max_moment);
my $r = moving_max_moment(20, [10, 10], [2]);
printf "value %.6f\n", $r->{value};
printf "section %.6f\n", $r->{section};
printf "front %.6f\n", $r->{front};
```

```text
value 90.250000
section 10.500000
front 10.500000
```
- **Single precision:** call `moving_max_moment_f32` with the same arguments. It rounds the inputs and the result through a C `float`.
- **Method:** Searches the places of the train that can give the largest moment and keeps the largest one.

### `continuous_span_ends`

**In plain words:** Answers: what bending moments and shear forces act at the supports of a beam that lies over three or more supports? Use it for a floor beam that rests on several walls.

- **Call:** `continuous_span_ends($spans)`, from the module `Math::RiceMath::Beams`. Import it first: `use Math::RiceMath::Beams qw(continuous_span_ends);`.
- **Inputs:** the arguments are positional, in this order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `spans` | array ref of hash refs | none | array ref with one hash ref for each span. A span hash has `length`, `w` (even load for each unit of length, positive down), `p` (one point force, positive down, 0 for none) and `a` (where `p` acts, from the left support of that span). The outer two supports are simple. | At least one span; `length` above 0; `a` from 0 up to `length`; all finite. |

- **Result:** An array ref with one hash ref for each span, in order. Keys: `moment_left`, `moment_right`, `shear_left`, `shear_right`. One `SpanEnds` for each span: bending moments and shear forces at its left and right ends.
- **Errors:**
  - Cause: The list is empty; a length is 0 or less; a number is not finite; `a` is outside its span; or a result is not finite.
  - The call throws an object of `Math::RiceMath::Beams::Error::InvalidInput`, `::LengthMismatch` or `::NoValue`. Catch it with `eval` and keep `$@` at once. `$error->field` names the wrong input and `$error->reason` gives the reason.
  - Correct the input that `field` names, then call again.
- **Example:**

```perl
use Math::RiceMath::Beams qw(continuous_span_ends);
my $r = continuous_span_ends([ { length => 3, w => 2, p => 0, a => 0 }, { length => 3, w => 2, p => 0, a => 0 } ]);
printf "moment_right of span 0 %.6f\n", $r->[0]{moment_right};
printf "shear_left of span 0 %.6f\n", $r->[0]{shear_left};
printf "moment_left of span 1 %.6f\n", $r->[1]{moment_left};
```

```text
moment_right of span 0 -2.250000
shear_left of span 0 2.250000
moment_left of span 1 -2.250000
```
- **Single precision:** call `continuous_span_ends_f32` with the same arguments. It rounds the inputs and the result through a C `float`.
- **Method:** Uses the three-moment equation: a set of equations that links the moments at neighbouring supports.

### `continuous_at`

**In plain words:** Answers: what are shear, moment, slope and deflection at one place of a beam over several supports?

- **Call:** `continuous_at($spans, $span, $x, $e, $i)`, from the module `Math::RiceMath::Beams`. Import it first: `use Math::RiceMath::Beams qw(continuous_at);`.
- **Inputs:** the arguments are positional, in this order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `spans` | array ref of hash refs | none | array ref with one hash ref for each span. A span hash has `length`, `w` (even load for each unit of length, positive down), `p` (one point force, positive down, 0 for none) and `a` (where `p` acts, from the left support of that span). The outer two supports are simple. | At least one span; `length` above 0; `a` from 0 up to `length`; all finite. |
| `span` | integer | length | the number of the span, counted from 0 (a zero-based index). | Below the number of spans. |
| `x` | number | length | the place, measured from the left support of that span. | From 0 up to its length. |
| `e` | number | force per length squared | modulus of elasticity of the material (its stiffness). | Above 0, finite. |
| `i` | number | length to the fourth power | second moment of area of the cross section (how stiff its shape is). Use units that match the loads and lengths. | Above 0, finite. |

- **Result:** A hash ref. Keys: `shear`, `moment`, `slope`, `deflection`. A `Response` with `shear`, `moment`, `slope` and `deflection`.
- **Errors:**
  - Cause: The spans are not valid (as for `continuous_span_ends`); `span` is not below the number of spans; `x` is outside the span; or `e` or `i` is not above 0 or not finite.
  - The call throws an object of `Math::RiceMath::Beams::Error::InvalidInput`, `::LengthMismatch` or `::NoValue`. Catch it with `eval` and keep `$@` at once. `$error->field` names the wrong input and `$error->reason` gives the reason.
  - Correct the input that `field` names, then call again.
- **Example:**

```perl
use Math::RiceMath::Beams qw(continuous_at);
my $r = continuous_at( [ { length => 3, w => 2, p => 0, a => 0 }, { length => 3, w => 2, p => 0, a => 0 } ], 0, 1.5, 210.0e6, 8.0e-5 );
printf "shear %.6f\n", $r->{shear};
printf "moment %.6f\n", $r->{moment};
printf "slope %.6f\n", $r->{slope};
printf "deflection %.6f\n", $r->{deflection};
```

```text
shear -0.750000
moment 1.125000
slope 0.000017
deflection -0.000050
```
- **Single precision:** call `continuous_at_f32` with the same arguments. It rounds the inputs and the result through a C `float`.
- **Method:** Solves the three-moment equation for all spans, then adds the effect of the loads on the chosen span.

### `continuous_extremes`

**In plain words:** Answers: what is the largest bending moment, and the largest bend, in each span of a beam over several supports, and where are they?

- **Call:** `continuous_extremes($spans, $e, $i)`, from the module `Math::RiceMath::Beams`. Import it first: `use Math::RiceMath::Beams qw(continuous_extremes);`.
- **Inputs:** the arguments are positional, in this order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `spans` | array ref of hash refs | none | array ref with one hash ref for each span. A span hash has `length`, `w` (even load for each unit of length, positive down), `p` (one point force, positive down, 0 for none) and `a` (where `p` acts, from the left support of that span). The outer two supports are simple. | From 1 to 16 spans; `length` above 0; `a` from 0 up to `length`; all finite. |
| `e` | number | force per length squared | modulus of elasticity of the material (its stiffness). | Above 0, finite. |
| `i` | number | length to the fourth power | second moment of area of the cross section (how stiff its shape is). | Above 0, finite. |

- **Result:** An array ref with one hash ref for each span, in order. Keys: `moment_value`, `moment_x`, `deflection_value`, `deflection_x`. Each item is an `Extremes` value: the largest moment and the largest deflection of that span, each with its position.
- **Errors:**
  - Cause: The list is empty or has more than 16 spans; a length is 0 or less; a number is not finite; `a` is outside its span; `e` or `i` is 0 or less; or a result is not finite.
  - The call throws an object of `Math::RiceMath::Beams::Error::InvalidInput`, `::LengthMismatch` or `::NoValue`. Catch it with `eval` and keep `$@` at once. `$error->field` names the wrong input and `$error->reason` gives the reason.
  - Correct the input that `field` names, then call again.
- **Example:**

```perl
use Math::RiceMath::Beams qw(continuous_extremes);
my $r = continuous_extremes( [ { length => 4, w => 3, p => 0, a => 0 }, { length => 4, w => 3, p => 0, a => 0 } ], 210.0e6, 8.0e-5 );
printf "moment_value of span 0 %.6f\n", $r->[0]{moment_value};
printf "moment_x of span 0 %.6f\n", $r->[0]{moment_x};
printf "deflection_x of span 0 %.6f\n", $r->[0]{deflection_x};
```

```text
moment_value of span 0 -6.000000
moment_x of span 0 4.000000
deflection_x of span 0 1.686141
```
- **Single precision:** call `continuous_extremes_f32` with the same arguments. It rounds the inputs and the result through a C `float`.
- **Method:** Solves the three-moment equation, then searches each span for its peaks.

### `search_extremes`

**In plain words:** Answers: where is the bending moment largest, and where does the beam bend most? Use it for a beam type that has no exact answer.

- **Call:** `search_extremes($beam, $e, $i, $couples)`, from the module `Math::RiceMath::Beams`. Import it first: `use Math::RiceMath::Beams qw(search_extremes);`.
- **Inputs:** the arguments are positional, in this order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `beam` | hash ref | none | hash ref with an integer `kind` and `args`, an array of four numbers in constructor order (pad unused entries with 0). For example `{ kind => 1, args => [6, 10, 0, 0] }` is a simply supported span of length 6 with a full even load of 10. The C library page has the table of all kind codes. | A kind that exists; `args` valid for that kind. |
| `e` | number | force per length squared | modulus of elasticity (stiffness of the material). | Above 0, finite. |
| `i` | number | length to the fourth power | second moment of area (stiffness of the cross-section shape). | Above 0, finite. |
| `couples` | array ref of numbers | length | array ref with the place of every couple on the beam. Use `[]` when there is none. | Each from 0 up to the length of the beam. |

- **Result:** A hash ref. Keys: `moment_value`, `moment_x`, `deflection_value`, `deflection_x`. An `Extremes` value: the largest moment and the largest deflection, each with its position.
- **Errors:**
  - Cause: `e` or `i` is not above 0 or not finite; a couple position is outside the beam; the beam gives an error; or a result is not finite.
  - The call throws an object of `Math::RiceMath::Beams::Error::InvalidInput`, `::LengthMismatch` or `::NoValue`. Catch it with `eval` and keep `$@` at once. `$error->field` names the wrong input and `$error->reason` gives the reason.
  - Correct the input that `field` names, then call again.
- **Example:**

```perl
use Math::RiceMath::Beams qw(search_extremes);
my $r = search_extremes( { kind => 1, args => [ 6, 10, 0, 0 ] }, 210.0e6, 8.0e-5, [] );
printf "moment_value %.6f\n", $r->{moment_value};
printf "moment_x %.6f\n", $r->{moment_x};
printf "deflection_value %.6f\n", $r->{deflection_value};
printf "deflection_x %.6f\n", $r->{deflection_x};
```

```text
moment_value 45.000000
moment_x 3.000000
deflection_value -0.010045
deflection_x 3.000000
```
- **Single precision:** call `search_extremes_f32` with the same arguments. It rounds the inputs and the result through a C `float`.
- **Method:** Looks at many points of the beam and refines the best ones. It can miss two peaks very close together.

### `stiffness_solve`

**In plain words:** Answers: what forces and moments act at the ends of each span of a continuous beam with any supports?

- **Call:** `stiffness_solve($spans, $supports)`, from the module `Math::RiceMath::Beams`. `spans` has 1 to 16 hashes with `length`, `e`, `i` (all above 0) and `loads` (each `{kind, args}`: 0 point `a, p`; 1 couple `a, m`; 2 distributed `a1, a2, w1, w2`). `supports` has one code for each node, one more than the spans: 0 free, 1 pinned, 2 fixed. Use consistent units.
- **Result:** An array ref with one hash ref for each span: `force_a`, `force_b`, `moment_a`, `moment_b`, `deflection_a`, `slope_a`, `deflection_b`, `slope_b`.
- **Errors:** `InvalidInput` names `spans`, `supports` (a mechanism or unknown code), `span` or `x`; `LengthMismatch` names `supports`; `NoValue` means that a result is not finite.
- **Example:**

```perl
use Math::RiceMath::Beams qw(stiffness_solve);
my $span = { length => 4, e => 1, i => 1, loads => [ { kind => 2, args => [ 0, 4, 3, 3 ] } ] };
my $r = stiffness_solve( [ $span, $span ], [ 1, 1, 1 ] );
printf "moment_b of span 0 %.6f\n", $r->[0]{moment_b};
```

```text
moment_b of span 0 -6.000000
```
- **Single precision:** call `stiffness_solve_f32` with the same arguments.
- **Method:** The direct stiffness method of an Euler-Bernoulli beam.

### `stiffness_at`

**In plain words:** Answers: what are shear, moment, slope and deflection at one place of such a beam?

- **Call:** `stiffness_at($spans, $supports, $span, $x)`, from the module `Math::RiceMath::Beams`. `spans` has 1 to 16 hashes with `length`, `e`, `i` (all above 0) and `loads` (each `{kind, args}`: 0 point `a, p`; 1 couple `a, m`; 2 distributed `a1, a2, w1, w2`). `supports` has one code for each node, one more than the spans: 0 free, 1 pinned, 2 fixed. Use consistent units.
- **Result:** A hash ref: `shear`, `moment`, `slope`, `deflection`, at `x` from the left node of the zero-based span.
- **Errors:** `InvalidInput` names `spans`, `supports` (a mechanism or unknown code), `span` or `x`; `LengthMismatch` names `supports`; `NoValue` means that a result is not finite.
- **Example:**

```perl
use Math::RiceMath::Beams qw(stiffness_at);
my $span = { length => 4, e => 1, i => 1, loads => [ { kind => 2, args => [ 0, 4, 3, 3 ] } ] };
my $r = stiffness_at( [ $span, $span ], [ 1, 1, 1 ], 0, 2 );
printf "moment %.6f\n", $r->{moment};
```

```text
moment 3.000000
```
- **Single precision:** call `stiffness_at_f32` with the same arguments.
- **Method:** The direct stiffness method of an Euler-Bernoulli beam.

### `loaded_reactions`, `loaded_at` and `loaded_extremes`

**In plain words:** Answer the questions of `reactions`, `at` and `extremes` for one beam with several loads.

**Call:** `loaded_reactions($beam)`, `loaded_at($beam, $x, $e, $i)` and `loaded_extremes($beam, $e, $i)`. Each has an `_f32` form: `loaded_reactions_f32`, `loaded_at_f32` and `loaded_extremes_f32`.

`$beam` is a hash with `length` (above 0), `supports` (`simple_simple`, `fixed_free`, `fixed_fixed`, `fixed_simple`, or 0 to 3) and `loads`, a list of hashes with `kind` (0 point, 1 couple, 2 distributed) and `args` (at most 4 numbers: a and p; a and m; or a1, a2, w1, w2).

**Result:** A hash. Reactions: `force_a`, `force_b`, `moment_a`, `moment_b`. At: `shear`, `moment`, `slope`, `deflection`. Extremes: `moment_value`, `moment_x`, `deflection_value`, `deflection_x`.

**Errors:** An invalid input throws `Math::RiceMath::Beams::Error`.

**Example:**

```perl
my $r = loaded_reactions( { length => 6, loads => [ { kind => 0, args => [ 2, 10 ] } ] } );
```

## Errors

A failed call throws an object. Its class is under `Math::RiceMath::Beams::Error`. The object turns into a message when printed.

- `InvalidInput`: an input is not valid.
- `LengthMismatch`: a list has the wrong length.
- `NoValue`: a result cannot be shown as a finite number.
- `NullPointer`, `Panic` and `UnknownError`: faults of the C layer. They are rare.
- `LibraryNotFound`: the shared C library was not found. It has only a message.

Catch an error with `eval`. Save `$@` at once. Then test the class, as the Quick start does:

```perl
my $ok = eval { influence_moment( 0, 0, 0 ); 1 };
if ( !$ok ) {
    my $error = $@;
    if ( ref $error && $error->isa('Math::RiceMath::Beams::Error::InvalidInput') ) {
        print $error->field, "\n";
    }
}
```

The fields of an error object:

- `status`: the full code of the C library.
- `kind` and `kind_name`: the kind as a number and as a name.
- `field`: the name of the wrong input.
- `reason`: why the input is wrong.
- `position`: the zero-based number of the C argument, or -1 when there is none.
- `expected`, `found`, `index`, `expected_value` and `found_value`: give `undef` unless the C layer sets them. A value of zero is kept.

A wrong number of arguments, or a value that is not an array ref where one is needed, raises an ordinary Perl error.

## Number types

- Numbers are Perl numbers. The `_f32` functions round the inputs and the result through a C `float`. The other functions use a C `double`.
- Use one set of units for all inputs: for example lengths in m, forces in kN, `w` in kN/m, `e` in kN/m² and `i` in m⁴.
- Positions are measured from the left end. Loads that act down are positive. Reactions up are positive. A sagging moment is positive. A deflection up is positive, so a downward load gives a negative deflection. A slope is in radians and is positive when it turns counterclockwise.
- Shear and moment at the place of a concentrated action use the right-side value.
- Span lengths, `e` and `i` must be above 0 and finite. Positions must be inside the span. Loads must be finite.

## Accuracy

The `f64` and `f32` results have the same bits as the Rust results. The tests replay reference rows through the binding and compare the results, the status codes and the error details with the Rust run, in both precisions.
The Rust results were compared with reference results from an 80-digit calculation, with exact rational statics and with coarse finite differences. The reference data holds 5,489 rows for `f64` and 5,374 rows for `f32`.
The largest error is 1.135 for `f64` and 1.123 for `f32`, in units of machine epsilon times the size of the result. These values were measured on that data. They are not global limits.

Not in this language: influence_reaction_a_batch, influence_reaction_b_batch, influence_shear_batch, influence_moment_batch, BatchError, batch_kernel

The batch functions are in the Rust library only.

### beam_check

**In plain words:** Answers: what do the supports carry, how large is the shear, where and how large are the moment and the deflection, and how large is the bending stress? One call gives one record, so you do not select and join small functions.

Import `beam_check` and call `beam_check($length, $case_kind, $a, $load, $e, $i, $extreme_fibre)`.
The returned hash reference holds the C result fields. `span_ratio` is `undef`
and `has_span_ratio` is zero when deflection is zero. Rejected inputs throw the
usual package error. `beam_check_f32` selects single precision.

Case codes 0 through 7 are simple point, simple uniform, cantilever point,
cantilever uniform, fixed point, fixed uniform, propped point and propped uniform.
`a` is the point position (ignored for uniform cases); `load` is point force or
load per length. Length, `e`, `i` and fibre distance must be positive and finite.
Use one consistent unit system.

## Release notes

Newest first. Only changes that a Perl user can see are listed. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-beams/blob/main/CHANGELOG.md).

- **Released:** `Math::RiceMath::Beams` has the influence, moving-load, extreme-value and continuous-beam functions, each in `f64` and `f32`, through the C library. The package is on CPAN: `cpanm Math::RiceMath::Beams`. You can also build it from the source, as the Install section shows.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-beams/issues).

## Numbers with uncertainty

Plain calls do not change. The six influence functions accept a measured hash for any input,
mixed with plain numbers. Inputs count as independent.

```perl
my $plain = influence_reaction_a(4, 2);
my $measured = influence_reaction_a(4, { value => 2, std_dev => 0.01 });
# $measured->{value}, $measured->{std_dev}, $measured->{gradient}
```

Beam functions `reactions(beam)`, `at(beam, x, e, i)` and `extremes(beam, e, i)`
use a beam hash `{ kind => 0, args => [4, 2, 3] }`, with C beam-kind codes.
The float forms are `reactions_f32`, `at_f32` and `extremes_f32`.
Replace constructor arguments or method inputs with measured hashes in the same order.
For example, `at({kind => 0, args => [4, {value => 2, std_dev => 0.01}, 3]}, 2, 21, 3)`.
Each output is a measured hash. A jump makes the field `undef`; `unavailable` maps its
name to the reason. Other fields remain available. Supported beam kinds are 0, 1, 3, 5,
6, 7, 8, 10, 12 and 14; kind 5 has no uncertain extremes. Slice calls have no uncertain form.

For linked inputs, use the full gradient in plain input order with the covariance matrix:
`variance = sum(g[i] * g[j] * covariance[i][j])`. A RiceMath `Uncertain` object is rejected
because its correlations would be lost. Zero standard deviation means exact; negative,
infinite or NaN deviations give an error naming `std_dev`. A `near_limit` warning calls
`carp` and preserves the result. A scalar jump raises an error with the reason.


See [Numbers with an uncertainty](https://github.com/ricemath/ricemath-beams/blob/main/docs/guide/numbers-with-an-uncertainty.md) for plain and uncertain calls,
`near_limit` warnings, unavailable outputs and correlated inputs.

## Technical notes

- FFI::Platypus calls the shared [C library](https://github.com/ricemath/ricemath-beams/blob/main/docs/c-api.md), which calls the Rust core. The binding has no beam formulas and no compiled extension. Each call owns its own C detail record and keeps no error state.
- The fixture replay in `perl/t/10-replay.t` checks results, status codes and error details against the native run, in both precisions.
- Run the project gate from the repository root with `nice -n 10 tools/gate.sh`. Its Perl steps check syntax with `perl -c`, POD with `podchecker`, perlcritic severity 3 (`perl/.perlcriticrc`), formatting (`perl/.perltidyrc`) and all tests with `prove -I perl/lib -r perl/t`. A lint exception must use `## no critic (Policy::Name) -- reason`. The gate reports skipped tools and missing test dependencies. It ends with `GATE GREEN` on success.
- `20-docs.t` runs the Quick start example, compares every output line with this page, checks that the Perl block equals the script, checks every `@EXPORT_OK` name, and runs each function example of this page when FFI::Platypus and the C library are present. `21-dist.t` copies the distribution into a temporary directory, checks MANIFEST, and runs `perl Makefile.PL`, `make distcheck` and `make dist`. It publishes nothing.
- The beam kinds are in the [C beam-kind table](https://github.com/ricemath/ricemath-beams/blob/main/docs/c-api.md#beam-kinds).
- Licence: MIT OR Apache-2.0.


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-beams/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-beams/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

