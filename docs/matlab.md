# ricemath.beams, for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-beams/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-beams/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-beams/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-beams/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-beams/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-beams/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-beams/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-beams/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-beams/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-beams/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-beams/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-beams/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-beams/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-beams/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-beams/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-beams/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-beams/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-beams/blob/main/cobol/README.md)

A beam is a long, stiff bar that carries weight, like a joist under a floor or a shelf on a wall. When a weight sits on a beam, the beam bends a little. This library tells you how much it bends and how hard the beam and its supports work. You give it the length of the beam, how it is held and what weight it carries. It gives back numbers that you can check against a limit. Engineers, builders, students and design programs use it. For example, give it a 4 metre beam on two supports with a weight of 10 kilonewtons in the middle (a kilonewton is a force of about 100 kilograms of weight). It answers that each support carries 5 kilonewtons.

## Install

The `ricemath.beams` namespace is not published on File Exchange or as an Octave package.
Build the C-library MEX gateway and generated functions from this checkout. Packages require
Octave >= 8.0.0 and a MEX built for the recipient's operating system, architecture and Octave ABI.

The commands below build on Linux. A MEX file is the compiled gateway that connects the functions to the C library.
Build a separate MEX file for each operating system, processor, and MATLAB or Octave interface.
MATLAB uses the R2018a MEX interface; MATLAB execution is not checked here.

### Octave

From the repository root on Linux, with Cargo, a C compiler, Octave and `mkoctfile` installed:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-beams-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_beams_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_beams_mex.mex
```

For checkout use, add the functions and the compiled gateway to the path:

```matlab
addpath(fullfile(pwd, 'matlab/src'), fullfile(pwd, 'matlab/generated'), ...
        fullfile(pwd, 'target/matlab'));
```

To build and install a local package instead, use a new Octave session without those source paths:

```octave
root = pwd();
addpath(fullfile(root, 'matlab/pkg'));
archive = build_pkg(tempname(), fullfile(root, 'target/matlab/ricemath_beams_mex.mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-beams');
r = ricemath.beams.influence_reaction_a(8, 2);
```

`build_pkg(out_dir, mex_file)` returns `ricemath-beams-0.2.0.tar.gz` under an external `out_dir`.
Use an output folder outside the checkout. To remove the package:
`pkg('unload', 'ricemath-beams'); pkg('uninstall', '-local', 'ricemath-beams');`.


### MATLAB

Build the C static library for the MATLAB host first. On Linux, with a configured MATLAB C compiler,
create `target/matlab` and run this command from the repository root in MATLAB:

```matlab
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_beams_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', '-output', 'ricemath_beams_mex');
addpath(fullfile(pwd, 'matlab/src'), fullfile(pwd, 'matlab/generated'), ...
        fullfile(pwd, 'target/matlab'));
```

Use the host's static library/linker options and separate MATLAB/Octave MEX binaries.
MATLAB is not run by the test suite. Check the build in MATLAB before use.

## Quick start

After the install steps, run this complete program from the checkout root. You can also run `eval(fileread('matlab/examples/example.m'))`.

```matlab
% EXAMPLE  Reactions, response, influence, moving loads, and a recoverable error.
% Copyright (c) 2026 Kevin J. Rice
beam = [1 6 10 0 0];
r = ricemath.beams.reactions(beam);
fprintf('reactions %.12g %.12g\n', r.force_a, r.force_b);
r = ricemath.beams.at(beam, 3, 210e6, 8e-5);
fprintf('midspan %.12g %.12g\n', r.moment, r.deflection);
r = ricemath.beams.influence_reaction_a(single(8), 2);
fprintf('influence single %.12g\n', r);
r = ricemath.beams.moving_max_moment_at(8, 4, [10 20], 2);
fprintf('moving %.12g %.12g %.12g\n', r.value, r.section, r.front);
r = ricemath.beams.continuous_span_ends([4 3 0 0; 4 3 0 0]);
fprintf('span ends %.12g %.12g\n', r.moment_right(1), r.moment_right(2));
[~, err] = ricemath.beams.influence_reaction_a(-1, 0);
fprintf('error %.12g %s %s\n', err.status, err.kind_name, err.field);
```

<!-- expected output of matlab/examples/example.m -->
```text
reactions 30 30
midspan 45 -0.0100446428571
influence single 0.75
moving 50 4 6
span ends -6 0
error 257 invalid_input span
```

This second program catches an error and prints its identifier.

```matlab
try
    ricemath.beams.influence_reaction_a(-1, 0);
catch err
    fprintf('%s\n', err.identifier);
end
```
<!-- result of the program above -->
```text
ricemath:beams:invalid_input
```

## Functions

A finite number is neither infinity nor NaN (a value that is not a number).
A scalar is one number. An array is a group of numbers with a size, such as 1-by-3.

- **Beam**: a long bar that carries weight across a gap.
- **Span**: the distance between two supports.
- **Support**: a place that holds the beam up. A simple support lets the beam turn. A fixed support holds the beam firmly and stops it from turning.
- **Cantilever**: a beam that is held at one end only. The other end is free.
- **Propped cantilever**: a beam that is fixed at one end and rests on a simple support at the other end.
- **Overhang**: the part of a beam that reaches past a support.
- **Continuous beam**: one beam that lies over three or more supports.
- **Force**: a push or a pull. A weight is a force that pulls down. Down is positive in this library.
- **Kilonewton (kN)**: a unit of force. One kilonewton is about the weight of 100 kilograms.
- **Point force**: a force that acts at one place.
- **Even (uniform) load**: a load that is spread equally along the beam. It is given as force for each unit of length.
- **Couple**: a pure twist at one place. It is given as force times length. Clockwise is positive.
- **Reaction**: the force with which a support pushes back on the beam.
- **Shear**: the sideways cutting force inside the beam at one place.
- **Bending moment**: how hard the load tries to bend the beam at one place. It is positive when the beam sags.
- **Slope**: how much the beam is tilted at one place, in radians.
- **Deflection**: how far the beam moves from its straight line. It is negative when the beam bends down.
- **Modulus of elasticity (`e`)**: how stiff the material is. Steel is stiffer than wood.
- **Second moment of area (`i`)**: how stiff the shape of the cross section is. A tall beam is stiffer than a flat one.
- **Influence line**: a graph that shows what one unit weight does at one place when it stands at each position of the beam.
- **Axle train**: a row of wheel loads, like a truck, that drives over the beam.
- **Superposition**: adding the effects of single loads to get the effect of all loads.
- **Units**: the library has no units. Use one set of units for all inputs. Metres and kilonewtons are a good choice.
- **Result**: a numeric value or a struct of numeric fields. An invalid call throws an exception. The two-output form returns a C error record.

L denotes your length unit. F denotes your force unit. A radian is a unit of angle.
Positions start at the left end. Positive loads act down. Positive couples act clockwise.
Support reactions act up. A positive moment makes the beam sag.
Positive deflection acts up. Positive slope is counterclockwise.
At a point force, shear uses the value on the right side. At a couple, moment uses the right side.
At the right end, shear excludes the right support force.
For end-moment and fixed-end beam kinds, the moment at the right end includes the specified end moment.
Extreme values keep their signs. A tie uses the smaller position.

The table links to each function. All examples use metres and kilonewtons.
Steel has `e = 210e6` kN/m² in the examples. `i = 8e-5` m⁴ describes the beam section.

| Function | Call |
|---|---|
| [reactions](#reactions) | `ricemath.beams.reactions(beam)` |
| [at](#at) | `ricemath.beams.at(beam, x, e, i)` |
| [extremes](#extremes) | `ricemath.beams.extremes(beam, e, i)` |
| [search_extremes](#search_extremes) | `ricemath.beams.search_extremes(beam, e, i, couples)` |
| [loaded_reactions](#loaded_reactions) | `ricemath.beams.loaded_reactions(length, supports, loads)` |
| [loaded_at](#loaded_at) | `ricemath.beams.loaded_at(length, supports, loads, x, e, i)` |
| [loaded_extremes](#loaded_extremes) | `ricemath.beams.loaded_extremes(length, supports, loads, e, i)` |
| [influence_reaction_a](#influence_reaction_a) | `ricemath.beams.influence_reaction_a(span, load_x)` |
| [influence_reaction_b](#influence_reaction_b) | `ricemath.beams.influence_reaction_b(span, load_x)` |
| [influence_shear](#influence_shear) | `ricemath.beams.influence_shear(span, section, load_x)` |
| [influence_moment](#influence_moment) | `ricemath.beams.influence_moment(span, section, load_x)` |
| [influence_deflection](#influence_deflection) | `ricemath.beams.influence_deflection(span, section, load_x, e, i)` |
| [influence_slope](#influence_slope) | `ricemath.beams.influence_slope(span, section, load_x, e, i)` |
| [moving_max_moment_at](#moving_max_moment_at) | `ricemath.beams.moving_max_moment_at(span, section, axles, spacings)` |
| [moving_max_moment](#moving_max_moment) | `ricemath.beams.moving_max_moment(span, axles, spacings)` |
| [continuous_span_ends](#continuous_span_ends) | `ricemath.beams.continuous_span_ends(spans)` |
| [continuous_at](#continuous_at) | `ricemath.beams.continuous_at(spans, span, x, e, i)` |
| [continuous_extremes](#continuous_extremes) | `ricemath.beams.continuous_extremes(spans, e, i)` |
| [stiffness_solve](#stiffness_solve) | `ricemath.beams.stiffness_solve(spans, supports, loads)` |
| [stiffness_at](#stiffness_at) | `ricemath.beams.stiffness_at(spans, supports, loads, span, x)` |
| [version](#version) | `ricemath.beams.version()` |
| [functions](#functions) | `ricemath.beams.functions()` |

### `reactions`

**In plain words:** Answers: how hard does each support push or hold the beam? Use it to size a post or a bolt.

**Call:** `r = ricemath.beams.reactions(beam)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `beam` | real five-entry vector | mixed | Beam kind and four values | Five entries; see beam table below |

Full real numeric and logical classes are accepted; integer inputs convert to `double`. Any `single` input selects single precision for the whole call and for its numeric result fields. Use scalar parameters and the record or vector sizes in the table.

**Result:** A scalar struct. Each numeric field is 1-by-1. `force_a`, `force_b`: upward forces (F). `moment_a`, `moment_b`: holding moments (F·L), zero at simple supports.

**Errors:** `ricemath:beams:invalid_input`: an input violates the limits above; correct that input. `ricemath:beams:no_value`: a result overflows; use a consistent unit system with smaller numbers. `ricemath:beams:argument`: correct an input class, array size, kind code or index. Other gateway failures use `ricemath:beams:null_pointer`, `ricemath:beams:panic` or `ricemath:beams:unknown_error`; check the installation and report the call.

**Example:**

```matlab
r = ricemath.beams.reactions([1 6 10 0 0]);
fprintf('%.12g %.12g %.12g %.12g\n', r.force_a(1), r.force_b(1), r.moment_a(1), r.moment_b(1));
```
<!-- result of the program above -->
```text
30 30 0 0
```

**Method:** Uses the statics of the beam and the textbook equations of its type.

### `at`

**In plain words:** Answers: what are shear, bending moment, slope and deflection at one place of the beam? Use it to draw a diagram.

**Call:** `r = ricemath.beams.at(beam, x, e, i)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `beam` | real five-entry vector | mixed | Beam kind and four values | Five entries; see beam table below |
| `x` | real numeric scalar | L | Position from the left end | Finite; 0 to beam length |
| `e` | real numeric scalar | F/L² | Modulus of elasticity | Finite and greater than 0 |
| `i` | real numeric scalar | L⁴ | Second moment of area | Finite and greater than 0 |

Full real numeric and logical classes are accepted; integer inputs convert to `double`. Any `single` input selects single precision for the whole call and for its numeric result fields. Use scalar parameters and the record or vector sizes in the table.

**Result:** A scalar struct. Each numeric field is 1-by-1. `shear` (F), `moment` (F·L), `slope` (radians), `deflection` (L, upward).

**Errors:** `ricemath:beams:invalid_input`: an input violates the limits above; correct that input. `ricemath:beams:no_value`: a result overflows; use a consistent unit system with smaller numbers. `ricemath:beams:argument`: correct an input class, array size, kind code or index. Other gateway failures use `ricemath:beams:null_pointer`, `ricemath:beams:panic` or `ricemath:beams:unknown_error`; check the installation and report the call.

**Example:**

```matlab
r = ricemath.beams.at([1 6 10 0 0], 3, 210e6, 8e-5);
fprintf('%.12g %.12g %.12g %.12g\n', r.shear(1), r.moment(1), r.slope(1), r.deflection(1));
```
<!-- result of the program above -->
```text
0 45 -0 -0.0100446428571
```

**Method:** Evaluates the textbook equations of the beam type at `x`.

### `extremes`

**In plain words:** Answers: what is the largest bending moment, and the largest bend, of this beam, and where are they? Types that have an exact form give it directly.

**Call:** `r = ricemath.beams.extremes(beam, e, i)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `beam` | real five-entry vector | mixed | Beam kind and four values | Five entries; see beam table below |
| `e` | real numeric scalar | F/L² | Modulus of elasticity | Finite and greater than 0 |
| `i` | real numeric scalar | L⁴ | Second moment of area | Finite and greater than 0 |

Full real numeric and logical classes are accepted; integer inputs convert to `double`. Any `single` input selects single precision for the whole call and for its numeric result fields. Use scalar parameters and the record or vector sizes in the table.

**Result:** A scalar struct. Each numeric field is 1-by-1. `moment_value` (F·L), `moment_x` (L), `deflection_value` (L, upward), `deflection_x` (L). Values keep their signs. Ties use the smaller position.

**Errors:** `ricemath:beams:invalid_input`: an input violates the limits above; correct that input. `ricemath:beams:no_value`: a result overflows; use a consistent unit system with smaller numbers. `ricemath:beams:argument`: correct an input class, array size, kind code or index. Other gateway failures use `ricemath:beams:null_pointer`, `ricemath:beams:panic` or `ricemath:beams:unknown_error`; check the installation and report the call.

**Example:**

```matlab
r = ricemath.beams.extremes([1 6 10 0 0], 210e6, 8e-5);
fprintf('%.12g %.12g %.12g %.12g\n', r.moment_value(1), r.moment_x(1), r.deflection_value(1), r.deflection_x(1));
```
<!-- result of the program above -->
```text
45 3 -0.0100446428571 3
```

**Method:** Uses an exact peak formula where available and a bounded search for the other beam kinds.

### `search_extremes`

**In plain words:** Answers: where is the bending moment largest, and where does the beam bend most? Use it for a beam type that has no exact answer.

**Call:** `r = ricemath.beams.search_extremes(beam, e, i, couples)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `beam` | real five-entry vector | mixed | Beam kind and four values | Five entries; see beam table below |
| `e` | real numeric scalar | F/L² | Modulus of elasticity | Finite and greater than 0 |
| `i` | real numeric scalar | L⁴ | Second moment of area | Finite and greater than 0 |
| `couples` | real row or column vector | L | Positions of all applied couples | Finite; 0 to total beam length |

Full real numeric and logical classes are accepted; integer inputs convert to `double`. Any `single` input selects single precision for the whole call and for its numeric result fields. Use scalar parameters and the record or vector sizes in the table.

**Result:** A scalar struct. Each numeric field is 1-by-1. `moment_value` (F·L), `moment_x` (L), `deflection_value` (L, upward), `deflection_x` (L). Values keep their signs. Ties use the smaller position.

**Errors:** `ricemath:beams:invalid_input`: an input violates the limits above; correct that input. `ricemath:beams:no_value`: a result overflows; use a consistent unit system with smaller numbers. `ricemath:beams:argument`: correct an input class, array size, kind code or index. Other gateway failures use `ricemath:beams:null_pointer`, `ricemath:beams:panic` or `ricemath:beams:unknown_error`; check the installation and report the call.

**Example:**

```matlab
r = ricemath.beams.search_extremes([8 4 3 0 0], 210e6, 8e-5, 4);
fprintf('%.12g %.12g %.12g %.12g\n', r.moment_value(1), r.moment_x(1), r.deflection_value(1), r.deflection_x(1));
```
<!-- result of the program above -->
```text
-3 0 -0.00142857142857 4
```

**Method:** Looks at many points of the beam and refines the best ones. It can miss two peaks very close together.

### `loaded_reactions`

**In plain words:** Answers: how hard does each support push or hold the beam? Use it to size a post or a bolt.

**Call:** `r = ricemath.beams.loaded_reactions(length, supports, loads)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `length` | real numeric scalar | L | Total beam length | Finite and greater than 0 |
| `supports` | real numeric scalar | none | Support pair code | Integer 0 to 3; see list below |
| `loads` | real N-by-5 matrix | mixed | Point, couple or distributed loads | N-by-5; see load rows below |

Full real numeric and logical classes are accepted; integer inputs convert to `double`. Any `single` input selects single precision for the whole call and for its numeric result fields. Use scalar parameters and the record or vector sizes in the table.

**Result:** A scalar struct. Each numeric field is 1-by-1. `force_a`, `force_b`: upward forces (F). `moment_a`, `moment_b`: holding moments (F·L), zero at simple supports.

**Errors:** `ricemath:beams:invalid_input`: an input violates the limits above; correct that input. `ricemath:beams:no_value`: a result overflows; use a consistent unit system with smaller numbers. `ricemath:beams:argument`: correct an input class, array size, kind code or index. Other gateway failures use `ricemath:beams:null_pointer`, `ricemath:beams:panic` or `ricemath:beams:unknown_error`; check the installation and report the call.

**Example:**

```matlab
r = ricemath.beams.loaded_reactions(6, 0, [0 3 60 0 0]);
fprintf('%.12g %.12g %.12g %.12g\n', r.force_a(1), r.force_b(1), r.moment_a(1), r.moment_b(1));
```
<!-- result of the program above -->
```text
30 30 0 0
```

**Method:** Adds the effects of loads with singularity functions and solves the support conditions.

### `loaded_at`

**In plain words:** Answers: what are shear, bending moment, slope and deflection at one place of the beam? Use it to draw a diagram.

**Call:** `r = ricemath.beams.loaded_at(length, supports, loads, x, e, i)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `length` | real numeric scalar | L | Total beam length | Finite and greater than 0 |
| `supports` | real numeric scalar | none | Support pair code | Integer 0 to 3; see list below |
| `loads` | real N-by-5 matrix | mixed | Point, couple or distributed loads | N-by-5; see load rows below |
| `x` | real numeric scalar | L | Position from the left end | Finite; 0 to beam length |
| `e` | real numeric scalar | F/L² | Modulus of elasticity | Finite and greater than 0 |
| `i` | real numeric scalar | L⁴ | Second moment of area | Finite and greater than 0 |

Full real numeric and logical classes are accepted; integer inputs convert to `double`. Any `single` input selects single precision for the whole call and for its numeric result fields. Use scalar parameters and the record or vector sizes in the table.

**Result:** A scalar struct. Each numeric field is 1-by-1. `shear` (F), `moment` (F·L), `slope` (radians), `deflection` (L, upward).

**Errors:** `ricemath:beams:invalid_input`: an input violates the limits above; correct that input. `ricemath:beams:no_value`: a result overflows; use a consistent unit system with smaller numbers. `ricemath:beams:argument`: correct an input class, array size, kind code or index. Other gateway failures use `ricemath:beams:null_pointer`, `ricemath:beams:panic` or `ricemath:beams:unknown_error`; check the installation and report the call.

**Example:**

```matlab
r = ricemath.beams.loaded_at(6, 0, [0 3 60 0 0], 3, 210e6, 8e-5);
fprintf('%.12g %.12g %.12g %.12g\n', r.shear(1), r.moment(1), r.slope(1), r.deflection(1));
```
<!-- result of the program above -->
```text
-30 90 0 -0.0160714285714
```

**Method:** Adds the effects of loads with singularity functions and solves the support conditions.

### `loaded_extremes`

**In plain words:** Answers: where is the bending moment largest, and where does the beam bend most? Use it for a beam type that has no exact answer.

**Call:** `r = ricemath.beams.loaded_extremes(length, supports, loads, e, i)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `length` | real numeric scalar | L | Total beam length | Finite and greater than 0 |
| `supports` | real numeric scalar | none | Support pair code | Integer 0 to 3; see list below |
| `loads` | real N-by-5 matrix | mixed | Point, couple or distributed loads | N-by-5; see load rows below |
| `e` | real numeric scalar | F/L² | Modulus of elasticity | Finite and greater than 0 |
| `i` | real numeric scalar | L⁴ | Second moment of area | Finite and greater than 0 |

Full real numeric and logical classes are accepted; integer inputs convert to `double`. Any `single` input selects single precision for the whole call and for its numeric result fields. Use scalar parameters and the record or vector sizes in the table.

**Result:** A scalar struct. Each numeric field is 1-by-1. `moment_value` (F·L), `moment_x` (L), `deflection_value` (L, upward), `deflection_x` (L). Values keep their signs. Ties use the smaller position.

**Errors:** `ricemath:beams:invalid_input`: an input violates the limits above; correct that input. `ricemath:beams:no_value`: a result overflows; use a consistent unit system with smaller numbers. `ricemath:beams:argument`: correct an input class, array size, kind code or index. Other gateway failures use `ricemath:beams:null_pointer`, `ricemath:beams:panic` or `ricemath:beams:unknown_error`; check the installation and report the call.

**Example:**

```matlab
r = ricemath.beams.loaded_extremes(6, 0, [0 3 60 0 0], 210e6, 8e-5);
fprintf('%.12g %.12g %.12g %.12g\n', r.moment_value(1), r.moment_x(1), r.deflection_value(1), r.deflection_x(1));
```
<!-- result of the program above -->
```text
90 3 -0.0160714285714 3
```

**Method:** Adds the effects of loads with singularity functions and solves the support conditions.

### `influence_reaction_a`

**In plain words:** Answers: how much of a moving weight does the left support carry? You get a number for each place of the weight. Multiply it by the weight.

**Call:** `r = ricemath.beams.influence_reaction_a(span, load_x)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `span` | real numeric scalar or array | L | Distance between simple supports | Finite and greater than 0 |
| `load_x` | real numeric scalar or array | L | Unit force position from the left | Finite; 0 to span |

Full real numeric and logical classes are accepted; integer inputs convert to `double`. Any `single` input selects single precision for the whole call and for its numeric result fields. Scalars expand to the size of an array input. All nonscalar inputs must have the same size.

**Result:** A numeric array with the input size. Left upward reaction per unit downward force (dimensionless).

**Errors:** `ricemath:beams:invalid_input`: an input violates the limits above; correct that input. `ricemath:beams:no_value`: a result overflows; use a consistent unit system with smaller numbers. `ricemath:beams:argument`: correct an input class, array size, kind code or index. Other gateway failures use `ricemath:beams:null_pointer`, `ricemath:beams:panic` or `ricemath:beams:unknown_error`; check the installation and report the call.

**Example:**

```matlab
r = ricemath.beams.influence_reaction_a(8, 2);
fprintf('%.12g\n', r);
```
<!-- result of the program above -->
```text
0.75
```

**Method:** Uses the statics of a simple span: the two supports share the force by the distance to the force.

### `influence_reaction_b`

**In plain words:** Answers: how much of a moving weight does the right support carry? You get a number for each place of the weight. Multiply it by the weight.

**Call:** `r = ricemath.beams.influence_reaction_b(span, load_x)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `span` | real numeric scalar or array | L | Distance between simple supports | Finite and greater than 0 |
| `load_x` | real numeric scalar or array | L | Unit force position from the left | Finite; 0 to span |

Full real numeric and logical classes are accepted; integer inputs convert to `double`. Any `single` input selects single precision for the whole call and for its numeric result fields. Scalars expand to the size of an array input. All nonscalar inputs must have the same size.

**Result:** A numeric array with the input size. Right upward reaction per unit downward force (dimensionless).

**Errors:** `ricemath:beams:invalid_input`: an input violates the limits above; correct that input. `ricemath:beams:no_value`: a result overflows; use a consistent unit system with smaller numbers. `ricemath:beams:argument`: correct an input class, array size, kind code or index. Other gateway failures use `ricemath:beams:null_pointer`, `ricemath:beams:panic` or `ricemath:beams:unknown_error`; check the installation and report the call.

**Example:**

```matlab
r = ricemath.beams.influence_reaction_b(8, 2);
fprintf('%.12g\n', r);
```
<!-- result of the program above -->
```text
0.25
```

**Method:** Uses the statics of a simple span: the two supports share the force by the distance to the force.

### `influence_shear`

**In plain words:** Answers: how much shear (the sideways cutting force) does a moving weight cause at one chosen section of the beam? Multiply the result by the weight.

**Call:** `r = ricemath.beams.influence_shear(span, section, load_x)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `span` | real numeric scalar or array | L | Distance between simple supports | Finite and greater than 0 |
| `section` | real numeric scalar or array | L | Section position from the left | Finite; 0 to span |
| `load_x` | real numeric scalar or array | L | Unit force position from the left | Finite; 0 to span |

Full real numeric and logical classes are accepted; integer inputs convert to `double`. Any `single` input selects single precision for the whole call and for its numeric result fields. Scalars expand to the size of an array input. All nonscalar inputs must have the same size.

**Result:** A numeric array with the input size. Section shear per unit downward force (dimensionless).

**Errors:** `ricemath:beams:invalid_input`: an input violates the limits above; correct that input. `ricemath:beams:no_value`: a result overflows; use a consistent unit system with smaller numbers. `ricemath:beams:argument`: correct an input class, array size, kind code or index. Other gateway failures use `ricemath:beams:null_pointer`, `ricemath:beams:panic` or `ricemath:beams:unknown_error`; check the installation and report the call.

**Example:**

```matlab
r = ricemath.beams.influence_shear(8, 4, 2);
fprintf('%.12g\n', r);
```
<!-- result of the program above -->
```text
-0.25
```

**Method:** Uses the statics of a simple span: the shear is the left support force, less the unit force when it is left of the section.

### `influence_moment`

**In plain words:** Answers: how much bending moment does a moving weight cause at one chosen section of the beam? Multiply the result by the weight.

**Call:** `r = ricemath.beams.influence_moment(span, section, load_x)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `span` | real numeric scalar or array | L | Distance between simple supports | Finite and greater than 0 |
| `section` | real numeric scalar or array | L | Section position from the left | Finite; 0 to span |
| `load_x` | real numeric scalar or array | L | Unit force position from the left | Finite; 0 to span |

Full real numeric and logical classes are accepted; integer inputs convert to `double`. Any `single` input selects single precision for the whole call and for its numeric result fields. Scalars expand to the size of an array input. All nonscalar inputs must have the same size.

**Result:** A numeric array with the input size. Section moment per unit downward force (L).

**Errors:** `ricemath:beams:invalid_input`: an input violates the limits above; correct that input. `ricemath:beams:no_value`: a result overflows; use a consistent unit system with smaller numbers. `ricemath:beams:argument`: correct an input class, array size, kind code or index. Other gateway failures use `ricemath:beams:null_pointer`, `ricemath:beams:panic` or `ricemath:beams:unknown_error`; check the installation and report the call.

**Example:**

```matlab
r = ricemath.beams.influence_moment(8, 4, 2);
fprintf('%.12g\n', r);
```
<!-- result of the program above -->
```text
1
```

**Method:** Uses the statics of a simple span: the moment is the moment of the forces on one side of the section.

### `influence_deflection`

**In plain words:** Answers: how far does the beam bend at one chosen section when a moving weight stands at a given place? Multiply the result by the weight.

**Call:** `r = ricemath.beams.influence_deflection(span, section, load_x, e, i)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `span` | real numeric scalar or array | L | Distance between simple supports | Finite and greater than 0 |
| `section` | real numeric scalar or array | L | Section position from the left | Finite; 0 to span |
| `load_x` | real numeric scalar or array | L | Unit force position from the left | Finite; 0 to span |
| `e` | real numeric scalar or array | F/L² | Modulus of elasticity | Finite and greater than 0 |
| `i` | real numeric scalar or array | L⁴ | Second moment of area | Finite and greater than 0 |

Full real numeric and logical classes are accepted; integer inputs convert to `double`. Any `single` input selects single precision for the whole call and for its numeric result fields. Scalars expand to the size of an array input. All nonscalar inputs must have the same size.

**Result:** A numeric array with the input size. Upward deflection per unit downward force (L/F).

**Errors:** `ricemath:beams:invalid_input`: an input violates the limits above; correct that input. `ricemath:beams:no_value`: a result overflows; use a consistent unit system with smaller numbers. `ricemath:beams:argument`: correct an input class, array size, kind code or index. Other gateway failures use `ricemath:beams:null_pointer`, `ricemath:beams:panic` or `ricemath:beams:unknown_error`; check the installation and report the call.

**Example:**

```matlab
r = ricemath.beams.influence_deflection(8, 4, 2, 210e6, 8e-5);
fprintf('%.12g\n', r);
```
<!-- result of the program above -->
```text
-0.000436507936508
```

**Method:** Uses the Euler-Bernoulli point-force deflection equation for a simply supported beam.

### `influence_slope`

**In plain words:** Answers: how much is the beam tilted at one chosen section when a moving weight stands at a given place? Multiply the result by the weight.

**Call:** `r = ricemath.beams.influence_slope(span, section, load_x, e, i)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `span` | real numeric scalar or array | L | Distance between simple supports | Finite and greater than 0 |
| `section` | real numeric scalar or array | L | Section position from the left | Finite; 0 to span |
| `load_x` | real numeric scalar or array | L | Unit force position from the left | Finite; 0 to span |
| `e` | real numeric scalar or array | F/L² | Modulus of elasticity | Finite and greater than 0 |
| `i` | real numeric scalar or array | L⁴ | Second moment of area | Finite and greater than 0 |

Full real numeric and logical classes are accepted; integer inputs convert to `double`. Any `single` input selects single precision for the whole call and for its numeric result fields. Scalars expand to the size of an array input. All nonscalar inputs must have the same size.

**Result:** A numeric array with the input size. Counterclockwise slope per unit downward force (radians/F).

**Errors:** `ricemath:beams:invalid_input`: an input violates the limits above; correct that input. `ricemath:beams:no_value`: a result overflows; use a consistent unit system with smaller numbers. `ricemath:beams:argument`: correct an input class, array size, kind code or index. Other gateway failures use `ricemath:beams:null_pointer`, `ricemath:beams:panic` or `ricemath:beams:unknown_error`; check the installation and report the call.

**Example:**

```matlab
r = ricemath.beams.influence_slope(8, 4, 2, 210e6, 8e-5);
fprintf('%.12g\n', r);
```
<!-- result of the program above -->
```text
2.97619047619e-05
```

**Method:** Uses the derivative of the Euler-Bernoulli point-force deflection equation for a simply supported beam.

### `moving_max_moment_at`

**In plain words:** Answers: what is the largest bending moment at one chosen section when a train of wheel loads drives over a beam? Use it to check one place of a bridge.

**Call:** `r = ricemath.beams.moving_max_moment_at(span, section, axles, spacings)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `span` | real numeric scalar | L | Distance between simple supports | Finite and greater than 0 |
| `section` | real numeric scalar | L | Section position from the left | Finite; 0 to span |
| `axles` | real row or column vector | F | Axle forces, front first | At least one; finite and at least 0 |
| `spacings` | real row or column vector | L | Distances between adjacent axles | One fewer than axles; finite and greater than 0 |

Full real numeric and logical classes are accepted; integer inputs convert to `double`. Any `single` input selects single precision for the whole call and for its numeric result fields. Use scalar parameters and the record or vector sizes in the table.

**Result:** A scalar struct. Each numeric field is 1-by-1. `value`: largest moment (F·L); `section`: its position (L); `front`: position of the first axle (L).

**Errors:** `ricemath:beams:invalid_input`: an input violates the limits above; correct that input. `ricemath:beams:no_value`: a result overflows; use a consistent unit system with smaller numbers. `ricemath:beams:length_mismatch`: correct the number of spacings. `ricemath:beams:argument`: correct an input class, array size, kind code or index. Other gateway failures use `ricemath:beams:null_pointer`, `ricemath:beams:panic` or `ricemath:beams:unknown_error`; check the installation and report the call.

**Example:**

```matlab
r = ricemath.beams.moving_max_moment_at(8, 4, [10 20], 2);
fprintf('%.12g %.12g %.12g\n', r.value(1), r.section(1), r.front(1));
```
<!-- result of the program above -->
```text
50 4 6
```

**Method:** Tries the train at the places where an axle is at the section or at a support, and keeps the largest moment.

### `moving_max_moment`

**In plain words:** Answers: what is the largest bending moment anywhere in the beam when a train of wheel loads drives over it, and where is it? The answer is not always at the middle.

**Call:** `r = ricemath.beams.moving_max_moment(span, axles, spacings)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `span` | real numeric scalar | L | Distance between simple supports | Finite and greater than 0 |
| `axles` | real row or column vector | F | Axle forces, front first | At least one; finite and at least 0 |
| `spacings` | real row or column vector | L | Distances between adjacent axles | One fewer than axles; finite and greater than 0 |

Full real numeric and logical classes are accepted; integer inputs convert to `double`. Any `single` input selects single precision for the whole call and for its numeric result fields. Use scalar parameters and the record or vector sizes in the table.

**Result:** A scalar struct. Each numeric field is 1-by-1. `value`: largest moment (F·L); `section`: its position (L); `front`: position of the first axle (L).

**Errors:** `ricemath:beams:invalid_input`: an input violates the limits above; correct that input. `ricemath:beams:no_value`: a result overflows; use a consistent unit system with smaller numbers. `ricemath:beams:length_mismatch`: correct the number of spacings. `ricemath:beams:argument`: correct an input class, array size, kind code or index. Other gateway failures use `ricemath:beams:null_pointer`, `ricemath:beams:panic` or `ricemath:beams:unknown_error`; check the installation and report the call.

**Example:**

```matlab
r = ricemath.beams.moving_max_moment(8, [10 20], 2);
fprintf('%.12g %.12g %.12g\n', r.value(1), r.section(1), r.front(1));
```
<!-- result of the program above -->
```text
50.4166666667 3.66666666667 5.66666666667
```

**Method:** Searches the places of the train that can give the largest moment and keeps the largest one.

### `continuous_span_ends`

**In plain words:** Answers: what bending moments and shear forces act at the supports of a beam that lies over three or more supports? Use it for a floor beam that rests on several walls.

**Call:** `r = ricemath.beams.continuous_span_ends(spans)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `spans` | real N-by-4 matrix | mixed | Rows of length, w, p, a | 1 to 16 rows; see span rows below |

Full real numeric and logical classes are accepted; integer inputs convert to `double`. Any `single` input selects single precision for the whole call and for its numeric result fields. Use scalar parameters and the record or vector sizes in the table.

**Result:** A scalar struct. Each field is N-by-1, one value per span. `moment_left`, `moment_right` (F·L), `shear_left`, `shear_right` (F), one value per span. Positions are local to each span. The example prints the first span.

**Errors:** `ricemath:beams:invalid_input`: an input violates the limits above; correct that input. `ricemath:beams:no_value`: a result overflows; use a consistent unit system with smaller numbers. `ricemath:beams:argument`: correct an input class, array size, kind code or index. Other gateway failures use `ricemath:beams:null_pointer`, `ricemath:beams:panic` or `ricemath:beams:unknown_error`; check the installation and report the call.

**Example:**

```matlab
r = ricemath.beams.continuous_span_ends([4 3 0 0; 4 3 0 0]);
fprintf('%.12g %.12g %.12g %.12g\n', r.moment_left(1), r.moment_right(1), r.shear_left(1), r.shear_right(1));
```
<!-- result of the program above -->
```text
0 -6 4.5 -7.5
```

**Method:** Uses the three-moment equation: a set of equations that links the moments at neighbouring supports.

### `continuous_at`

**In plain words:** Answers: what are shear, moment, slope and deflection at one place of a beam over several supports?

**Call:** `r = ricemath.beams.continuous_at(spans, span, x, e, i)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `spans` | real N-by-4 matrix | mixed | Rows of length, w, p, a | 1 to 16 rows; see span rows below |
| `span` | real numeric scalar | none | Span row index, counted from 0 | Integer; 0 to row count minus 1 |
| `x` | real numeric scalar | L | Position from the left end | Finite; 0 to beam length |
| `e` | real numeric scalar | F/L² | Modulus of elasticity | Finite and greater than 0 |
| `i` | real numeric scalar | L⁴ | Second moment of area | Finite and greater than 0 |

Full real numeric and logical classes are accepted; integer inputs convert to `double`. Any `single` input selects single precision for the whole call and for its numeric result fields. Use scalar parameters and the record or vector sizes in the table.

**Result:** A scalar struct. Each numeric field is 1-by-1. `shear` (F), `moment` (F·L), `slope` (radians), `deflection` (L, upward).

**Errors:** `ricemath:beams:invalid_input`: an input violates the limits above; correct that input. `ricemath:beams:no_value`: a result overflows; use a consistent unit system with smaller numbers. `ricemath:beams:argument`: correct an input class, array size, kind code or index. Other gateway failures use `ricemath:beams:null_pointer`, `ricemath:beams:panic` or `ricemath:beams:unknown_error`; check the installation and report the call.

**Example:**

```matlab
r = ricemath.beams.continuous_at([4 3 0 0; 4 3 0 0], 0, 2, 210e6, 8e-5);
fprintf('%.12g %.12g %.12g %.12g\n', r.shear(1), r.moment(1), r.slope(1), r.deflection(1));
```
<!-- result of the program above -->
```text
-1.5 3 5.95238095238e-05 -0.000238095238095
```

**Method:** Solves the three-moment equation for all spans, then adds the effect of the loads on the chosen span.

### `continuous_extremes`

**In plain words:** Answers: where are the largest bending moment and bend in each span of a beam over several supports?

**Call:** `r = ricemath.beams.continuous_extremes(spans, e, i)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `spans` | real N-by-4 matrix | mixed | Rows of length, w, p, a | 1 to 16 rows; see span rows below |
| `e` | real numeric scalar | F/L² | Modulus of elasticity | Finite and greater than 0 |
| `i` | real numeric scalar | L⁴ | Second moment of area | Finite and greater than 0 |

Full real numeric and logical classes are accepted; integer inputs convert to `double`. Any `single` input selects single precision for the whole call and for its numeric result fields. Use scalar parameters and the record or vector sizes in the table.

**Result:** A scalar struct. Each field is N-by-1, one value per span. `moment_value` (F·L), `moment_x` (L), `deflection_value` (L, upward), `deflection_x` (L). Values keep their signs. Ties use the smaller position. Positions are local to each span. The example prints the first span.

**Errors:** `ricemath:beams:invalid_input`: an input violates the limits above; correct that input. `ricemath:beams:no_value`: a result overflows; use a consistent unit system with smaller numbers. `ricemath:beams:argument`: correct an input class, array size, kind code or index. Other gateway failures use `ricemath:beams:null_pointer`, `ricemath:beams:panic` or `ricemath:beams:unknown_error`; check the installation and report the call.

**Example:**

```matlab
r = ricemath.beams.continuous_extremes([4 3 0 0; 4 3 0 0], 210e6, 8e-5);
fprintf('%.12g %.12g %.12g %.12g\n', r.moment_value(1), r.moment_x(1), r.deflection_value(1), r.deflection_x(1));
```
<!-- result of the program above -->
```text
-6 4 -0.000247594130552 1.68614066163
```

**Method:** Solves the three-moment equation and searches each span for the largest values.

### `stiffness_solve`

**In plain words:** Answers: what are the end forces, end moments, deflections and slopes of each span of a beam on several supports, by the general stiffness method?

**Call:** `r = ricemath.beams.stiffness_solve(spans, supports, loads)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `spans` | real N-by-3 matrix | mixed | Rows of length, e, i | 1 to 16 rows; length, e and i finite and greater than 0 |
| `supports` | real vector | none | Node codes, 0 free, 1 pinned, 2 fixed | N + 1 entries; the beam must not be a mechanism |
| `loads` | real M-by-6 matrix, or empty | mixed | Rows of span index, kind, args(1:4) | Span index counted from 0; kind 0 point, 1 couple, 2 distributed |

Full real numeric and logical classes are accepted; integer inputs convert to `double`. Any `single` input selects single precision for the whole call and for its numeric result fields. Use the record or vector sizes in the table.

**Result:** A scalar struct. Each numeric field is an N-by-1 column, one row per span. `force_a`, `force_b` (F), `moment_a`, `moment_b` (F·L), `deflection_a`, `deflection_b` (L, upward) and `slope_a`, `slope_b` (radians).

**Errors:** `ricemath:beams:invalid_input`: an input violates the limits above, or the supports make a mechanism; correct that input. `ricemath:beams:no_value`: a result overflows; use a consistent unit system with smaller numbers. `ricemath:beams:argument`: correct an input class, array size, kind code or span index.

**Example:**

```matlab
r = ricemath.beams.stiffness_solve([4 1 1; 4 1 1], [1 1 1], [0 2 0 4 3 3; 1 2 0 4 3 3]);
fprintf('%.12g %.12g %.12g\n', r.moment_b(1), r.force_a(1), r.force_b(1) + r.force_a(2));
```
<!-- result of the program above -->
```text
-6 4.5 15
```

**Method:** Uses the direct stiffness method with the cubic element of an Euler-Bernoulli span; the loads enter through fixed-end values.

### `stiffness_at`

**In plain words:** Answers: what are shear, moment, slope and deflection at one place of a beam on several supports, by the general stiffness method?

**Call:** `r = ricemath.beams.stiffness_at(spans, supports, loads, span, x)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `spans` | real N-by-3 matrix | mixed | Rows of length, e, i | 1 to 16 rows; length, e and i finite and greater than 0 |
| `supports` | real vector | none | Node codes, 0 free, 1 pinned, 2 fixed | N + 1 entries; the beam must not be a mechanism |
| `loads` | real M-by-6 matrix, or empty | mixed | Rows of span index, kind, args(1:4) | Span index counted from 0; kind 0 point, 1 couple, 2 distributed |
| `span` | real numeric scalar | none | Span row index, counted from 0 | Integer; 0 to row count minus 1 |
| `x` | real numeric scalar | L | Position from the left node of that span | Finite; 0 to the span length |

Full real numeric and logical classes are accepted; integer inputs convert to `double`. Any `single` input selects single precision for the whole call and for its numeric result fields. Use the record or vector sizes in the table.

**Result:** A scalar struct. Each numeric field is 1-by-1. `shear` (F), `moment` (F·L), `slope` (radians), `deflection` (L, upward).

**Errors:** `ricemath:beams:invalid_input`: an input violates the limits above, or the supports make a mechanism; correct that input. `ricemath:beams:no_value`: a result overflows; use a consistent unit system with smaller numbers. `ricemath:beams:argument`: correct an input class, array size, kind code or span index.

**Example:**

```matlab
r = ricemath.beams.stiffness_at([4 1 1; 4 1 1], [1 1 1], [0 2 0 4 3 3; 1 2 0 4 3 3], 0, 2);
fprintf('%.12g %.12g %.12g %.12g\n', r.shear, r.moment, r.slope, r.deflection);
```
<!-- result of the program above -->
```text
-1.5 3 1 -4
```

**Method:** Solves the node displacements by the stiffness method, then adds the effect of the loads on the chosen span.

### `version`

**In plain words:** Tells you the version of the beam library that is loaded.

**Call:** `r = ricemath.beams.version()`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| none | none | none | No inputs | none |

**Result:** A character row vector with the version. It has no unit.

**Errors:** No numeric validation errors. Install the MEX gateway and add its folder to the path before calling.

**Example:**

```matlab
r = ricemath.beams.version();
fprintf('%s\n', r);
```
<!-- result of the program above -->
```text
0.2.0
```

**Method:** Returns the version string from the C library.

### `functions`

**In plain words:** Lists the beam calculation functions that you can call.

**Call:** `r = ricemath.beams.functions()`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| none | none | none | No inputs | none |

**Result:** A column cell array of character vectors with the names of the computing functions. It has no unit.

**Errors:** No numeric validation errors. Install the MEX gateway and add its folder to the path before calling.

**Example:**

```matlab
r = ricemath.beams.functions();
fprintf('%d\n', numel(r));
```
<!-- result of the program above -->
```text
21
```

**Method:** Returns the list of computing names supported by the gateway.

### Input records

A `beam` has five entries: `[kind arg1 arg2 arg3 arg4]`.
Use the following table. Fill unused entries with zero.

| Kind | Beam | Constructor values after the kind |
|---|---|---|
| 0 | `SimplePoint` | span, a, p |
| 1 | `SimpleUniform` | span, w |
| 2 | `SimplePartialUniform` | span, a1, a2, w |
| 3 | `SimpleTriangular` | span, w |
| 4 | `SimpleCouple` | span, a, m |
| 5 | `SimpleEndMoments` | span, moment_a, moment_b |
| 6 | `CantileverPoint` | length, a, p |
| 7 | `CantileverUniform` | length, w |
| 8 | `CantileverEndCouple` | length, m |
| 9 | `CantileverPartialUniform` | length, a1, a2, w |
| 10 | `CantileverTriangular` | length, w |
| 11 | `FixedPoint` | span, a, p |
| 12 | `FixedUniform` | span, w |
| 13 | `ProppedPoint` | span, a, p |
| 14 | `ProppedUniform` | span, w |
| 15 | `OverhangPoint` | span, overhang, p |
| 16 | `OverhangUniform` | span, overhang, w |

Lengths `span`, `length` and `overhang` are in L and must be finite and greater than 0.
Positions `a`, `a1`, `a2` are in L and must be inside the total beam length.
A partial load requires `a2 > a1`.
For an overhang, total length is `span + overhang`.
Forces `p` are in F. Loads `w` are in F/L. Couples `m` and end moments are in F·L.
All loads must be finite. Positive forces act down. Positive couples act clockwise.
A triangular load increases from zero at the left end to `w` at the right end.

`loads` has N-by-5 rows. Each row is one of these records:

| Load | Row | Limits |
|---|---|---|
| Point force | `[0 a p 0 0]` | `a` in [0, length]; finite `p` (F) |
| Couple | `[1 a m 0 0]` | `a` in [0, length]; finite `m` (F·L) |
| Straight-line distributed load | `[2 a1 a2 w1 w2]` | 0 <= a1 < a2 <= length; finite w1, w2 (F/L) |

Use `zeros(0, 5)` for no loads.
Support codes: 0 means two simple supports; 1 means fixed left and free right;
2 means fixed at both ends; 3 means fixed left and simple right.

Each `spans` row is `[length w p a]`.
Length (L) is finite and greater than 0. The load `w` (F/L) and force `p` (F) are finite.
The force position `a` (L) is finite and in [0, length], even if `p` is zero.
All spans share `e` and `i`. The two end supports carry no moment.
Use a zero-based `span` index. Measure `x` from that span's left end.

For a train, `axles` lists forces front first. There is at least one axle.
Each force is finite and nonnegative. Each spacing is finite and greater than 0.
The number of spacings is one fewer than the number of axles.
Use `[]` for an empty spacing or couple vector.
Supply all couple positions to `search_extremes`, including end couples.

Not in this language: ExactNumber, Fraction, SimplePoint, SimpleUniform, SimplePartialUniform, SimpleTriangular, SimpleCouple, SimpleEndMoments, CantileverPoint, CantileverUniform, CantileverEndCouple, CantileverPartialUniform, CantileverTriangular, FixedPoint, FixedUniform, ProppedPoint, ProppedUniform, OverhangPoint, OverhangUniform, LoadedBeam, length

These bindings use numeric beam records. The beam table above lists the available kinds.

## Errors

`r = ricemath.beams.at(beam, x, e, i)` throws core errors. The two-output form `[r, err] = ...`
returns `err = []` on success, or `r = []` and an error struct on failure; one failed array element
discards the entire result. Fields: `status` (C code), `kind_name`, `field`, `reason`, `message`;
optional `expected`, `found`, `index` (uint64), `expected_value`, `found_value` (double) appear only
when valid in [C detail](https://github.com/ricemath/ricemath-beams/blob/main/docs/c-api.md#error-details).

Thrown identifiers have prefix `ricemath:beams:` and suffix `invalid_input`, `length_mismatch`,
`no_value`, `null_pointer`, `panic`, or `unknown_error`. Wrapper/gateway validation uses
`ricemath:beams:argument` (including malformed records and invalid kind/index codes), which throws
even with two outputs; the two-output form handles C outcomes only.

Use `try` and `catch` as in Quick start. Check the caught exception's `identifier` to choose how to recover.
The two-output error struct has these fields:

| Field | Meaning |
|---|---|
| `status` | C status code; zero means success |
| `kind_name` | Error category, such as `invalid_input` |
| `field` | Input name that needs correction |
| `reason`, `message` | Explanation of the failure |
| `expected`, `found` | Required and supplied counts, when present |
| `index` | Zero-based failing element index, when present |
| `expected_value`, `found_value` | Required and supplied numeric values, when present |

## Number types

`double` uses 64 bits per number (f64). `single` uses 32 bits per number (f32).
Use `double` for the larger number range. Use `single` when you need f32 results.
Complex and sparse inputs are rejected. One failed array element discards the entire result.
MATLAB and Octave use the same numeric and error rules. Their compiled MEX files are separate.
Octave also has the local package commands shown in Install.
Prefer `double` for continuous beams. Their equation solver can overflow with long spans in `single`.

```matlab
r = ricemath.beams.influence_reaction_a(single(8), [0 2 8]);
fprintf('%s %.12g %.12g %.12g\n', class(r), r);
```
<!-- result of the program above -->
```text
single 1 0.75 0
```

## Accuracy

The core results were compared with an 80-digit calculation and an independent exact calculation.
The largest scaled error in the published report is 1.135 for double and 1.123 for single.
A scaled error divides the absolute error by machine epsilon times the problem scale.
Machine epsilon is the gap from 1 to the next representable number. The scale uses the loads and lengths.
These values are not percentages or a bound for all inputs.
The C replay checks both precisions against Rust. MATLAB and Octave tests check selected bits and errors.
Full numerical reference replay through MATLAB and Octave is not covered.
See the [validation report](https://github.com/ricemath/ricemath-beams/blob/main/docs/validation-report.json).

Not in this language: influence_reaction_a_batch, influence_reaction_b_batch, influence_shear_batch, influence_moment_batch, BatchError, batch_kernel

The batch functions are in the Rust library only.

### `beam_check`

**In plain words:** Answers: what do the supports carry, how large is the shear, where and how large are the moment and the deflection, and how large is the bending stress? One call gives one record, so you do not select and join small functions.

**Call:** `ricemath.beams.beam_check(length, case_kind, a, load, e, i, extreme_fibre)`.

**Inputs:** Length, `e`, `i` and fibre distance are finite and positive. Codes 0..7
select simple point, simple uniform, cantilever point, cantilever uniform, fixed
point, fixed uniform, propped point and propped uniform. `load` is force or load
per length; `a` is the point position inside the span, ignored for uniform cases.
Use one consistent unit system. Scalars broadcast and any single input selects
single precision.

**Result:** A struct with the C result fields: reactions, largest shear, moment
and deflection extremes, stress, `span_ratio` and `has_span_ratio`. Zero deflection
gives NaN for `span_ratio` and zero for `has_span_ratio`.

**Errors:** Rejected inputs raise the usual package error. A second output
returns error detail instead.

**Example:**

```matlab
r = ricemath.beams.beam_check(4, 1, 0, 0, 1, 1, 1);
fprintf('%g %g\n', r.largest_shear, r.has_span_ratio);
```
<!-- result of the program above -->
```text
0 0
```

**Method:** Calls the C whole beam calculation, using the component beam's
reactions and extremes, and a bounded search for propped point loads.

## Release notes

### Unreleased

- MATLAB and Octave functions are available from this checkout through the C library.
- No File Exchange or Octave registry release is available.

See the [full changelog](https://github.com/ricemath/ricemath-beams/blob/main/CHANGELOG.md).

## Help

Report a problem on the [issues page](https://github.com/ricemath/ricemath-beams/issues).

## Numbers with uncertainty

Plain calls do not change. The six influence functions accept a scalar struct for any input,
mixed with plain numbers. Inputs count as independent.

```matlab
plain = ricemath.beams.influence_reaction_a(4, 2);
measured = ricemath.beams.influence_reaction_a(4, struct('value', 2, 'std_dev', 0.01));
% measured.value, measured.std_dev, measured.gradient
```

For linked inputs, use the returned full gradient in plain input order with the covariance
matrix: `variance = gradient * covariance * gradient.'`. A RiceMath uncertain handle stored
in a plain double cannot be recognized in MATLAB; do not pass it as a measured number because
its correlations would be lost. Zero standard deviation means exact. Negative, infinite or
NaN deviations give an error naming `std_dev`. Arrays of structs are rejected.
A `near_limit` warning uses `ricemath:beams:near_limit` and preserves the result.
Unavailable beam outputs are NaN and `unavailable` maps their names to jump reasons;
a scalar jump is an error. Beam `at` and `extremes` accept measured scalar method inputs.


A measured beam vector is one scalar struct, for example
`beam = struct('value', [0 4 2 3 0], 'std_dev', [0 0 0.01 0 0]);`
then `ricemath.beams.at(beam, 2, 21, 3)`. The first value is the exact C beam-kind code;
the next four slots keep the plain vector order. Kinds 0, 1, 3, 5, 6, 7, 8, 10, 12 and 14
support uncertainty; kind 5 has no uncertain extremes. Slice calls have no uncertain form.

See [Numbers with an uncertainty](https://github.com/ricemath/ricemath-beams/blob/main/docs/guide/numbers-with-an-uncertainty.md) for plain and uncertain calls,
`near_limit` warnings, unavailable outputs and correlated inputs.

## Technical notes

`build_pkg` stages sources, the generated namespace, MEX, DESCRIPTION, INDEX and both licences.
It cleans the staging folder after it creates the archive. It rejects paths inside the checkout.
Python 3 supplies the generator's `--list` at build time only. Installed functions call the statically linked C library.
Tests isolate `pkg prefix` and `pkg local_list` in a temporary interpreter and directory.

Calls use the Rust core through C; `single` computes in f32, and square roots use `libm`.
C/Rust replay checks both precisions. MATLAB tests currently check selected bits and error details;
they do not consume the gate's `target/matlab/fixture_results.tsv` for full fixture replay.
Fixture values come only from `tools/oracle/` generators.

Run `tools/gate.sh` from the root; success ends with `GATE GREEN`. Its MATLAB steps check:

- `python3 -I tools/matlab/gen_mex.py --check` against the C header; never hand-edit generated files.
- `mh_style matlab`, `mh_lint matlab`, `mh_metric --ci matlab` when installed.
- Gateway C lint: GCC warnings as errors and analyzer, plus clang-tidy and cppcheck when available.
- The MEX build and every `matlab/tests/test_*.m` via `run_tests()`. `test_docs.m` checks example
  source, output (with line diagnostics), and function coverage; `test_pkg.m` builds, installs, loads,
  calls and uninstalls in temporary folders. `test_errors.m` checks core error codes/details.
- Native `fixture_results` generation; full MATLAB fixture replay remains a gap.

Lint exceptions: `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or
`% mh:ignore_style -- <reason>`. Each requires a reason.

The gateway supplies C counts and buffers. The C kind/status/error-name helpers have no separate MATLAB wrapper.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-beams/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-beams/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

