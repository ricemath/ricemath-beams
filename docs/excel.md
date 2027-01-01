# BEAMS, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-beams/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-beams/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-beams/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-beams/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-beams/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-beams/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-beams/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-beams/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-beams/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-beams/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-beams/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-beams/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-beams/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-beams/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-beams/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-beams/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-beams/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-beams/blob/main/cobol/README.md)

A beam is a long, stiff bar that carries weight, like a joist under a floor or a shelf on a wall. When a weight sits on a beam, the beam bends a little. This library tells you how much it bends and how hard the beam and its supports work. You give it the length of the beam, how it is held and what weight it carries. It gives back numbers that you can check against a limit. Engineers, builders, students and design programs use it. For example, give it a 4 metre beam on two supports with a weight of 10 kilonewtons in the middle (a kilonewton is a force of about 100 kilograms of weight). It answers that each support carries 5 kilonewtons.

## Install

These functions are in this repository. They are not in AppSource or another package registry.
Build from a checkout. Load only one of these two add-ins at a time; both register `BEAMS` names.

- The Office add-in runs the calculations in a WebAssembly module, a compiled program loaded by Excel. Use it on web, Mac or Windows hosts that support custom functions and shared runtime. It needs HTTPS hosting.
- The XLL is a compiled local add-in for 64-bit Excel on Windows desktop. It needs no web server. It is unsigned. Follow the [XLL build and install steps](https://github.com/ricemath/ricemath-beams/blob/main/docs/excel-xll.md#build).

The Office manifest requires CustomFunctionsRuntime 1.1 and SharedRuntime 1.1.
Check those features on your Excel host before building. No import command is needed.
Once the add-in is loaded, type a formula with the `BEAMS.` prefix in a cell.

### Office add-in build and sideload

Do these steps by hand on your computer. Use an Excel host supporting custom functions and shared runtime.
The URLs `https://localhost:3000/...` are placeholders for local HTTPS hosting.
The repository provides no deployed service, HTTPS server or certificate.

1. Install the Rust target once with `rustup target add wasm32-unknown-unknown`.
   Install the host JavaScript tools shown below and add their `.bin` folder to PATH.
2. Build the module and place it where the add-in builder expects it:

   ```sh
   cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-beams-wasm
   mkdir -p target/wasm
   cp target/wasm32-unknown-unknown/release/ricemath_beams_wasm.wasm target/wasm/ricemath_beams_wasm.wasm
   node excel/tools/addin.mjs build target/excel/dist
   ```

3. Serve `target/excel/dist` as the HTTPS root on `localhost:3000`, with a
   certificate trusted by the Excel host. Preserve the output's `excel/` and
   `wasm/` directories. Check that the page, `register.js`, metadata, and
   `excel/src/ricemath_beams_wasm.wasm` are reachable. The build can skip the
   module copy if it is absent; sideloading needs that file.
4. In Excel, use **Insert > Add-ins > Upload My Add-in**, select
   `target/excel/dist/excel/manifest.xml`, and try the numeric formulas below.
   The exact upload entry depends on the host and its add-in policy.
5. The online `office-addin-manifest validate target/excel/dist/excel/manifest.xml`
   is a check that you can run with separately installed tooling. The
   repository has an offline manifest check. Live Excel, HTTPS trust, and online
   validation are not covered by Node tests.

Build tools: use Cargo, Node 22, and TypeScript with erasable syntax and relative import-extension rewriting.
Install the JavaScript tools listed in Technical notes before running the builder.

## Quick start

In a blank worksheet, enter this formula in A1. It gives the left support share of a unit load.

```text
=BEAMS.INFLUENCE_REACTION_A(6,2)
```
<!-- result of the formula above -->
```text
0.666666666667
```

Enter this second formula in A2 to see an error. The span must be greater than zero.

```text
=BEAMS.INFLUENCE_REACTION_A(0,0)
```
<!-- result of the formula above -->
```text
#NUM!: invalid_input (status 1): span must be finite and greater than 0
```

## Functions

A finite number is neither infinity nor NaN (a value that is not a number).
A range is a block of cells. A spilled result expands into nearby cells.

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
- **Result**: a number or a group of numbers in cells. An invalid call gives a cell error such as `#NUM!`.

L denotes your length unit. F denotes your force unit. A radian is a unit of angle.
All functions below use double precision. Scalar arguments can be numbers or references to one numeric cell.
Array arguments can be numeric ranges or array constants. Empty lists have no special blank-cell convention.
The examples use English formula separators: commas for arguments and columns, semicolons for rows.
Examples use metres and kilonewtons. Steel has `e = 210e6` kN/m²; `i = 8e-5` m⁴ describes its section.

| Excel name (id after `BEAMS.`) | Arguments, units and ranges | Rust function | Result |
|---|---|---|---|
| [BEAMS.INFLUENCE_REACTION_A](#influence_reaction_a) | `span` (L, > 0), `load_x` (L, [0, span]) | `influence::influence_reaction_a` | Upward reaction per unit force, dimensionless |
| [BEAMS.INFLUENCE_REACTION_B](#influence_reaction_b) | `span` (L, > 0), `load_x` (L, [0, span]) | `influence::influence_reaction_b` | Upward reaction per unit force, dimensionless |
| [BEAMS.INFLUENCE_SHEAR](#influence_shear) | `span` (L, > 0), `section`, `load_x` (L, [0, span]) | `influence::influence_shear` | Shear per unit force, dimensionless |
| [BEAMS.INFLUENCE_MOMENT](#influence_moment) | `span` (L, > 0), `section`, `load_x` (L, [0, span]) | `influence::influence_moment` | Moment per unit force (L) |
| [BEAMS.INFLUENCE_DEFLECTION](#influence_deflection) | `span` (L, > 0), `section`, `load_x` (L, [0, span]), `e` (F/L², > 0), `i` (L⁴, > 0) | `influence::influence_deflection` | Deflection per unit force (L/F) |
| [BEAMS.INFLUENCE_SLOPE](#influence_slope) | `span` (L, > 0), `section`, `load_x` (L, [0, span]), `e` (F/L², > 0), `i` (L⁴, > 0) | `influence::influence_slope` | Slope per unit force (rad/F) |
| [BEAMS.MOVING_MAX_MOMENT_AT](#moving_max_moment_at) | `span` (L, > 0), `section` (L, [0, span]), `axles` (F, each ≥ 0), `spacings` (L, each > 0) | `moving::moving_max_moment_at` | One row: moment (F·L), section (L), front axle position (L) |
| [BEAMS.MOVING_MAX_MOMENT](#moving_max_moment) | `span` (L, > 0), `axles` (F, each ≥ 0), `spacings` (L, each > 0) | `moving::moving_max_moment` | One row: moment (F·L), section (L), front axle position (L) |
| [BEAMS.SEARCH_EXTREMES](#search_extremes) | `beam` (kind and constructor values below), `e` (F/L², > 0), `i` (L⁴, > 0), `couples` (L, each in [0, beam length]) | `search::search_extremes` | One row: moment (F·L), its x (L), deflection (L), its x (L) |
| [BEAMS.CONTINUOUS_SPAN_ENDS](#continuous_span_ends) | `spans` (1–16 rows, length/w/p/a below) | `continuous::continuous_span_ends` | One row per span: left/right moment (F·L), left/right shear (F) |
| [BEAMS.CONTINUOUS_AT](#continuous_at) | `spans` (1–16 rows), `span` (whole index, 0 to row count − 1), `x` (L, [0, selected length]), `e` (F/L², > 0), `i` (L⁴, > 0) | `continuous::continuous_at` | One row: shear (F), moment (F·L), slope (rad), deflection (L) |
| [BEAMS.CONTINUOUS_EXTREMES](#continuous_extremes) | `spans` (1–16 rows), `e` (F/L², > 0), `i` (L⁴, > 0) | `continuous::continuous_extremes` | One row per span: moment (F·L), local x (L), deflection (L), local x (L) |
| [BEAMS.LOADED_REACTIONS](#loaded_reactions) | `length` (L, > 0), `supports` (0 to 3), `loads` (rows of kind and values) | `LoadedBeam::reactions` | One row: force A, force B, moment A, moment B |
| [BEAMS.LOADED_AT](#loaded_at) | `length`, `supports`, `loads`, `x` (L), `e` (F/L², > 0), `i` (L⁴, > 0) | `LoadedBeam::at` | One row: shear, moment, slope, deflection |
| [BEAMS.LOADED_EXTREMES](#loaded_extremes) | `length`, `supports`, `loads`, `e`, `i` | `search_extremes` on a `LoadedBeam` | One row: moment, its position, deflection, its position |
| [BEAMS.STIFFNESS_SOLVE](#stiffness_solve) | `spans` (1–16 rows), `supports`, `loads` | `stiffness::stiffness_solve` | One row per span: force A, force B, moment A, moment B, deflection A, slope A, deflection B, slope B |
| [BEAMS.STIFFNESS_AT](#stiffness_at) | `spans`, `supports`, `loads`, `span`, `x` | `stiffness::stiffness_at` | One row: shear, moment, slope, deflection |

### `KIND_NAME`

**In plain words:** Gives the text name of a beam kind number.

**Call:** `BEAMS.KIND_NAME(kind)`.

**Inputs:** A whole-number beam kind from 0 through 16.

**Result:** The name used by the engine, such as `simple_point`.

**Errors:** An index outside the table is rejected.

**Example:**

```text
=BEAMS.KIND_NAME(0)
```
<!-- result of the formula above -->
```text
"simple_point"
```

**Method:** Reads the engine's beam-kind table.

### `BEAM_CHECK`

**In plain words:** Answers: what do the supports carry, how large is the shear, where and how large are the moment and the deflection, and how large is the bending stress? One call gives one record, so you do not select and join small functions.

**Call:** `BEAMS.BEAM_CHECK(length,case_kind,a,load,e,i,extreme_fibre)`.

**Inputs:** Length, load, elastic modulus, second moment of area and outer-fibre distance.
Use one consistent set of units. Length, modulus, inertia and fibre distance must be finite and above zero.
Cases 0/1 are simple supports, 2/3 cantilever, 4/5 fixed and 6/7 propped;
even cases take a point force at `a`, odd cases take a uniform load and ignore `a`.

**Result:** One row of twelve cells: force A, force B, moment A, moment B, largest shear,
moment, moment position, deflection, deflection position, stress, span ratio and ratio presence (0 or 1).
A zero deflection gives a blank ratio cell and presence 0.

**Errors:** Bad numeric inputs give `#NUM!`; an invalid case is rejected.

**Example:**

```text
=BEAMS.BEAM_CHECK(0,1,0,1,1,1,1)
```
<!-- result of the formula above -->
```text
#NUM!: invalid_input (status 1): length must be finite and greater than 0
```

**Method:** Calls the engine's whole-beam check and flattens its result into cells.

### `INFLUENCE_REACTION_A`

**In plain words:** Answers: how much of a moving weight does the left support carry? You get a number for each place of the weight. Multiply it by the weight.

**Call:** `=BEAMS.INFLUENCE_REACTION_A(span, load_x)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `span` | number or one numeric cell | L | Distance between simple supports | Finite and greater than 0 |
| `load_x` | number or one numeric cell | L | Unit force position from the left | Finite; 0 to span |

**Result:** One numeric cell. Left upward reaction per unit downward force (dimensionless). Keep the result area empty so the cells can expand.

**Errors:** `#NUM!`: a numeric input violates the limits above, or a result overflows. Correct that input or use a consistent unit system with smaller numbers. `#VALUE!`: other call failures; check the argument count and range shape. Office range or beam-format errors can also propagate as runtime errors; use numeric cells and the specified layout.

**Example:**

```text
=BEAMS.INFLUENCE_REACTION_A(6,2)
```
<!-- result of the formula above -->
```text
0.666666666667
```

**Method:** Uses the statics of a simple span: the two supports share the force by the distance to the force.

### `INFLUENCE_REACTION_B`

**In plain words:** Answers: how much of a moving weight does the right support carry? You get a number for each place of the weight. Multiply it by the weight.

**Call:** `=BEAMS.INFLUENCE_REACTION_B(span, load_x)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `span` | number or one numeric cell | L | Distance between simple supports | Finite and greater than 0 |
| `load_x` | number or one numeric cell | L | Unit force position from the left | Finite; 0 to span |

**Result:** One numeric cell. Right upward reaction per unit downward force (dimensionless). Keep the result area empty so the cells can expand.

**Errors:** `#NUM!`: a numeric input violates the limits above, or a result overflows. Correct that input or use a consistent unit system with smaller numbers. `#VALUE!`: other call failures; check the argument count and range shape. Office range or beam-format errors can also propagate as runtime errors; use numeric cells and the specified layout.

**Example:**

```text
=BEAMS.INFLUENCE_REACTION_B(6,2)
```
<!-- result of the formula above -->
```text
0.333333333333
```

**Method:** Uses the statics of a simple span: the two supports share the force by the distance to the force.

### `INFLUENCE_SHEAR`

**In plain words:** Answers: how much shear (the sideways cutting force) does a moving weight cause at one chosen section of the beam? Multiply the result by the weight.

**Call:** `=BEAMS.INFLUENCE_SHEAR(span, section, load_x)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `span` | number or one numeric cell | L | Distance between simple supports | Finite and greater than 0 |
| `section` | number or one numeric cell | L | Section position from the left | Finite; 0 to span |
| `load_x` | number or one numeric cell | L | Unit force position from the left | Finite; 0 to span |

**Result:** One numeric cell. Section shear per unit downward force (dimensionless). Keep the result area empty so the cells can expand.

**Errors:** `#NUM!`: a numeric input violates the limits above, or a result overflows. Correct that input or use a consistent unit system with smaller numbers. `#VALUE!`: other call failures; check the argument count and range shape. Office range or beam-format errors can also propagate as runtime errors; use numeric cells and the specified layout.

**Example:**

```text
=BEAMS.INFLUENCE_SHEAR(6,3,2)
```
<!-- result of the formula above -->
```text
-0.333333333333
```

**Method:** Uses the statics of a simple span: the shear is the left support force, less the unit force when it is left of the section.

### `INFLUENCE_MOMENT`

**In plain words:** Answers: how much bending moment does a moving weight cause at one chosen section of the beam? Multiply the result by the weight.

**Call:** `=BEAMS.INFLUENCE_MOMENT(span, section, load_x)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `span` | number or one numeric cell | L | Distance between simple supports | Finite and greater than 0 |
| `section` | number or one numeric cell | L | Section position from the left | Finite; 0 to span |
| `load_x` | number or one numeric cell | L | Unit force position from the left | Finite; 0 to span |

**Result:** One numeric cell. Section moment per unit downward force (L). Keep the result area empty so the cells can expand.

**Errors:** `#NUM!`: a numeric input violates the limits above, or a result overflows. Correct that input or use a consistent unit system with smaller numbers. `#VALUE!`: other call failures; check the argument count and range shape. Office range or beam-format errors can also propagate as runtime errors; use numeric cells and the specified layout.

**Example:**

```text
=BEAMS.INFLUENCE_MOMENT(6,3,2)
```
<!-- result of the formula above -->
```text
1.00000000000
```

**Method:** Uses the statics of a simple span: the moment is the moment of the forces on one side of the section.

### `INFLUENCE_DEFLECTION`

**In plain words:** Answers: how far does the beam bend at one chosen section when a moving weight stands at a given place? Multiply the result by the weight.

**Call:** `=BEAMS.INFLUENCE_DEFLECTION(span, section, load_x, e, i)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `span` | number or one numeric cell | L | Distance between simple supports | Finite and greater than 0 |
| `section` | number or one numeric cell | L | Section position from the left | Finite; 0 to span |
| `load_x` | number or one numeric cell | L | Unit force position from the left | Finite; 0 to span |
| `e` | number or one numeric cell | F/L² | Modulus of elasticity | Finite and greater than 0 |
| `i` | number or one numeric cell | L⁴ | Second moment of area | Finite and greater than 0 |

**Result:** One numeric cell. Upward deflection per unit downward force (L/F). Keep the result area empty so the cells can expand.

**Errors:** `#NUM!`: a numeric input violates the limits above, or a result overflows. Correct that input or use a consistent unit system with smaller numbers. `#VALUE!`: other call failures; check the argument count and range shape. Office range or beam-format errors can also propagate as runtime errors; use numeric cells and the specified layout.

**Example:**

```text
=BEAMS.INFLUENCE_DEFLECTION(6,3,2,210e6,8e-5)
```
<!-- result of the formula above -->
```text
-0.000228174603175
```

**Method:** Uses the Euler-Bernoulli point-force deflection equation for a simply supported beam.

### `INFLUENCE_SLOPE`

**In plain words:** Answers: how much is the beam tilted at one chosen section when a moving weight stands at a given place? Multiply the result by the weight.

**Call:** `=BEAMS.INFLUENCE_SLOPE(span, section, load_x, e, i)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `span` | number or one numeric cell | L | Distance between simple supports | Finite and greater than 0 |
| `section` | number or one numeric cell | L | Section position from the left | Finite; 0 to span |
| `load_x` | number or one numeric cell | L | Unit force position from the left | Finite; 0 to span |
| `e` | number or one numeric cell | F/L² | Modulus of elasticity | Finite and greater than 0 |
| `i` | number or one numeric cell | L⁴ | Second moment of area | Finite and greater than 0 |

**Result:** One numeric cell. Counterclockwise slope per unit downward force (radians/F). Keep the result area empty so the cells can expand.

**Errors:** `#NUM!`: a numeric input violates the limits above, or a result overflows. Correct that input or use a consistent unit system with smaller numbers. `#VALUE!`: other call failures; check the argument count and range shape. Office range or beam-format errors can also propagate as runtime errors; use numeric cells and the specified layout.

**Example:**

```text
=BEAMS.INFLUENCE_SLOPE(6,3,2,210e6,8e-5)
```
<!-- result of the formula above -->
```text
0.0000165343915344
```

**Method:** Uses the derivative of the Euler-Bernoulli point-force deflection equation for a simply supported beam.

### `MOVING_MAX_MOMENT_AT`

**In plain words:** Answers: what is the largest bending moment at one chosen section when a train of wheel loads drives over a beam? Use it to check one place of a bridge.

**Call:** `=BEAMS.MOVING_MAX_MOMENT_AT(span, section, axles, spacings)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `span` | number or one numeric cell | L | Distance between simple supports | Finite and greater than 0 |
| `section` | number or one numeric cell | L | Section position from the left | Finite; 0 to span |
| `axles` | numeric range, read row by row | F | Axle forces, front first | At least one; finite and at least 0 |
| `spacings` | numeric range, read row by row | L | Distances between adjacent axles | One fewer than axles; finite and greater than 0 |

Office reads the two ranges row by row. The XLL allows at most 256 cells in each range.

**Result:** One row of three numeric cells, in this order: value: largest moment (F·L); section: its position (L); front: position of the first axle (L). Keep the result area empty so the cells can expand.

**Errors:** `#NUM!`: a numeric input violates the limits above, or a result overflows. Correct that input or use a consistent unit system with smaller numbers. `#VALUE!`: spacing count differs from axle count minus one; correct the ranges. `#VALUE!`: other call failures; check the argument count and range shape. Office range or beam-format errors can also propagate as runtime errors; use numeric cells and the specified layout.

**Example:**

```text
=BEAMS.MOVING_MAX_MOMENT_AT(6,3,{10,20},{2})
```
<!-- result of the formula above -->
```text
35.0000000000, 3.00000000000, 5.00000000000
```

**Method:** Tries the train at the places where an axle is at the section or at a support, and keeps the largest moment.

### `MOVING_MAX_MOMENT`

**In plain words:** Answers: what is the largest bending moment anywhere in the beam when a train of wheel loads drives over it, and where is it? The answer is not always at the middle.

**Call:** `=BEAMS.MOVING_MAX_MOMENT(span, axles, spacings)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `span` | number or one numeric cell | L | Distance between simple supports | Finite and greater than 0 |
| `axles` | numeric range, read row by row | F | Axle forces, front first | At least one; finite and at least 0 |
| `spacings` | numeric range, read row by row | L | Distances between adjacent axles | One fewer than axles; finite and greater than 0 |

Office reads the two ranges row by row. The XLL allows at most 256 cells in each range.

**Result:** One row of three numeric cells, in this order: value: largest moment (F·L); section: its position (L); front: position of the first axle (L). Keep the result area empty so the cells can expand.

**Errors:** `#NUM!`: a numeric input violates the limits above, or a result overflows. Correct that input or use a consistent unit system with smaller numbers. `#VALUE!`: spacing count differs from axle count minus one; correct the ranges. `#VALUE!`: other call failures; check the argument count and range shape. Office range or beam-format errors can also propagate as runtime errors; use numeric cells and the specified layout.

**Example:**

```text
=BEAMS.MOVING_MAX_MOMENT(6,{10,20},{2})
```
<!-- result of the formula above -->
```text
35.5555555556, 2.66666666667, 4.66666666667
```

**Method:** Searches the places of the train that can give the largest moment and keeps the largest one.

### `SEARCH_EXTREMES`

**In plain words:** Answers: where is the bending moment largest, and where does the beam bend most? Use it for a beam type that has no exact answer.

**Call:** `=BEAMS.SEARCH_EXTREMES(beam, e, i, couples)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `beam` | one numeric row | mixed | Beam kind and four values | Five entries; see beam table below |
| `e` | number or one numeric cell | F/L² | Modulus of elasticity | Finite and greater than 0 |
| `i` | number or one numeric cell | L⁴ | Second moment of area | Finite and greater than 0 |
| `couples` | numeric range, read row by row | L | Positions of all applied couples | Finite; 0 to total beam length |

Use the beam table below. For the XLL, the beam range has exactly five cells, and couples has at most 256 cells.
Office accepts kind plus the needed constructor values. Supply all couple positions, including end couples.

**Result:** One row of four numeric cells, in this order: moment (F·L), moment position (L), deflection (L, upward), deflection position (L). Values keep their signs. Ties use the smaller position. Keep the result area empty so the cells can expand.

**Errors:** `#NUM!`: a numeric input violates the limits above, or a result overflows. Correct that input or use a consistent unit system with smaller numbers. `#VALUE!`: other call failures; check the argument count and range shape. Office range or beam-format errors can also propagate as runtime errors; use numeric cells and the specified layout.

**Example:**

```text
=BEAMS.SEARCH_EXTREMES({8,4,3,0,0},210e6,8e-5,{4})
```
<!-- result of the formula above -->
```text
#VALUE!: bad_call (status 100): wrong argument count
```

**Method:** Looks at many points of the beam and refines the best ones. It can miss two peaks very close together.

### `CONTINUOUS_SPAN_ENDS`

**In plain words:** Answers: what bending moments and shear forces act at the supports of a beam that lies over three or more supports? Use it for a floor beam that rests on several walls.

**Call:** `=BEAMS.CONTINUOUS_SPAN_ENDS(spans)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `spans` | numeric range, four columns | mixed | Rows of length, w, p, a | 1 to 16 rows; see span rows below |

Each span row is length (L, > 0), w (F/L, signed), p (F, signed), a (L, in [0, length]).
All entries are finite. Use 1 to 16 spans and the same e and i in all spans. End supports carry no moment.

**Result:** Four numeric cells for each span, in this order: moment_left, moment_right (F·L), shear_left, shear_right (F), one value per span. Office spills one row per span. XLL places all span groups in one row. Positions are local to each span. Keep the result area empty so the cells can expand.

**Errors:** `#NUM!`: a numeric input violates the limits above, or a result overflows. Correct that input or use a consistent unit system with smaller numbers. `#VALUE!`: other call failures; check the argument count and range shape. Office range or beam-format errors can also propagate as runtime errors; use numeric cells and the specified layout.

**Example:**

```text
=BEAMS.CONTINUOUS_SPAN_ENDS({4,3,0,0;4,3,0,0})
```
<!-- result of the formula above -->
```text
0.00000000000, -6.00000000000, 4.50000000000, -7.50000000000; -6.00000000000, 0.00000000000, 7.50000000000, -4.50000000000
```

**Method:** Uses the three-moment equation: a set of equations that links the moments at neighbouring supports.

### `CONTINUOUS_AT`

**In plain words:** Answers: what are shear, moment, slope and deflection at one place of a beam over several supports?

**Call:** `=BEAMS.CONTINUOUS_AT(spans, span, x, e, i)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `spans` | numeric range, four columns | mixed | Rows of length, w, p, a | 1 to 16 rows; see span rows below |
| `span` | number or one numeric cell | none | Span row index, counted from 0 | Integer; 0 to row count minus 1 |
| `x` | number or one numeric cell | L | Position from the left end | Finite; 0 to beam length |
| `e` | number or one numeric cell | F/L² | Modulus of elasticity | Finite and greater than 0 |
| `i` | number or one numeric cell | L⁴ | Second moment of area | Finite and greater than 0 |

Each span row is length (L, > 0), w (F/L, signed), p (F, signed), a (L, in [0, length]).
All entries are finite. Use 1 to 16 spans and the same e and i in all spans. End supports carry no moment.

**Result:** One row of four numeric cells, in this order: shear (F), moment (F·L), slope (radians), deflection (L, upward). Keep the result area empty so the cells can expand.

**Errors:** `#NUM!`: a numeric input violates the limits above, or a result overflows. Correct that input or use a consistent unit system with smaller numbers. `#VALUE!`: other call failures; check the argument count and range shape. Office range or beam-format errors can also propagate as runtime errors; use numeric cells and the specified layout.

**Example:**

```text
=BEAMS.CONTINUOUS_AT({4,3,0,0;4,3,0,0},0,2,210e6,8e-5)
```
<!-- result of the formula above -->
```text
-1.50000000000, 3.00000000000, 0.0000595238095238, -0.000238095238095
```

**Method:** Solves the three-moment equation for all spans, then adds the effect of the loads on the chosen span.

### `LOADED_REACTIONS`

**In plain words:** Answers: what are the support forces and end moments of one beam with several loads?

**Call:** `=BEAMS.LOADED_REACTIONS(length, supports, loads)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `length` | number or one numeric cell | L | Span length | Finite and greater than 0 |
| `supports` | number or one numeric cell | none | Support code: 0 simple-simple, 1 fixed-free, 2 fixed-fixed, 3 fixed-simple | Integer; 0 to 3; the fixed end is at the left |
| `loads` | numeric range | mixed | One row for each load: kind (0 point, 1 couple, 2 distributed), then a and p; a and m; or a1, a2, w1 and w2 | At least one row; all entries finite |

**Result:** One row of four numeric cells: force A (F), force B (F), moment A (F·L), moment B (F·L). Values keep their signs. Keep the result area empty so the cells can expand.

**Errors:** `#NUM!`: an input is outside its limits, or a result overflows. Correct that input. `#VALUE!`: other call failures; check the argument count and range shape.

**Example:**

```text
=BEAMS.LOADED_REACTIONS(6,0,{0,2,10,0,0})
```
<!-- result of the formula above -->
```text
6.66666666667, 3.33333333333, 0.00000000000, 0.00000000000
```

**Method:** Adds the effect of each load on the chosen support type (the `reactions` function for one load).

### `LOADED_AT`

**In plain words:** Answers: what are shear, moment, slope and deflection at one place of one beam with several loads?

**Call:** `=BEAMS.LOADED_AT(length, supports, loads, x, e, i)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `length` | number or one numeric cell | L | Span length | Finite and greater than 0 |
| `supports` | number or one numeric cell | none | Support code: 0 simple-simple, 1 fixed-free, 2 fixed-fixed, 3 fixed-simple | Integer; 0 to 3; the fixed end is at the left |
| `loads` | numeric range | mixed | One row for each load: kind (0 point, 1 couple, 2 distributed), then a and p; a and m; or a1, a2, w1 and w2 | At least one row; all entries finite |
| `x` | number or one numeric cell | L | Position from the left end | Finite; 0 to length |
| `e` | number or one numeric cell | F/L² | Modulus of elasticity | Finite and greater than 0 |
| `i` | number or one numeric cell | L⁴ | Second moment of area | Finite and greater than 0 |

**Result:** One row of four numeric cells: shear (F), moment (F·L), slope (radians), deflection (L, upward). Keep the result area empty so the cells can expand.

**Errors:** `#NUM!`: an input is outside its limits, or a result overflows. Correct that input. `#VALUE!`: other call failures; check the argument count and range shape.

**Example:**

```text
=BEAMS.LOADED_AT(6,0,{0,2,10,0,0},3,210e6,8e-5)
```
<!-- result of the formula above -->
```text
-3.33333333333, 10.0000000000, 0.000165343915344, -0.00228174603175
```

**Method:** Adds the effect of each load at the chosen place (the `at` function for one load).

### `LOADED_EXTREMES`

**In plain words:** Answers: where are the largest bending moment and bend of one beam with several loads?

**Call:** `=BEAMS.LOADED_EXTREMES(length, supports, loads, e, i)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `length` | number or one numeric cell | L | Span length | Finite and greater than 0 |
| `supports` | number or one numeric cell | none | Support code: 0 simple-simple, 1 fixed-free, 2 fixed-fixed, 3 fixed-simple | Integer; 0 to 3; the fixed end is at the left |
| `loads` | numeric range | mixed | One row for each load: kind (0 point, 1 couple, 2 distributed), then a and p; a and m; or a1, a2, w1 and w2 | At least one row; all entries finite |
| `e` | number or one numeric cell | F/L² | Modulus of elasticity | Finite and greater than 0 |
| `i` | number or one numeric cell | L⁴ | Second moment of area | Finite and greater than 0 |

**Result:** One row of four numeric cells: moment (F·L), moment position (L), deflection (L, upward), deflection position (L). Values keep their signs. Ties use the smaller position. Keep the result area empty so the cells can expand.

**Errors:** `#NUM!`: an input is outside its limits, or a result overflows. Correct that input. `#VALUE!`: other call failures; check the argument count and range shape.

**Example:**

```text
=BEAMS.LOADED_EXTREMES(6,0,{0,2,10,0,0},210e6,8e-5)
```
<!-- result of the formula above -->
```text
13.3333333333, 2.00000000000, -0.00230404678921, 2.73401367629
```

**Method:** Searches the summed result of all loads for the largest values (the `extremes` function for one load).

### `CONTINUOUS_EXTREMES`

**In plain words:** Answers: where are the largest bending moment and bend in each span of a beam over several supports?

**Call:** `=BEAMS.CONTINUOUS_EXTREMES(spans, e, i)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `spans` | numeric range, four columns | mixed | Rows of length, w, p, a | 1 to 16 rows; see span rows below |
| `e` | number or one numeric cell | F/L² | Modulus of elasticity | Finite and greater than 0 |
| `i` | number or one numeric cell | L⁴ | Second moment of area | Finite and greater than 0 |

Each span row is length (L, > 0), w (F/L, signed), p (F, signed), a (L, in [0, length]).
All entries are finite. Use 1 to 16 spans and the same e and i in all spans. End supports carry no moment.

**Result:** Four numeric cells for each span, in this order: moment (F·L), moment position (L), deflection (L, upward), deflection position (L). Values keep their signs. Ties use the smaller position. Office spills one row per span. XLL places all span groups in one row. Positions are local to each span. Keep the result area empty so the cells can expand.

**Errors:** `#NUM!`: a numeric input violates the limits above, or a result overflows. Correct that input or use a consistent unit system with smaller numbers. `#VALUE!`: other call failures; check the argument count and range shape. Office range or beam-format errors can also propagate as runtime errors; use numeric cells and the specified layout.

**Example:**

```text
=BEAMS.CONTINUOUS_EXTREMES({4,3,0,0;4,3,0,0},210e6,8e-5)
```
<!-- result of the formula above -->
```text
-6.00000000000, 4.00000000000, -0.000247594130552, 1.68614066163; -6.00000000000, 0.00000000000, -0.000247594130552, 2.31385933837
```

**Method:** Solves the three-moment equation and searches each span for the largest values.

### `STIFFNESS_SOLVE`

**In plain words:** Answers: what are the end forces, end moments, deflections and slopes of each span of a beam over several supports?

**Call:** `=BEAMS.STIFFNESS_SOLVE(spans, supports, loads)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `spans` | numeric range, three columns | mixed | Rows of length, e, i | 1 to 16 rows; length > 0, e > 0, i > 0 |
| `supports` | numeric range | none | Node codes read row by row: 0 free, 1 pinned, 2 fixed | One more than the spans |
| `loads` | numeric range, six columns | mixed | Rows of span index (from 0), kind (0 point, 1 couple, 2 distributed), then a and p; a and m; or a1, a2, w1, w2 | Finite; positions inside the span |

**Result:** Eight numeric cells for each span: force A, force B, moment A, moment B, deflection A, slope A, deflection B, slope B. Values keep their signs. Keep the result area empty so the cells can expand.

**Errors:** `#NUM!`: a numeric input violates the limits above, or the beam is a mechanism. `#VALUE!`: other call failures; check the argument count and range shapes.

**Example:**

```text
=BEAMS.STIFFNESS_SOLVE({6,200,4},{2,0},{0,0,6,10})
```
<!-- result of the formula above -->
```text
10.0000000000, -3.55271367880e-15, -60.0000000000, 0.00000000000, 0.00000000000, 0.00000000000, -0.900000000000, -0.225000000000
```

**Method:** Direct stiffness method with the cubic element of an Euler-Bernoulli span.

### `STIFFNESS_AT`

**In plain words:** Answers: what are the shear, moment, slope and deflection at one place of a span of a beam over several supports?

**Call:** `=BEAMS.STIFFNESS_AT(spans, supports, loads, span, x)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `spans` | numeric range, three columns | mixed | Rows of length, e, i | 1 to 16 rows; length > 0, e > 0, i > 0 |
| `supports` | numeric range | none | Node codes read row by row: 0 free, 1 pinned, 2 fixed | One more than the spans |
| `loads` | numeric range, six columns | mixed | Rows of span index (from 0), kind (0 point, 1 couple, 2 distributed), then a and p; a and m; or a1, a2, w1, w2 | Finite; positions inside the span |
| `span` | number | none | Span index from 0 | A whole number inside the spans |
| `x` | number | L | Position from the left end of the span | In [0, length] |

**Result:** Four numeric cells: shear, moment, slope, deflection. Values keep their signs. Keep the result area empty so the cells can expand.

**Errors:** `#NUM!`: a numeric input violates the limits above, or the beam is a mechanism. `#VALUE!`: other call failures; check the argument count and range shapes.

**Example:**

```text
=BEAMS.STIFFNESS_AT({6,200,4},{2,0},{0,0,6,10},0,3)
```
<!-- result of the formula above -->
```text
10.0000000000, -30.0000000000, -0.168750000000, -0.281250000000
```

**Method:** Direct stiffness method with the cubic element of an Euler-Bernoulli span.

### Beam rows and shared limits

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

Lengths span, length and overhang are L and > 0. Positions a, a1 and a2 are L
and inside the total beam length, with a2 > a1. Forces p are F, intensities w
are F/L, and couples m and end moments are F·L; these signed loads can be zero
or negative. The overhang's total length is span + overhang. Supply the positions
of applied couples in `couples`, including end couples, so the search can check
both sides of a moment jump. Search uses a bounded numerical search, not a
closed-form guarantee of every stationary point.

Array results spill into adjacent cells; keep that area clear. Commas separate columns
and semicolons separate rows in the English Excel examples; other locales may differ.

Positions run from the left;
positive loads act downward, positive couples act clockwise, and reactions act
upward. Positive moment sags, positive deflection is upward, and slope is
counterclockwise in radians. Shear and moment at a force or couple use the right
side. At the right end, shear excludes the support force. Extremes keep their
sign and choose the smaller position on a tie.

Ranges contain numbers only. XLL reads ranges row by row and limits axles, spacings and couples to 256 cells each.
Office returns a row per continuous span; XLL returns a single row with each four-cell span group in order.
A single-axle train needs an empty spacing list. The worksheet signatures have no documented blank-cell representation for that list.
For a reproducible worksheet example, use two axles and one spacing.

Not in this language: ExactNumber, Fraction, SimplePoint, SimpleUniform, SimplePartialUniform, SimpleTriangular, SimpleCouple, SimpleEndMoments, CantileverPoint, CantileverUniform, CantileverEndCouple, CantileverPartialUniform, CantileverTriangular, FixedPoint, FixedUniform, ProppedPoint, ProppedUniform, OverhangPoint, OverhangUniform, LoadedBeam, length, reactions, at, extremes

These formulas use numeric beam records. The names in the exclusion list above are not worksheet functions.

## Errors

| Module status | Excel cell | Meaning |
|---|---|---|
| `INVALID_INPUT` (1) | `#NUM!` | Invalid numeric input: nonpositive length/e/i, out-of-range position, negative axle force, or nonfinite input |
| `NO_VALUE` (3) | `#NUM!` | A result is nonfinite, for example from overflow |
| `LENGTH_MISMATCH` (2) | `#VALUE!` | Spacing count differs from axle count minus one |
| `NULL_POINTER` (4), `PANIC` (5), `UNKNOWN_ERROR` (6), `BAD_CALL` (100) | `#VALUE!` | Other module or wrapper call failures |

The shared runtime wraps module errors in `CustomFunctions.Error`. Hover over an
error cell to read the wrapper's message, including its status, input name and
reason when provided. For example, a zero span produces `#NUM!` with a message
naming `span`. Expected/found counts remain wrapper properties; the current
message does not append them. `#N/A` is supported by the runtime's error factory
but no current module status maps to it. Ordinary JavaScript errors (for example,
a nonnumeric range or an invalid beam-table index) pass through unchanged; the
mapping above applies to `BeamsError` only. A Rust trap also propagates rather
than becoming a module status.

For the XLL, invalid numeric input or overflow gives `#NUM!`. Other C errors give `#VALUE!`.
The XLL does not expose the C detail struct. It also uses `#NUM!` for a nonnumeric range element.
Too many range cells or a malformed span count gives `#VALUE!`. Correct the range sizes.
Excel can also show `#SPILL!` when result cells are occupied; clear those cells.

## Number types

Both add-ins use double precision (f64), which uses 64 bits per number. There is no single-precision formula.
Use finite numeric cells. Text and error cells are not valid numeric range inputs.

## Accuracy

The core was compared with an 80-digit calculation and an independent exact calculation.
The largest scaled double error in the validation report is 1.135.
A scaled error divides absolute error by machine epsilon times the problem scale.
Machine epsilon is the gap from 1 to the next number. The scale uses the loads and lengths.
This number is not a percentage or a bound for all inputs.
Office.js and XLL tests replay the available reference cases through their bindings and compare bits.
The examples on this page are also replayed through Office.js. The XLL harness checks its example without Excel.
Live worksheet loading is a separate check. See the [validation report](https://github.com/ricemath/ricemath-beams/blob/main/docs/validation-report.json).

Not in this language: influence_reaction_a_batch, influence_reaction_b_batch, influence_shear_batch, influence_moment_batch, BatchError, batch_kernel

The batch functions are in the Rust library only.

## Release notes

### Unreleased

- Office and XLL add-ins are available from this checkout.
- No AppSource release is available.

See the [full changelog](https://github.com/ricemath/ricemath-beams/blob/main/CHANGELOG.md).

## Help

Report a problem on the [issues page](https://github.com/ricemath/ricemath-beams/issues).

## Uncertainty

Existing formulas do not change. A cell holds one number, so the same function name
cannot also take a value and standard deviation from separate cells. Use the `_U`
name and append one standard deviation for each input, in the same order.
An empty standard deviation cell counts as zero (an exact input). Each result spills
one row with three cells: value, standard deviation, note. The note is empty unless
an input or formula seam is within two standard deviations of a limit; read every
`near_limit` warning, which names the input. Units are those of the plain input.
The nominal result has the same bits as the plain formula. The standard deviation
uses the complete gradient and independent input deviations; correlation is not
an argument of these worksheet functions.

| Plain formula | Formula with standard deviations |
|---|---|
| `=BEAMS.INFLUENCE_REACTION_A(4,2)` | `=BEAMS.INFLUENCE_REACTION_A_U(4,2,0.001,0.002)` |

The plain formula returns `0.5`. The `_U` formula returns a row containing `0.5`,
its standard deviation, and an empty note. Cell references can replace every number.
A negative, infinite or NaN deviation is refused with a reason naming `std_dev`.
A jump makes the single output unavailable and refuses the call; it never reports
a misleading standard deviation. Continuous corners keep the value with a warning.

| Function | Nominal inputs, followed by deviations in that order |
|---|---|
| `BEAMS.INFLUENCE_REACTION_A_U` | span, load_x, std_span, std_load_x |
| `BEAMS.INFLUENCE_REACTION_B_U` | span, load_x, std_span, std_load_x |
| `BEAMS.INFLUENCE_SHEAR_U` | span, section, load_x, std_span, std_section, std_load_x |
| `BEAMS.INFLUENCE_MOMENT_U` | span, section, load_x, std_span, std_section, std_load_x |
| `BEAMS.INFLUENCE_DEFLECTION_U` | span, section, load_x, e, i, std_span, std_section, std_load_x, std_e, std_i |
| `BEAMS.INFLUENCE_SLOPE_U` | span, section, load_x, e, i, std_span, std_section, std_load_x, std_e, std_i |

The add-in preserves its existing errors: `#NUM!` for nominal range errors,
`#VALUE!` for a refused uncertainty call, with its reason in the error message.

The core uncertain beam methods `reactions`, `at` and `extremes` have no existing
Excel worksheet names and are outside this row. This includes SimplePoint,
SimpleUniform, SimpleTriangular, SimpleEndMoments, CantileverPoint,
CantileverUniform, CantileverEndCouple, CantileverTriangular, FixedUniform and
ProppedUniform. Moving loads, search, continuous and stiffness functions have
no core uncertain API and retain their existing worksheet forms.

### `INFLUENCE_REACTION_A_U`

**In plain words:** Gives the influence and its standard deviation using measured inputs.

**Call:** `=BEAMS.INFLUENCE_REACTION_A_U(4,2,0.001,0.002)`

**Inputs:** The nominal inputs and units of `INFLUENCE_REACTION_A`, followed by one nonnegative finite standard deviation per input in the same order. Empty deviation cells mean zero.

**Result:** One row: value, standard deviation, note. Read every note.

**Errors:** Nominal range errors give `#NUM!`; a refused uncertainty call gives `#VALUE!` and the reason, including a nearby jump.

**Example:**

```text
=BEAMS.INFLUENCE_REACTION_A_U(4,2,0.001,0.002)
```
<!-- result of the formula above -->
```text
0.500000000000, 0.000515388203202, ""
```

**Method:** The core's complete gradient with independent input deviations; nearby continuous corners use the full conservative gradient and a warning.

### `INFLUENCE_REACTION_B_U`

**In plain words:** Gives the influence and its standard deviation using measured inputs.

**Call:** `=BEAMS.INFLUENCE_REACTION_B_U(4,2,0.001,0.002)`

**Inputs:** The nominal inputs and units of `INFLUENCE_REACTION_B`, followed by one nonnegative finite standard deviation per input in the same order. Empty deviation cells mean zero.

**Result:** One row: value, standard deviation, note. Read every note.

**Errors:** Nominal range errors give `#NUM!`; a refused uncertainty call gives `#VALUE!` and the reason, including a nearby jump.

**Example:**

```text
=BEAMS.INFLUENCE_REACTION_B_U(4,2,0.001,0.002)
```
<!-- result of the formula above -->
```text
0.500000000000, 0.000515388203202, ""
```

**Method:** The core's complete gradient with independent input deviations; nearby continuous corners use the full conservative gradient and a warning.

### `INFLUENCE_SHEAR_U`

**In plain words:** Gives the influence and its standard deviation using measured inputs.

**Call:** `=BEAMS.INFLUENCE_SHEAR_U(4,1,2,0.001,0.002,0.003)`

**Inputs:** The nominal inputs and units of `INFLUENCE_SHEAR`, followed by one nonnegative finite standard deviation per input in the same order. Empty deviation cells mean zero.

**Result:** One row: value, standard deviation, note. Read every note.

**Errors:** Nominal range errors give `#NUM!`; a refused uncertainty call gives `#VALUE!` and the reason, including a nearby jump.

**Example:**

```text
=BEAMS.INFLUENCE_SHEAR_U(4,1,2,0.001,0.002,0.003)
```
<!-- result of the formula above -->
```text
0.500000000000, 0.000760345316287, ""
```

**Method:** The core's complete gradient with independent input deviations; nearby continuous corners use the full conservative gradient and a warning.

### `INFLUENCE_MOMENT_U`

**In plain words:** Gives the influence and its standard deviation using measured inputs.

**Call:** `=BEAMS.INFLUENCE_MOMENT_U(4,1,2,0.001,0.002,0.003)`

**Inputs:** The nominal inputs and units of `INFLUENCE_MOMENT`, followed by one nonnegative finite standard deviation per input in the same order. Empty deviation cells mean zero.

**Result:** One row: value, standard deviation, note. Read every note.

**Errors:** Nominal range errors give `#NUM!`; a refused uncertainty call gives `#VALUE!` and the reason, including a nearby jump.

**Example:**

```text
=BEAMS.INFLUENCE_MOMENT_U(4,1,2,0.001,0.002,0.003)
```
<!-- result of the formula above -->
```text
0.500000000000, 0.00125623445264, ""
```

**Method:** The core's complete gradient with independent input deviations; nearby continuous corners use the full conservative gradient and a warning.

### `INFLUENCE_DEFLECTION_U`

**In plain words:** Gives the influence and its standard deviation using measured inputs.

**Call:** `=BEAMS.INFLUENCE_DEFLECTION_U(4,1,2,21,3,0.001,0.002,0.003,0.004,0.005)`

**Inputs:** The nominal inputs and units of `INFLUENCE_DEFLECTION`, followed by one nonnegative finite standard deviation per input in the same order. Empty deviation cells mean zero.

**Result:** One row: value, standard deviation, note. Read every note.

**Errors:** Nominal range errors give `#NUM!`; a refused uncertainty call gives `#VALUE!` and the reason, including a nearby jump.

**Example:**

```text
=BEAMS.INFLUENCE_DEFLECTION_U(4,1,2,21,3,0.001,0.002,0.003,0.004,0.005)
```
<!-- result of the formula above -->
```text
-0.0145502645503, 0.0000357464492097, ""
```

**Method:** The core's complete gradient with independent input deviations; nearby continuous corners use the full conservative gradient and a warning.

### `INFLUENCE_SLOPE_U`

**In plain words:** Gives the influence and its standard deviation using measured inputs.

**Call:** `=BEAMS.INFLUENCE_SLOPE_U(4,1,2,21,3,0.001,0.002,0.003,0.004,0.005)`

**Inputs:** The nominal inputs and units of `INFLUENCE_SLOPE`, followed by one nonnegative finite standard deviation per input in the same order. Empty deviation cells mean zero.

**Result:** One row: value, standard deviation, note. Read every note.

**Errors:** Nominal range errors give `#NUM!`; a refused uncertainty call gives `#VALUE!` and the reason, including a nearby jump.

**Example:**

```text
=BEAMS.INFLUENCE_SLOPE_U(4,1,2,21,3,0.001,0.002,0.003,0.004,0.005)
```
<!-- result of the formula above -->
```text
-0.0119047619048, 0.0000268896596860, ""
```

**Method:** The core's complete gradient with independent input deviations; nearby continuous corners use the full conservative gradient and a warning.


See [Numbers with an uncertainty](https://github.com/ricemath/ricemath-beams/blob/main/docs/guide/numbers-with-an-uncertainty.md) for plain and uncertain calls,
`near_limit` warnings, unavailable outputs and correlated inputs.

## Technical notes

The manifest declares namespace `BEAMS`, CustomFunctionsRuntime 1.1 and
SharedRuntime 1.1. The shared runtime page `excel/src/functions.html` loads
Office.js and `register.js`. After Office is ready, registration fetches
`ricemath_beams_wasm.wasm`, calls the wrapper's `load` and `setEngine`, installs
the Office error factory, and associates every id with its TypeScript function.

`excel/tools/addin.mjs functions-json` generates `excel/generated/functions.json`
from the JSDoc in `excel/src/functions.ts`. It includes descriptions, arguments,
and scalar/matrix shapes. The manifest points Excel to this metadata, the
script, and the page. `functions-json --check` detects drift without writing.
Do not edit the generated JSON by hand.

TypeScript reshapes ranges and results; `wasm/js/beams.js` dispatches calculations to Rust.
One module instance serves the runtime; use a separate instance per worker outside Excel.
See [WebAssembly](https://github.com/ricemath/ricemath-beams/blob/main/docs/wasm.md) for the ABI.

Owner tool installation (the gate never runs `npm install`):

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
```

`RICEMATH_JS_TOOLS` can override that prefix. The private Excel package has no
runtime npm dependency. TypeScript must support erasable syntax and relative
import-extension rewriting; Node 22 with `--experimental-strip-types` executes
the tests and example directly.

Run `nice -n 10 tools/gate.sh` from the checkout. The Excel steps are:

- `functions-json --check`: generated metadata matches JSDoc.
- `tsc -p excel/tsconfig.json --noEmit`: strict source types; an additional strict
  invocation checks `excel/tests/*.test.ts` with the host's Node types.
- ESLint with `excel/eslint.config.mjs`, strict type checking and zero warnings
  for `excel/src` and `excel/tests`; Prettier checks all of `excel/`.
- `node excel/tools/addin.mjs check-manifest`: offline XML, namespace, version,
  HTTPS URL and resource checks.
- `RICEMATH_BEAMS_WASM=... RICEMATH_BEAMS_RESULTS=... node --experimental-strip-types --test excel/tests/*.test.ts`:
  fixture replay, dispatch, registration, metadata/manifest rejection tests and
  this document's output and source checks; no Excel host is needed.
- `node excel/tools/addin.mjs build target/excel/dist`: compile and copy the
  runtime resources and module built by the earlier WebAssembly step.

The gate reports skipped optional tools or targets and ends with `GATE GREEN` on success.
Use only `// eslint-disable-next-line <rule> -- <reason>` for lint exceptions;
name the rule and explain why. Do not add broad disables.

The complete command-line example checks successful and failing calls:

Run from the repository root after building the WebAssembly module:
```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/ricemath_beams_wasm.wasm
```

The example loads the module from its first argument and calls `setEngine`.
Numbers are printed with 12 significant digits. The final two rows intentionally
show error cells; the text after the cell code is the hover message. The empty
`{}` in the final row is a display convention for the invalid empty spacing list.
`docs.test.ts` checks the output line by line and checks the source block exactly.

<!-- expected output of excel/examples/example.ts -->

```text
Formula | Result (spill rows separated by semicolons)
=BEAMS.INFLUENCE_REACTION_A(6,2) | 0.666666666667
=BEAMS.INFLUENCE_DEFLECTION(6,3,2,200,4) | -0.00479166666667
=BEAMS.MOVING_MAX_MOMENT(6,{10,20},{2}) | 35.5555555556, 2.66666666667, 4.66666666667
=BEAMS.SEARCH_EXTREMES({8,4,3},200,4,{4}) | -3.00000000000, 0.00000000000, -0.0300000000000, 4.00000000000
=BEAMS.CONTINUOUS_AT({6,10,0,0},0,3,200,4) | 0.00000000000, 45.0000000000, 0.00000000000, -0.210937500000
=BEAMS.INFLUENCE_REACTION_A(0,0) | #NUM!: invalid_input (status 1): span must be finite and greater than 0
=BEAMS.MOVING_MAX_MOMENT(6,{10,20},{}) | #VALUE!: length_mismatch (status 2): spacings
```

```ts
import { readFileSync } from "node:fs";
import { load } from "../../wasm/js/beams.js";
import { setEngine } from "../src/engine.ts";
import * as beams from "../src/functions.ts";

const modulePath = process.argv[2];
if (!modulePath) throw new Error("Usage: node --experimental-strip-types example.ts module.wasm");
setEngine(await load(readFileSync(modulePath)));

function show(formula: string, calculate: () => number | number[][]): void {
  let result: string;
  try {
    const value = calculate();
    result = (typeof value === "number" ? [[value]] : value)
      .map((row: number[]): string =>
        row.map((cell: number): string => cell.toPrecision(12)).join(", "),
      )
      .join("; ");
  } catch (error: unknown) {
    if (!(error instanceof Error) || !/^#(?:NUM|VALUE)!:/.test(error.message)) throw error;
    result = error.message;
  }
  console.log(`${formula} | ${result}`);
}

console.log("Formula | Result (spill rows separated by semicolons)");
show("=BEAMS.INFLUENCE_REACTION_A(6,2)", (): number => beams.influence_reaction_a(6, 2));
show("=BEAMS.INFLUENCE_DEFLECTION(6,3,2,200,4)", (): number =>
  beams.influence_deflection(6, 3, 2, 200, 4),
);
show("=BEAMS.MOVING_MAX_MOMENT(6,{10,20},{2})", (): number[][] =>
  beams.moving_max_moment(6, [[10, 20]], [[2]]),
);
show("=BEAMS.SEARCH_EXTREMES({8,4,3},200,4,{4})", (): number[][] =>
  beams.search_extremes([[8, 4, 3]], 200, 4, [[4]]),
);
show("=BEAMS.CONTINUOUS_AT({6,10,0,0},0,3,200,4)", (): number[][] =>
  beams.continuous_at([[6, 10, 0, 0]], 0, 3, 200, 4),
);
show("=BEAMS.INFLUENCE_REACTION_A(0,0)", (): number => beams.influence_reaction_a(0, 0));
show("=BEAMS.MOVING_MAX_MOMENT(6,{10,20},{})", (): number[][] =>
  beams.moving_max_moment(6, [[10, 20]], [[]]),
);
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-beams/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-beams/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
