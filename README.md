# ricemath-beams

**Languages:** [Rust](https://github.com/ricemath/ricemath-beams/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-beams/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-beams/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-beams/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-beams/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-beams/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-beams/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-beams/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-beams/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-beams/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-beams/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-beams/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-beams/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-beams/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-beams/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-beams/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-beams/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-beams/blob/main/cobol/README.md)

A beam is a long, stiff bar that carries weight, like a joist under a floor or a shelf on a wall. When a weight sits on a beam, the beam bends a little. This library tells you how much it bends and how hard the beam and its supports work. You give it the length of the beam, how it is held and what weight it carries. It gives back numbers that you can check against a limit. Engineers, builders, students and design programs use it. For example, give it a 4 metre beam on two supports with a weight of 10 kilonewtons in the middle (a kilonewton is a force of about 100 kilograms of weight). It answers that each support carries 5 kilonewtons.

A result is a calculation and not professional advice; a qualified person must check it before use.

This crate calculates the shear force, bending moment, slope and deflection of beams.
It is for engineers and scientists who use Rust.
It uses closed-form Euler-Bernoulli beam theory and Macaulay singularity functions.
Continuous beams use Clapeyron's three-moment equation.
You choose the units; keep them consistent.

- `no_std` support (set `default-features = false`).
- No allocation.
- No unsafe code in the default build. The optional feature `simd` uses unsafe code for the processor instructions, in `src/simd/` only.
- `f32` and `f64` through one public API.
- The same bits on every platform: all math that is not exact in IEEE 754 goes through `libm`.

The native Ada 2022 port is in `ada/`. See [the Ada guide](docs/ada.md).

## Install

Run this command in your project:

```sh
cargo add ricemath-beams
```

Or add this line to the `[dependencies]` section of your `Cargo.toml`:

```toml
ricemath-beams = "0.1"
```

- **Rust version:** 1.85 or later (Rust edition 2024).
- **Platforms:** every platform that Rust supports. The crate has no code that depends on the platform. All math that is not exact in IEEE 754 goes through `libm`, so you get the same bits everywhere.
- **`no_std`:** set `default-features = false` in the dependency entry.
- **SIMD:** the batch functions can use AVX2 (x86-64) or NEON (ARM64). Turn it on with `ricemath-beams = { version = "0.1", features = ["simd"] }`, or `cargo build --features simd`. The feature is off by default. It gives a second kernel for the batch functions. Results have the same bits as the scalar functions. The speed gain is small or none on some processors: see [docs/benchmarks.md](docs/benchmarks.md).
- **Import:** `use ricemath_beams::{Beam, ClosedFormExtremes, SimpleUniform};` Import the beam types and traits that you use.

For JavaScript (Node 22 or later), run `npm install @ricemath/beams`. See [the WebAssembly guide](https://github.com/ricemath/ricemath-beams/blob/main/docs/wasm.md).

For Perl, install `Math::RiceMath::Beams` from CPAN with `cpanm Math::RiceMath::Beams`. This also installs the C library through Alien::RiceMath. The [Perl guide](docs/perl.md) also gives the steps to build it from the source.

## Quick start

See [worked examples](docs/pages/examples.md) for reactions, moving loads and continuous spans.

This program makes a beam, asks for its reactions and prints a result. Put it in `src/main.rs`.

```rust
use ricemath_beams::{Beam, ClosedFormExtremes, SimpleUniform};

fn main() -> Result<(), ricemath_beams::Error> {
    // Lengths in m, forces in kN: w in kN/m, E in kN/m², I in m⁴.
    let beam = SimpleUniform::new(6.0_f64, 10.0)?;
    let reactions = beam.reactions()?;
    println!(
        "reaction A = {} kN, reaction B = {} kN",
        reactions.force_a, reactions.force_b
    );
    let response = beam.at(3.0, 210.0e6, 8.0e-5)?;
    println!("moment at midspan = {} kN·m", response.moment);
    println!("deflection at midspan = {:.6} m", response.deflection);
    let extremes = beam.extremes(210.0e6, 8.0e-5)?;
    println!("largest moment at x = {} m", extremes.moment.x);
    Ok(())
}
```

```text
reaction A = 30 kN, reaction B = 30 kN
moment at midspan = 45 kN·m
deflection at midspan = -0.010045 m
largest moment at x = 3 m
```

This program gives a bad input (a negative span). The library does not panic. It returns an `Error`.

```rust
use ricemath_beams::SimpleUniform;

fn main() {
    // The span is negative, so the constructor gives an error.
    match SimpleUniform::new(-6.0_f64, 10.0) {
        Ok(_) => println!("beam made"),
        Err(error) => println!("error: {error}"),
    }
}
```

```text
error: invalid input span: must be finite and greater than 0
```

The function sections below show shorter examples. They run in a function that returns `Result<(), ricemath_beams::Error>`, so they can use `?`.

## Functions

The crate has no built-in units. `L` is length and `F` is force. For SI, use m and N, `e` in N/m² and `i` in m⁴. Loads `p` use F. Intensities `w` use F/L. Couples and end moments use F·L. Use one set of units for all inputs. Each function that can fail returns `Result<…, Error>`. Each function works with `f32` and `f64`. `T` in a call means `f32` or `f64`.

Number types: each function `name` takes `f64`. Its form `name_f32` takes `f32` and rounds the result one time. A function that takes measured numbers has `name_u`. Its form `name_ratio` takes integers and exact ratios. For example, `influence_reaction_a(4.0, 1.0)` gives `0.75`, `influence_reaction_a_f32(4.0, 1.0)` gives `0.75`, and `influence_reaction_a_ratio(4, (1, 3))` gives `0.9166666666666666`, the rounded value of the exact ratio 11/12. A ratio result is exact only when the function has a formula that uses only `+`, `-`, `*`, `/` and whole powers; the form then gives an exact `Fraction`. Otherwise the result is rounded to `f64` one time. A 64-bit integer that `f64` cannot hold is an error, not a rounded value. The file `docs/number-forms.tsv` has the list of the number forms of every function.

Each task has a guide page. See also the [guide index](https://github.com/ricemath/ricemath-beams/blob/main/docs/guide/index.md).

- [Compute simply supported beam reactions and deflection](https://github.com/ricemath/ricemath-beams/blob/main/docs/guide/simply-supported-beam-deflection.md): point, uniform, partial uniform, triangular and moment loads.
- [Compute cantilever beam reactions and deflection](https://github.com/ricemath/ricemath-beams/blob/main/docs/guide/cantilever-beam-deflection.md): point, uniform, partial uniform, triangular and free-end couple loads.
- [Compute fixed beam and propped cantilever deflection](https://github.com/ricemath/ricemath-beams/blob/main/docs/guide/fixed-and-propped-beam-deflection.md): point and uniform loads.
- [Compute overhanging beam reactions and deflection](https://github.com/ricemath/ricemath-beams/blob/main/docs/guide/overhanging-beam-deflection.md): one right overhang, with a free-end force or full uniform load.
- [Combine beam loads by superposition](https://github.com/ricemath/ricemath-beams/blob/main/docs/guide/beam-load-superposition.md): point forces, couples and linearly varying distributed loads.
- [Compute beam influence lines](https://github.com/ricemath/ricemath-beams/blob/main/docs/guide/beam-influence-lines.md): support reactions, section shear and section moment.
- [Find maximum bending moment under moving axle loads](https://github.com/ricemath/ricemath-beams/blob/main/docs/guide/moving-load-maximum-bending-moment.md): at a section or anywhere on a simple span.
- [Compute continuous beams by the three-moment equation](https://github.com/ricemath/ricemath-beams/blob/main/docs/guide/continuous-beam-three-moment-equation.md): uniform load and one point force per span.
- [Find maximum beam moment and deflection](https://github.com/ricemath/ricemath-beams/blob/main/docs/guide/maximum-beam-moment-and-deflection.md): closed forms or bounded search.

**Index.** This index follows the re-exports in [src/lib.rs](https://github.com/ricemath/ricemath-beams/blob/main/src/lib.rs). Each name links to its section.

- [`batch_kernel`](#batch_kernel): returns the selected kernel name: `"scalar"`, `"avx2"` or `"neon"`, depending on features and processor support.
- [`influence_reaction_a_batch`](#influence_reaction_a_batch): returns One reaction result per lane; inputs span, load_x slices. Rust library only.
- [`influence_reaction_b_batch`](#influence_reaction_b_batch): returns One reaction result per lane; inputs span, load_x slices. Rust library only.
- [`influence_shear_batch`](#influence_shear_batch): returns One shear result per lane; inputs span, section, load_x slices. Rust library only.
- [`influence_moment_batch`](#influence_moment_batch): returns One moment result per lane; inputs span, section, load_x slices. Rust library only.
- [`influence_reaction_a`](#influence_reaction_a): returns Reaction per unit force (dimensionless); inputs span, load_x (L). Simply supported span; A at the left.
- [`influence_reaction_b`](#influence_reaction_b): returns Reaction per unit force (dimensionless); inputs span, load_x (L). B at the right.
- [`influence_shear`](#influence_shear): returns Shear per unit force (dimensionless); inputs span, section, load_x (L). Right-side value when the force is at the section.
- [`influence_moment`](#influence_moment): returns Moment per unit force (L); inputs span, section, load_x (L). Multiply by force F to get moment F·L.
- [`moving_max_moment_at`](#moving_max_moment_at): returns `MovingMoment`: value (F·L), section/front (L); inputs span, section (L), axles (F), spacings (L). Largest moment at a given section.
- [`moving_max_moment`](#moving_max_moment): returns `MovingMoment`: value (F·L), section/front (L); inputs span (L), axles (F), spacings (L). Largest moment anywhere on a simple span.
- [`continuous_span_ends`](#continuous_span_ends): returns Array of `SpanEnds`: moments (F·L), shears (F); inputs spans: length/a (L), w (F/L), p (F). Clapeyron equation on simple supports; outer moments zero.
- [`continuous_at`](#continuous_at): returns `Response`: shear (F), moment (F·L), slope (rad), deflection (L); inputs spans as above, span index (dimensionless), x (L), e (F/L²), i (L⁴). x is local to the selected span; constant stiffness.
- [`search_extremes`](#search_extremes): returns `Extremes`: moment (F·L), deflection (L), positions (L); inputs beam, e (F/L²), i (L⁴), couples (L). Bounded search; give each applied couple position.
- [`whole_task::beam_check`](#beam_check): returns `BeamCheck`: reactions, largest shear (F), extremes (F·L, L), stress (F/L²), span ratio; inputs length (L), case, e (F/L²), i (L⁴), extreme_fibre (L). Rust only for now; not in the crate root.

Not in this language: ExactNumber, Fraction

The root also exports these beam constructors. Each one returns a checked beam. Use the methods below on it.

- [`SimplePoint::new`](#simplepoint): returns `SimplePoint`; inputs span, a (L), p (F). Simple span; point force.
- [`SimpleUniform::new`](#simpleuniform): returns `SimpleUniform`; inputs span (L), w (F/L). Simple span; full uniform load.
- [`SimplePartialUniform::new`](#simplepartialuniform): returns `SimplePartialUniform`; inputs span, a1, a2 (L), w (F/L). Simple span; partial uniform load.
- [`SimpleTriangular::new`](#simpletriangular): returns `SimpleTriangular`; inputs span (L), w (F/L). Simple span; zero intensity left, w right.
- [`SimpleCouple::new`](#simplecouple): returns `SimpleCouple`; inputs span, a (L), m (F·L). Simple span; applied clockwise couple.
- [`SimpleEndMoments::new`](#simpleendmoments): returns `SimpleEndMoments`; inputs span (L), ma, mb (F·L). Given sagging-positive end bending moments.
- [`CantileverPoint::new`](#cantileverpoint): returns `CantileverPoint`; inputs length, a (L), p (F). Fixed left; point force.
- [`CantileverUniform::new`](#cantileveruniform): returns `CantileverUniform`; inputs length (L), w (F/L). Fixed left; full uniform load.
- [`CantileverEndCouple::new`](#cantileverendcouple): returns `CantileverEndCouple`; inputs length (L), m (F·L). Clockwise free-end couple; moment is −m throughout.
- [`CantileverPartialUniform::new`](#cantileverpartialuniform): returns `CantileverPartialUniform`; inputs length, a1, a2 (L), w (F/L). Uniform load between a1 and a2.
- [`CantileverTriangular::new`](#cantilevertriangular): returns `CantileverTriangular`; inputs length (L), w (F/L). w at the fixed end, zero at the free end.
- [`FixedPoint::new`](#fixedpoint): returns `FixedPoint`; inputs span, a (L), p (F). Both ends fixed; point force.
- [`FixedUniform::new`](#fixeduniform): returns `FixedUniform`; inputs span (L), w (F/L). Both ends fixed; full uniform load.
- [`ProppedPoint::new`](#proppedpoint): returns `ProppedPoint`; inputs span, a (L), p (F). Fixed left, simple support right.
- [`ProppedUniform::new`](#proppeduniform): returns `ProppedUniform`; inputs span (L), w (F/L). Propped cantilever; full uniform load.
- [`OverhangPoint::new`](#overhangpoint): returns `OverhangPoint`; inputs span, overhang (L), p (F). Supports at 0 and span; force at right free end.
- [`OverhangUniform::new`](#overhanguniform): returns `OverhangUniform`; inputs span, overhang (L), w (F/L). Uniform load over span plus right overhang.
- [`LoadedBeam::new`](#loadedbeam): returns `LoadedBeam`; inputs length (L), supports, loads: positions (L), forces (F), couples (F·L), intensities (F/L). Macaulay superposition; simple-simple, fixed-free, fixed-fixed or fixed-simple.
- [`LoadedBeam::simple`](#loadedbeam): returns `LoadedBeam`; inputs length (L), loads as above. Simple-simple shortcut constructor; borrows the load slice.

- [`Beam::length`](#length): returns Total length (L); inputs Checked beam. Includes an overhang when there is one.
- [`Beam::reactions`](#reactions): returns `Reactions`: forces (F), moments (F·L); inputs Checked beam. Fields of absent supports are zero.
- [`Beam::at`](#at): returns `Response`: shear (F), moment (F·L), slope (rad), deflection (L); inputs x (L), e (F/L²), i (L⁴). Each beam type implements `Beam`.
- [`ClosedFormExtremes::extremes`](#extremes): returns `Extremes`: moment (F·L), deflection (L), positions (L); inputs e (F/L²), i (L⁴). Only on types that implement this trait; else use search.

The root also exports `Float` (sealed for `f32` and `f64`), `Load`, `Supports`, `SpanLoad` and the result types above.
It also exports `Extreme` (one signed value and its position), `Error` and the version string `VERSION`.
Release 0.1 does not calculate continuous-beam extremes or do general stiffness-method analysis.

**Beams on two simple supports**

### `SimplePoint`

- **In plain words:** Answers: what happens in a beam that rests on two supports, with one heavy weight on it? Use it for a plank on two blocks with one load.

- **Call:**

```rust,ignore
// On `impl<T: Float> SimplePoint<T>`
pub fn new(span: T, a: T, p: T) -> Result<Self, Error>
```

- **Inputs:**

  - `span` (`T` (`f32` or `f64`), unit L): length of the beam between its supports. Limits: Above 0, finite.
  - `a` (`T` (`f32` or `f64`), unit L): where the force acts. Limits: Measured from the left end. From 0 up to the span (or length), finite.
  - `p` (`T` (`f32` or `f64`), unit F): the force, in force units. Limits: Positive means down. Any finite number.

- **Result:** A beam value. Use `reactions`, `at` and `extremes` on it.

- **Errors:**

- `Error::InvalidInput { name, reason }`: an input is not a finite number, `span` is 0 or less, or `a` is outside the beam. The error names the input. Inputs are checked in the order of the argument list. The field `name` tells which input is wrong. Correct that input so that it is inside the limits of the table above.

- **Example:**

```rust
use ricemath_beams::{Beam, SimplePoint};
// Lengths in m, forces in kN.
let beam = SimplePoint::new(6.0_f64, 2.0, 12.0)?;
println!("{:.3?}", beam.reactions()?);
```

```text
Reactions { force_a: 8.000, force_b: 4.000, moment_a: 0.000, moment_b: 0.000 }
```

- **Method:** Uses the standard textbook equations for a simply supported beam with one point force.

### `SimpleUniform`

- **In plain words:** Answers: what happens in a beam on two supports when a load is spread evenly along its whole length? Use it for a floor joist that carries a floor.

- **Call:**

```rust,ignore
// On `impl<T: Float> SimpleUniform<T>`
pub fn new(span: T, w: T) -> Result<Self, Error>
```

- **Inputs:**

  - `span` (`T` (`f32` or `f64`), unit L): length of the beam between its supports. Limits: Above 0, finite.
  - `w` (`T` (`f32` or `f64`), unit F/L): the load for each unit of length, in force per length. Limits: Positive means down. Any finite number.

- **Result:** A beam value. Use `reactions`, `at` and `extremes` on it.

- **Errors:**

- `Error::InvalidInput { name, reason }`: an input is not a finite number, or `span` is 0 or less. The error names the input. Inputs are checked in the order of the argument list. The field `name` tells which input is wrong. Correct that input so that it is inside the limits of the table above.

- **Example:**

```rust
use ricemath_beams::{Beam, SimpleUniform};
// Lengths in m, forces in kN.
let beam = SimpleUniform::new(6.0_f64, 10.0)?;
println!("{:.3?}", beam.reactions()?);
```

```text
Reactions { force_a: 30.000, force_b: 30.000, moment_a: 0.000, moment_b: 0.000 }
```

- **Method:** Uses the standard textbook equations for a simply supported beam with an even load.

### `SimplePartialUniform`

- **In plain words:** Answers: what happens in a beam on two supports when an even load covers only a part of it? Use it for a pile of bricks that lies on a part of a plank.

- **Call:**

```rust,ignore
// On `impl<T: Float> SimplePartialUniform<T>`
pub fn new(span: T, a1: T, a2: T, w: T) -> Result<Self, Error>
```

- **Inputs:**

  - `span` (`T` (`f32` or `f64`), unit L): length of the beam between its supports. Limits: Above 0, finite.
  - `a1` (`T` (`f32` or `f64`), unit L): where the load starts and ends, measured from the left end and `a2`. Limits: They must satisfy 0 <= a1 < a2 <= span. Finite.
  - `w` (`T` (`f32` or `f64`), unit F/L): the load for each unit of length, in force per length. Limits: Positive means down. Any finite number.

- **Result:** A beam value. Use `reactions`, `at` and `extremes` on it.

- **Errors:**

- `Error::InvalidInput { name, reason }`: an input is not a finite number, `span` is 0 or less, a position is outside the beam, or `a2` is not greater than `a1`. The error names the input. Inputs are checked in the order of the argument list. The field `name` tells which input is wrong. Correct that input so that it is inside the limits of the table above.

- **Example:**

```rust
use ricemath_beams::{Beam, SimplePartialUniform};
// Lengths in m, forces in kN.
let beam = SimplePartialUniform::new(6.0_f64, 1.0, 4.0, 5.0)?;
println!("{:.3?}", beam.reactions()?);
```

```text
Reactions { force_a: 8.750, force_b: 6.250, moment_a: 0.000, moment_b: 0.000 }
```

- **Method:** Uses the standard textbook equations for a simply supported beam with an even load on a part of the span.

### `SimpleTriangular`

- **In plain words:** Answers: what happens in a beam on two supports when the load grows in a straight line from zero at the left support to a peak at the right support? Use it for water that pushes on a sloping beam.

- **Call:**

```rust,ignore
// On `impl<T: Float> SimpleTriangular<T>`
pub fn new(span: T, w: T) -> Result<Self, Error>
```

- **Inputs:**

  - `span` (`T` (`f32` or `f64`), unit L): length of the beam between its supports. Limits: Above 0, finite.
  - `w` (`T` (`f32` or `f64`), unit F/L): the load at the right support, in force per length. Limits: Positive means down. It is the peak, not the average and not the total. Any finite number.

- **Result:** A beam value. Use `reactions`, `at` and `extremes` on it.

- **Errors:**

- `Error::InvalidInput { name, reason }`: an input is not a finite number, or `span` is 0 or less. The error names the input. Inputs are checked in the order of the argument list. The field `name` tells which input is wrong. Correct that input so that it is inside the limits of the table above.

- **Example:**

```rust
use ricemath_beams::{Beam, SimpleTriangular};
// Lengths in m, forces in kN.
let beam = SimpleTriangular::new(6.0_f64, 10.0)?;
println!("{:.3?}", beam.reactions()?);
```

```text
Reactions { force_a: 10.000, force_b: 20.000, moment_a: 0.000, moment_b: 0.000 }
```

- **Method:** Uses the standard textbook equations for a simply supported beam with a triangular load.

### `SimpleCouple`

- **In plain words:** Answers: what happens in a beam on two supports when a pure twist (a couple) acts at one point? Use it for a bracket that twists the beam.

- **Call:**

```rust,ignore
// On `impl<T: Float> SimpleCouple<T>`
pub fn new(span: T, a: T, m: T) -> Result<Self, Error>
```

- **Inputs:**

  - `span` (`T` (`f32` or `f64`), unit L): length of the beam between its supports. Limits: Above 0, finite.
  - `a` (`T` (`f32` or `f64`), unit L): where the couple acts. Limits: Measured from the left end. From 0 up to the span (or length), finite.
  - `m` (`T` (`f32` or `f64`), unit F·L): the couple, in force times length. Limits: Positive means clockwise. Any finite number.

- **Result:** A beam value. Use `reactions`, `at` and `extremes` on it.

- **Errors:**

- `Error::InvalidInput { name, reason }`: an input is not a finite number, `span` is 0 or less, or `a` is outside the beam. The error names the input. Inputs are checked in the order of the argument list. The field `name` tells which input is wrong. Correct that input so that it is inside the limits of the table above.

- **Example:**

```rust
use ricemath_beams::{Beam, SimpleCouple};
// Lengths in m, forces in kN.
let beam = SimpleCouple::new(6.0_f64, 2.0, 12.0)?;
println!("{:.3?}", beam.reactions()?);
```

```text
Reactions { force_a: -2.000, force_b: 2.000, moment_a: 0.000, moment_b: 0.000 }
```

- **Method:** Uses the standard textbook equations for a simply supported beam with one couple.

### `SimpleEndMoments`

- **In plain words:** Answers: what happens in a beam on two supports when the two ends are pushed by given bending moments and nothing else loads the beam? Use it when a joint at each end holds a known bending moment.

- **Call:**

```rust,ignore
// On `impl<T: Float> SimpleEndMoments<T>`
pub fn new(span: T, ma: T, mb: T) -> Result<Self, Error>
```

- **Inputs:**

  - `span` (`T` (`f32` or `f64`), unit L): length of the beam between its supports. Limits: Above 0, finite.
  - `ma` (`T` (`f32` or `f64`), unit F·L): the bending moments at the left and right end, in force times length and `mb`. Limits: Positive means the beam sags. Any finite number.

- **Result:** A beam value. Use `reactions`, `at` and `extremes` on it.

- **Errors:**

- `Error::InvalidInput { name, reason }`: an input is not a finite number, or `span` is 0 or less. The error names the input. Inputs are checked in the order of the argument list. The field `name` tells which input is wrong. Correct that input so that it is inside the limits of the table above.

- **Example:**

```rust
use ricemath_beams::{Beam, SimpleEndMoments};
// Lengths in m, forces in kN.
let beam = SimpleEndMoments::new(6.0_f64, 0.0, 12.0)?;
println!("{:.3?}", beam.reactions()?);
```

```text
Reactions { force_a: 2.000, force_b: -2.000, moment_a: 0.000, moment_b: 0.000 }
```

- **Method:** Uses the standard textbook equations for a simply supported beam with end moments.

**Cantilevers (fixed at one end, free at the other)**

### `CantileverPoint`

- **In plain words:** Answers: what happens in a beam that is built into a wall at one end, with one weight on it? Use it for a shelf bracket with one load.

- **Call:**

```rust,ignore
// On `impl<T: Float> CantileverPoint<T>`
pub fn new(length: T, a: T, p: T) -> Result<Self, Error>
```

- **Inputs:**

  - `length` (`T` (`f32` or `f64`), unit L): length of the beam from the wall to the free end. Limits: Above 0, finite.
  - `a` (`T` (`f32` or `f64`), unit L): where the force acts, measured from the wall (the fixed end). Limits: From 0 up to the length, finite.
  - `p` (`T` (`f32` or `f64`), unit F): the force, in force units. Limits: Positive means down. Any finite number.

- **Result:** A beam value. Use `reactions`, `at` and `extremes` on it.

- **Errors:**

- `Error::InvalidInput { name, reason }`: an input is not a finite number, `length` is 0 or less, or `a` is outside the beam. The error names the input. Inputs are checked in the order of the argument list. The field `name` tells which input is wrong. Correct that input so that it is inside the limits of the table above.

- **Example:**

```rust
use ricemath_beams::{Beam, CantileverPoint};
// Lengths in m, forces in kN.
let beam = CantileverPoint::new(3.0_f64, 2.0, 8.0)?;
println!("{:.3?}", beam.reactions()?);
```

```text
Reactions { force_a: 8.000, force_b: 0.000, moment_a: -16.000, moment_b: 0.000 }
```

- **Method:** Uses the standard textbook equations for a cantilever with one point force.

### `CantileverUniform`

- **In plain words:** Answers: what happens in a beam built into a wall when an even load covers its whole length? Use it for a balcony slab that carries its own weight.

- **Call:**

```rust,ignore
// On `impl<T: Float> CantileverUniform<T>`
pub fn new(length: T, w: T) -> Result<Self, Error>
```

- **Inputs:**

  - `length` (`T` (`f32` or `f64`), unit L): length of the beam. Limits: Above 0, finite.
  - `w` (`T` (`f32` or `f64`), unit F/L): the load for each unit of length, in force per length. Limits: Positive means down. Any finite number.

- **Result:** A beam value. Use `reactions`, `at` and `extremes` on it.

- **Errors:**

- `Error::InvalidInput { name, reason }`: an input is not a finite number, or `length` is 0 or less. The error names the input. Inputs are checked in the order of the argument list. The field `name` tells which input is wrong. Correct that input so that it is inside the limits of the table above.

- **Example:**

```rust
use ricemath_beams::{Beam, CantileverUniform};
// Lengths in m, forces in kN.
let beam = CantileverUniform::new(3.0_f64, 4.0)?;
println!("{:.3?}", beam.reactions()?);
```

```text
Reactions { force_a: 12.000, force_b: 0.000, moment_a: -18.000, moment_b: 0.000 }
```

- **Method:** Uses the standard textbook equations for a cantilever with an even load.

### `CantileverEndCouple`

- **In plain words:** Answers: what happens in a beam built into a wall when a twist (a couple) acts at the free end? Use it for a lever that you turn at its tip.

- **Call:**

```rust,ignore
// On `impl<T: Float> CantileverEndCouple<T>`
pub fn new(length: T, m: T) -> Result<Self, Error>
```

- **Inputs:**

  - `length` (`T` (`f32` or `f64`), unit L): length of the beam. Limits: Above 0, finite.
  - `m` (`T` (`f32` or `f64`), unit F·L): the couple at the free end, in force times length. Limits: Positive means clockwise. Any finite number.

- **Result:** A beam value. Use `reactions`, `at` and `extremes` on it.

- **Errors:**

- `Error::InvalidInput { name, reason }`: an input is not a finite number, or `length` is 0 or less. The error names the input. Inputs are checked in the order of the argument list. The field `name` tells which input is wrong. Correct that input so that it is inside the limits of the table above.

- **Example:**

```rust
use ricemath_beams::{Beam, CantileverEndCouple};
// Lengths in m, forces in kN.
let beam = CantileverEndCouple::new(3.0_f64, 6.0)?;
println!("{:.3?}", beam.reactions()?);
```

```text
Reactions { force_a: 0.000, force_b: 0.000, moment_a: -6.000, moment_b: 0.000 }
```

- **Method:** Uses the standard textbook equations for a cantilever with an end couple.

### `CantileverPartialUniform`

- **In plain words:** Answers: what happens in a beam built into a wall when an even load covers only a part of it? Use it for a shelf with books on the middle part.

- **Call:**

```rust,ignore
// On `impl<T: Float> CantileverPartialUniform<T>`
pub fn new(length: T, a1: T, a2: T, w: T) -> Result<Self, Error>
```

- **Inputs:**

  - `length` (`T` (`f32` or `f64`), unit L): length of the beam. Limits: Above 0, finite.
  - `a1` (`T` (`f32` or `f64`), unit L): where the load starts and ends, measured from the wall and `a2`. Limits: They must satisfy 0 <= a1 < a2 <= length. `a2` is a position, not a width. Finite.
  - `w` (`T` (`f32` or `f64`), unit F/L): the load for each unit of length, in force per length. Limits: Positive means down. Any finite number.

- **Result:** A beam value. Use `reactions`, `at` and `extremes` on it.

- **Errors:**

- `Error::InvalidInput { name, reason }`: an input is not a finite number, `length` is 0 or less, a position is outside the beam, or `a2` is not greater than `a1`. The error names the input. Inputs are checked in the order of the argument list. The field `name` tells which input is wrong. Correct that input so that it is inside the limits of the table above.

- **Example:**

```rust
use ricemath_beams::{Beam, CantileverPartialUniform};
// Lengths in m, forces in kN.
let beam = CantileverPartialUniform::new(3.0_f64, 1.0, 2.0, 4.0)?;
println!("{:.3?}", beam.reactions()?);
```

```text
Reactions { force_a: 4.000, force_b: 0.000, moment_a: -6.000, moment_b: 0.000 }
```

- **Method:** Uses the standard textbook equations for a cantilever with an even load on a part of it.

### `CantileverTriangular`

- **In plain words:** Answers: what happens in a beam built into a wall when the load is largest at the wall and falls in a straight line to zero at the free end? Use it for loose soil that leans on a short wall.

- **Call:**

```rust,ignore
// On `impl<T: Float> CantileverTriangular<T>`
pub fn new(length: T, w: T) -> Result<Self, Error>
```

- **Inputs:**

  - `length` (`T` (`f32` or `f64`), unit L): length of the beam. Limits: Above 0, finite.
  - `w` (`T` (`f32` or `f64`), unit F/L): the load at the wall, in force per length. Limits: Positive means down. It is the peak, not the total. Any finite number.

- **Result:** A beam value. Use `reactions`, `at` and `extremes` on it.

- **Errors:**

- `Error::InvalidInput { name, reason }`: an input is not a finite number, or `length` is 0 or less. The error names the input. Inputs are checked in the order of the argument list. The field `name` tells which input is wrong. Correct that input so that it is inside the limits of the table above.

- **Example:**

```rust
use ricemath_beams::{Beam, CantileverTriangular};
// Lengths in m, forces in kN.
let beam = CantileverTriangular::new(3.0_f64, 4.0)?;
println!("{:.3?}", beam.reactions()?);
```

```text
Reactions { force_a: 6.000, force_b: 0.000, moment_a: -6.000, moment_b: 0.000 }
```

- **Method:** Uses the standard textbook equations for a cantilever with a triangular load.

**Beams with fixed or propped ends**

### `FixedPoint`

- **In plain words:** Answers: what happens in a beam that is held firmly at both ends, with one weight on it? Use it for a beam that is cast into two walls.

- **Call:**

```rust,ignore
// On `impl<T: Float> FixedPoint<T>`
pub fn new(span: T, a: T, p: T) -> Result<Self, Error>
```

- **Inputs:**

  - `span` (`T` (`f32` or `f64`), unit L): length of the beam between its supports. Limits: Above 0, finite.
  - `a` (`T` (`f32` or `f64`), unit L): where the force acts. Limits: Measured from the left end. From 0 up to the span (or length), finite.
  - `p` (`T` (`f32` or `f64`), unit F): the force, in force units. Limits: Positive means down. Any finite number.

- **Result:** A beam value. Use `reactions`, `at` and `extremes` on it.

- **Errors:**

- `Error::InvalidInput { name, reason }`: an input is not a finite number, `span` is 0 or less, or `a` is outside the beam. The error names the input. Inputs are checked in the order of the argument list. The field `name` tells which input is wrong. Correct that input so that it is inside the limits of the table above.

- **Example:**

```rust
use ricemath_beams::{Beam, FixedPoint};
// Lengths in m, forces in kN.
let beam = FixedPoint::new(6.0_f64, 2.0, 12.0)?;
println!("{:.3?}", beam.reactions()?);
```

```text
Reactions { force_a: 8.889, force_b: 3.111, moment_a: -10.667, moment_b: -5.333 }
```

- **Method:** Uses the standard textbook equations for a beam fixed at both ends with one point force.

### `FixedUniform`

- **In plain words:** Answers: what happens in a beam that is held firmly at both ends when an even load covers it? Use it for a slab that is cast into two walls.

- **Call:**

```rust,ignore
// On `impl<T: Float> FixedUniform<T>`
pub fn new(span: T, w: T) -> Result<Self, Error>
```

- **Inputs:**

  - `span` (`T` (`f32` or `f64`), unit L): length of the beam between its supports. Limits: Above 0, finite.
  - `w` (`T` (`f32` or `f64`), unit F/L): the load for each unit of length, in force per length. Limits: Positive means down. Any finite number.

- **Result:** A beam value. Use `reactions`, `at` and `extremes` on it.

- **Errors:**

- `Error::InvalidInput { name, reason }`: an input is not a finite number, or `span` is 0 or less. The error names the input. Inputs are checked in the order of the argument list. The field `name` tells which input is wrong. Correct that input so that it is inside the limits of the table above.

- **Example:**

```rust
use ricemath_beams::{Beam, FixedUniform};
// Lengths in m, forces in kN.
let beam = FixedUniform::new(6.0_f64, 10.0)?;
println!("{:.3?}", beam.reactions()?);
```

```text
Reactions { force_a: 30.000, force_b: 30.000, moment_a: -30.000, moment_b: -30.000 }
```

- **Method:** Uses the standard textbook equations for a beam fixed at both ends with an even load.

### `ProppedPoint`

- **In plain words:** Answers: what happens in a beam that is built into a wall at the left and rests on a support at the right, with one weight on it? Use it for a beam with a post under its far end.

- **Call:**

```rust,ignore
// On `impl<T: Float> ProppedPoint<T>`
pub fn new(span: T, a: T, p: T) -> Result<Self, Error>
```

- **Inputs:**

  - `span` (`T` (`f32` or `f64`), unit L): length of the beam between its supports. Limits: Above 0, finite.
  - `a` (`T` (`f32` or `f64`), unit L): where the force acts. Limits: Measured from the left end. From 0 up to the span (or length), finite.
  - `p` (`T` (`f32` or `f64`), unit F): the force, in force units. Limits: Positive means down. Any finite number.

- **Result:** A beam value. Use `reactions`, `at` and `extremes` on it.

- **Errors:**

- `Error::InvalidInput { name, reason }`: an input is not a finite number, `span` is 0 or less, or `a` is outside the beam. The error names the input. Inputs are checked in the order of the argument list. The field `name` tells which input is wrong. Correct that input so that it is inside the limits of the table above.

- **Example:**

```rust
use ricemath_beams::{Beam, ProppedPoint};
// Lengths in m, forces in kN.
let beam = ProppedPoint::new(6.0_f64, 2.0, 12.0)?;
println!("{:.3?}", beam.reactions()?);
```

```text
Reactions { force_a: 10.222, force_b: 1.778, moment_a: -13.333, moment_b: 0.000 }
```

- **Method:** Uses the standard textbook equations for a propped cantilever with one point force.

### `ProppedUniform`

- **In plain words:** Answers: what happens in a beam that is built into a wall at the left and rests on a support at the right when an even load covers it? Use it for a floor beam with a post at one end.

- **Call:**

```rust,ignore
// On `impl<T: Float> ProppedUniform<T>`
pub fn new(span: T, w: T) -> Result<Self, Error>
```

- **Inputs:**

  - `span` (`T` (`f32` or `f64`), unit L): length of the beam between its supports. Limits: Above 0, finite.
  - `w` (`T` (`f32` or `f64`), unit F/L): the load for each unit of length, in force per length. Limits: Positive means down. Any finite number.

- **Result:** A beam value. Use `reactions`, `at` and `extremes` on it.

- **Errors:**

- `Error::InvalidInput { name, reason }`: an input is not a finite number, or `span` is 0 or less. The error names the input. Inputs are checked in the order of the argument list. The field `name` tells which input is wrong. Correct that input so that it is inside the limits of the table above.

- **Example:**

```rust
use ricemath_beams::{Beam, ProppedUniform};
// Lengths in m, forces in kN.
let beam = ProppedUniform::new(6.0_f64, 10.0)?;
println!("{:.3?}", beam.reactions()?);
```

```text
Reactions { force_a: 37.500, force_b: 22.500, moment_a: -45.000, moment_b: 0.000 }
```

- **Method:** Uses the standard textbook equations for a propped cantilever with an even load.

**Beams that reach past a support**

### `OverhangPoint`

- **In plain words:** Answers: what happens in a beam that rests on two supports and reaches past the right one, with one weight at the tip? Use it for a diving board with a person at the end.

- **Call:**

```rust,ignore
// On `impl<T: Float> OverhangPoint<T>`
pub fn new(span: T, overhang: T, p: T) -> Result<Self, Error>
```

- **Inputs:**

  - `span` (`T` (`f32` or `f64`), unit L): length of the beam between its supports. Limits: Above 0, finite.
  - `overhang` (`T` (`f32` or `f64`), unit L): how far the beam reaches past the right support. Limits: Above 0, finite. It is not the total length.
  - `p` (`T` (`f32` or `f64`), unit F): the force at the tip, in force units. Limits: Positive means down. Any finite number.

- **Result:** A beam value. Use `reactions`, `at` and `extremes` on it.

- **Errors:**

- `Error::InvalidInput { name, reason }`: an input is not a finite number, `span` or `overhang` is 0 or less. The error names the input. Inputs are checked in the order of the argument list. The field `name` tells which input is wrong. Correct that input so that it is inside the limits of the table above.

- **Example:**

```rust
use ricemath_beams::{Beam, OverhangPoint};
// Lengths in m, forces in kN.
let beam = OverhangPoint::new(6.0_f64, 2.0, 10.0)?;
println!("{:.3?}", beam.reactions()?);
```

```text
Reactions { force_a: -3.333, force_b: 13.333, moment_a: 0.000, moment_b: 0.000 }
```

- **Method:** Uses the standard textbook equations for a beam with one overhang and a force at its tip.

### `OverhangUniform`

- **In plain words:** Answers: what happens in a beam that rests on two supports and reaches past the right one, when an even load covers the whole beam? Use it for a roof beam that sticks out over a porch.

- **Call:**

```rust,ignore
// On `impl<T: Float> OverhangUniform<T>`
pub fn new(span: T, overhang: T, w: T) -> Result<Self, Error>
```

- **Inputs:**

  - `span` (`T` (`f32` or `f64`), unit L): length of the beam between its supports. Limits: Above 0, finite.
  - `overhang` (`T` (`f32` or `f64`), unit L): how far the beam reaches past the right support. Limits: Above 0, finite.
  - `w` (`T` (`f32` or `f64`), unit F/L): the load for each unit of length, in force per length. Limits: Positive means down. Any finite number.

- **Result:** A beam value. Use `reactions`, `at` and `extremes` on it.

- **Errors:**

- `Error::InvalidInput { name, reason }`: an input is not a finite number, `span` or `overhang` is 0 or less. The error names the input. Inputs are checked in the order of the argument list. The field `name` tells which input is wrong. Correct that input so that it is inside the limits of the table above.

- **Example:**

```rust
use ricemath_beams::{Beam, OverhangUniform};
// Lengths in m, forces in kN.
let beam = OverhangUniform::new(6.0_f64, 2.0, 10.0)?;
println!("{:.3?}", beam.reactions()?);
```

```text
Reactions { force_a: 26.667, force_b: 53.333, moment_a: 0.000, moment_b: 0.000 }
```

- **Method:** Uses the standard textbook equations for a beam with one overhang and an even load. This type has no exact extremes, so use `search_extremes`.

**Several loads on one beam**

### `LoadedBeam`

- **In plain words:** Answers: what happens in a beam that carries many loads at the same time? Use it when one load type is not enough. It adds the effect of each load.

- **Call:**

```rust,ignore
// On `impl<'a, T: Float> LoadedBeam<'a, T>`
pub fn new(
    length: T,
    supports: Supports,
    loads: &'a [Load<T>],
) -> Result<Self, Error>
pub fn simple(length: T, loads: &'a [Load<T>]) -> Result<Self, Error>
```

- **Inputs:**

  - `length` (`T` (`f32` or `f64`), unit L): length of the beam. Limits: Above 0, finite.
  - `loads` (`&[Load<T>]`, unit F, L, F·L, F/L (see the list)): a list of loads. Limits: Each one is a `Point` (force and position), a `Couple` (twist and position) or a `Distributed` load (start, end and the load at each of them). All positions are from 0 up to the length. For a `Distributed` load the end must be above the start. All numbers are finite. The list may be empty.

`supports` (only for `LoadedBeam::new`): how the beam is held. One of `SimpleSimple` (two simple supports), `FixedFree` (a cantilever), `FixedFixed` (fixed at both ends) or `FixedSimple` (a propped cantilever).

- **Result:** A beam value. Use `reactions` and `at` on it. Use `search_extremes` for its largest values.

`Supports` is an enum: `SimpleSimple` (a simple support at each end), `FixedFree` (fixed left, free right), `FixedFixed` and `FixedSimple` (fixed left, simple right).

`Load<T>` is an enum:

| Variant | Fields | Meaning |
|---|---|---|
| `Load::Point` | `a` (L), `p` (F) | A point force at `a`, positive down. |
| `Load::Couple` | `a` (L), `m` (F·L) | A couple at `a`, positive clockwise. |
| `Load::Distributed` | `a1`, `a2` (L), `w1`, `w2` (F/L) | A load from `a1` to `a2` (`a2` above `a1`). It is `w1` at `a1` and `w2` at `a2`, with a straight line between. Positive down. |

- **Errors:**

- `Error::InvalidInput { name, reason }`: `length` is not finite or is 0 or less; or a load number is not finite, a position is outside the beam, or a distributed load ends before it starts. The field `name` tells which input is wrong. Correct that input so that it is inside the limits of the table above.

- **Example:**

```rust
use ricemath_beams::{Beam, Load, LoadedBeam, Supports};
// Lengths in m, forces in kN.
let loads = [
    Load::Point { a: 2.0, p: 12.0 },
    Load::Distributed {
        a1: 0.0,
        a2: 6.0,
        w1: 5.0,
        w2: 5.0,
    },
];
let beam = LoadedBeam::new(6.0_f64, Supports::SimpleSimple, &loads)?;
println!("{:.3?}", beam.reactions()?);
```

```text
Reactions { force_a: 23.000, force_b: 19.000, moment_a: 0.000, moment_b: 0.000 }
```

- **Method:** Adds the effect of each load with the superposition rule: the effects of single loads add up.

**Influence lines (one unit force that moves along the beam)**

### `batch_kernel`

- **Call:** `batch_kernel()`
- **Example:** `assert!(["scalar", "avx2", "neon"].contains(&ricemath_beams::batch_kernel()));`

- **In plain words:** Tells which lane kernel the batch functions use.

- **Inputs:** None.

- **Result:** The text `"avx2"`, `"neon"` or `"scalar"`, according to the enabled features, target and processor support described above.

- **Errors:** Never.

- **Method:** Reports the selected lane kernel name: `"avx2"` on supported x86_64 builds with `simd` and `std`, `"neon"` on ARM64 builds with `simd`, and `"scalar"` otherwise or when `RICEMATH_BEAMS_FORCE_SCALAR` is set.


### `influence_reaction_a_batch`

- **Call:** `influence_reaction_a_batch(span, load_x, out)`
- **Example:** `influence_reaction_a_batch(&[4.0_f64], &[2.0], &mut [Ok(0.0)])?;`

- **In plain words:** Answers: what share of a moving weight does the left support carry, for many positions in one call?

- **Inputs:**
- `span`: a slice of spans. Each above 0, finite.
- `load_x`: a slice of load positions, as long as `span`.
- `out`: a slice for the results, as long as `span`.

- **Result:** One result for each lane, the same as `influence_reaction_a`. A wrong slice length gives `BatchError` and writes nothing.

- **Errors:** A slice has the wrong length. A lane with a bad input holds the error of the scalar function.

- **Method:** Calls the scalar function for each lane, in chunks of 64.


### `influence_reaction_b_batch`

- **Call:** `influence_reaction_b_batch(span, load_x, out)`
- **Example:** `influence_reaction_b_batch(&[4.0_f64], &[2.0], &mut [Ok(0.0)])?;`

- **In plain words:** Answers: what share of a moving weight does the right support carry, for many positions in one call?

- **Inputs:**
- `span`: a slice of spans. Each above 0, finite.
- `load_x`: a slice of load positions, as long as `span`.
- `out`: a slice for the results, as long as `span`.

- **Result:** One result for each lane, the same as `influence_reaction_b`.

- **Errors:** A slice has the wrong length. A lane with a bad input holds the error of the scalar function.

- **Method:** Calls the scalar function for each lane, in chunks of 64.


### `influence_shear_batch`

- **Call:** `influence_shear_batch(span, section, load_x, out)`
- **Example:** `influence_shear_batch(&[4.0_f64], &[1.0], &[2.0], &mut [Ok(0.0)])?;`

- **In plain words:** Answers: what shear does a moving weight cause at one section, for many inputs in one call?

- **Inputs:**
- `span`, `section`, `load_x`: slices of the same length, in this order.
- `out`: a slice for the results, as long as `span`.

- **Result:** One result for each lane, the same as `influence_shear`.

- **Errors:** A slice has the wrong length. A lane with a bad input holds the error of the scalar function.

- **Method:** Calls the scalar function for each lane, in chunks of 64.


### `influence_moment_batch`

- **Call:** `influence_moment_batch(span, section, load_x, out)`
- **Example:** `influence_moment_batch(&[4.0_f64], &[2.0], &[2.0], &mut [Ok(0.0)])?;`

- **In plain words:** Answers: what bending moment does a moving weight cause at one section, for many inputs in one call?

- **Inputs:**
- `span`, `section`, `load_x`: slices of the same length, in this order.
- `out`: a slice for the results, as long as `span`.

- **Result:** One result for each lane, the same as `influence_moment`.

- **Errors:** A slice has the wrong length. A lane with a bad input holds the error of the scalar function.

- **Method:** Calls the scalar function for each lane, in chunks of 64.


### `BatchError`

- **Call:** `BatchError::LengthMismatch { name, expected, found }`
- **Example:** `BatchError::LengthMismatch { name: "out", expected: 3, found: 2 }`

- **In plain words:** The error of a batch function when a slice has the wrong length.

- **Inputs:** None. It is a type.

- **Result:** `LengthMismatch` with the name of the slice, the length that is needed and the length found.

- **Errors:** Not applicable.

- **Method:** Compares the length of each slice with the length of `span`.

### `influence_reaction_a`

- **In plain words:** Answers: how much of a moving weight does the left support carry? You get a number for each place of the weight. Multiply it by the weight.

- **Call:**

```rust,ignore
pub fn influence_reaction_a<T: Float>(
    span: T,
    load_x: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `span` (`T` (`f32` or `f64`), unit L): length of the simple span. Limits: Above 0, finite.
  - `load_x` (`T` (`f32` or `f64`), unit L): where the unit force is, measured from the left support. Limits: From 0 up to the span.

- **Result:** A number for one unit force. 1 means the left support carries all of it.

- **Errors:**

- `Error::InvalidInput { name, reason }`: `span` is 0 or less or not finite; `load_x` is outside the span or not finite. The field `name` tells which input is wrong. Correct that input so that it is inside the limits of the table above.

- **Example:**

```rust
use ricemath_beams::influence_reaction_a;
// Span 10 m, unit force 2.5 m from the left support.
println!("{}", influence_reaction_a(10.0_f64, 2.5)?);
```

```text
0.75
```

- **Method:** Uses the statics of a simple span: the two supports share the force by the distance to the force.

### `influence_reaction_b`

- **In plain words:** Answers: how much of a moving weight does the right support carry? You get a number for each place of the weight. Multiply it by the weight.

- **Call:**

```rust,ignore
pub fn influence_reaction_b<T: Float>(
    span: T,
    load_x: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `span` (`T` (`f32` or `f64`), unit L): length of the simple span. Limits: Above 0, finite.
  - `load_x` (`T` (`f32` or `f64`), unit L): where the unit force is, measured from the left support (not from the right one). Limits: From 0 up to the span.

- **Result:** A number for one unit force.

- **Errors:**

- `Error::InvalidInput { name, reason }`: `span` is 0 or less or not finite; `load_x` is outside the span or not finite. The field `name` tells which input is wrong. Correct that input so that it is inside the limits of the table above.

- **Example:**

```rust
use ricemath_beams::influence_reaction_b;
// Span 10 m, unit force 2.5 m from the left support.
println!("{}", influence_reaction_b(10.0_f64, 2.5)?);
```

```text
0.25
```

- **Method:** Uses the statics of a simple span: the two supports share the force by the distance to the force.

### `influence_shear`

- **In plain words:** Answers: how much shear (the sideways cutting force) does a moving weight cause at one chosen section of the beam? Multiply the result by the weight.

- **Call:**

```rust,ignore
pub fn influence_shear<T: Float>(
    span: T,
    section: T,
    load_x: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `span` (`T` (`f32` or `f64`), unit L): length of the simple span. Limits: Above 0, finite.
  - `section` (`T` (`f32` or `f64`), unit L): the place that you look at, measured from the left support. Limits: From 0 up to the span.
  - `load_x` (`T` (`f32` or `f64`), unit L): where the unit force is, measured from the left support. Limits: From 0 up to the span. Give `section` first, then `load_x`.

- **Result:** The shear at the section for one unit force.

- **Errors:**

- `Error::InvalidInput { name, reason }`: `span` is 0 or less or not finite; `section` or `load_x` is outside the span or not finite. The field `name` tells which input is wrong. Correct that input so that it is inside the limits of the table above.

- **Example:**

```rust
use ricemath_beams::influence_shear;
// Span 10 m, section 4 m from the left support, unit force at 2.5 m.
println!("{}", influence_shear(10.0_f64, 4.0, 2.5)?);
```

```text
-0.25
```

- **Method:** Uses the statics of a simple span: the shear is the left support force, less the unit force when it is left of the section.

### `influence_moment`

- **In plain words:** Answers: how much bending moment does a moving weight cause at one chosen section of the beam? Multiply the result by the weight.

- **Call:**

```rust,ignore
pub fn influence_moment<T: Float>(
    span: T,
    section: T,
    load_x: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `span` (`T` (`f32` or `f64`), unit L): length of the simple span. Limits: Above 0, finite.
  - `section` (`T` (`f32` or `f64`), unit L): the place that you look at, measured from the left support. Limits: From 0 up to the span.
  - `load_x` (`T` (`f32` or `f64`), unit L): where the unit force is, measured from the left support. Limits: From 0 up to the span. Give `section` first, then `load_x`.

- **Result:** The bending moment at the section for one unit force, in length units.

- **Errors:**

- `Error::InvalidInput { name, reason }`: `span` is 0 or less or not finite; `section` or `load_x` is outside the span or not finite. The field `name` tells which input is wrong. Correct that input so that it is inside the limits of the table above.

- **Example:**

```rust
use ricemath_beams::influence_moment;
// Span 10 m, section 4 m from the left support, unit force at 2.5 m.
println!("{}", influence_moment(10.0_f64, 4.0, 2.5)?);
```

```text
1.5
```

- **Method:** Uses the statics of a simple span: the moment is the moment of the forces on one side of the section.

**Moving loads and continuous beams**

### `moving_max_moment_at`

- **In plain words:** Answers: what is the largest bending moment at one chosen section when a train of wheel loads drives over a beam? Use it to check one place of a bridge.

- **Call:**

```rust,ignore
pub fn moving_max_moment_at<T: Float>(
    span: T,
    section: T,
    axles: &[T],
    spacings: &[T],
) -> Result<MovingMoment<T>, Error>
```

- **Inputs:**

  - `span` (`T` (`f32` or `f64`), unit L): length of the simple span. Limits: Above 0, finite.
  - `section` (`T` (`f32` or `f64`), unit L): the place that you look at, measured from the left support. Limits: From 0 up to the span.
  - `axles` (`&[T]`, unit F): the forces of the axles, front axle first. Limits: At least one axle. Each is 0 or more, finite.
  - `spacings` (`&[T]`, unit L): the distances between neighbouring axles. Limits: One fewer than the axles. Each is above 0, finite. They are not positions.

- **Result:** A `MovingMoment` with the largest `value`, the `section` and the position of the first axle (`front`).

`MovingMoment` fields (all of type `T`):

| Field | Unit | Meaning |
|---|---|---|
| `value` | F·L | The largest bending moment. |
| `section` | L | The position of the section that has this moment. |
| `front` | L | The position of the first axle of the train for this moment. |

- **Errors:**

- `Error::InvalidInput { name, reason }`: an input is not valid or the train is empty; the number of spacings is not one fewer than the axles (a length mismatch error); or the result is not finite. The field `name` tells which input is wrong. Correct that input so that it is inside the limits of the table above.
- `Error::LengthMismatch { name, expected, found }`: the number of `spacings` is not the number of `axles` minus one. Give one spacing less than axles.
- `Error::NoValue { reason }`: a result is not finite in `f32` or `f64`. Use `f64`, or smaller loads and shorter spans.

- **Example:**

```rust
use ricemath_beams::moving_max_moment_at;
// Span 12 m, two axles of 100 kN with 3 m between them, section at 6 m.
let result =
    moving_max_moment_at(12.0_f64, 6.0, &[100.0, 100.0], &[3.0])?;
println!("{:.3?}", result);
```

```text
MovingMoment { value: 450.000, section: 6.000, front: 6.000 }
```

- **Method:** Tries the train at the places where an axle is at the section or at a support, and keeps the largest moment.

### `moving_max_moment`

- **In plain words:** Answers: what is the largest bending moment anywhere in the beam when a train of wheel loads drives over it, and where is it? The answer is not always at the middle.

- **Call:**

```rust,ignore
pub fn moving_max_moment<T: Float>(
    span: T,
    axles: &[T],
    spacings: &[T],
) -> Result<MovingMoment<T>, Error>
```

- **Inputs:**

  - `span` (`T` (`f32` or `f64`), unit L): length of the simple span. Limits: Above 0, finite.
  - `axles` (`&[T]`, unit F): the forces of the axles, front axle first. Limits: At least one axle. Each is 0 or more, finite.
  - `spacings` (`&[T]`, unit L): the distances between neighbouring axles. Limits: One fewer than the axles. Each is above 0, finite. They are not positions.

- **Result:** A `MovingMoment` with the largest `value`, its `section` and the position of the first axle (`front`).

- **Errors:**

- `Error::InvalidInput { name, reason }`: an input is not valid or the train is empty; the number of spacings is not one fewer than the axles (a length mismatch error); or the result is not finite. The field `name` tells which input is wrong. Correct that input so that it is inside the limits of the table above.
- `Error::LengthMismatch { name, expected, found }`: the number of `spacings` is not the number of `axles` minus one. Give one spacing less than axles.
- `Error::NoValue { reason }`: a result is not finite in `f32` or `f64`. Use `f64`, or smaller loads and shorter spans.

- **Example:**

```rust
use ricemath_beams::moving_max_moment;
// Span 12 m, two axles of 100 kN with 3 m between them.
let result = moving_max_moment(12.0_f64, &[100.0, 100.0], &[3.0])?;
println!("{:.3?}", result);
```

```text
MovingMoment { value: 459.375, section: 6.750, front: 6.750 }
```

- **Method:** Searches the places of the train that can give the largest moment and keeps the largest one.

### `continuous_span_ends`

- **In plain words:** Answers: what bending moments and shear forces act at the supports of a beam that lies over three or more supports? Use it for a floor beam that rests on several walls.

- **Call:**

```rust,ignore
pub fn continuous_span_ends<T: Float, const N: usize>(
    spans: &[SpanLoad<T>; N],
) -> Result<[SpanEnds<T>; N], Error>
```

- **Inputs:**

  - `spans` (`&[SpanLoad<T>; N]`, unit see `SpanLoad`): a fixed-size list with one `SpanLoad` for each span. Limits: A `SpanLoad` has `length` (above 0), `w` (even load for each unit of length, positive down), `p` (one point force, positive down, 0 for none) and `a` (where `p` acts, from the left support of that span, from 0 up to `length`). All finite. The outer two supports are simple. There must be at least one span.

Prefer `f64`: long spans can overflow `f32`.

- **Result:** One `SpanEnds` for each span: bending moments and shear forces at its left and right ends.

`SpanLoad` fields (all of type `T`): `length` (L, above 0), `w` (F/L, even load on the full span, positive down), `p` (F, one point force, positive down, 0 for none) and `a` (L, place of `p` from the left support of the span, from 0 up to `length`).

`SpanEnds` fields (all of type `T`):

| Field | Unit | Meaning |
|---|---|---|
| `moment_left` | F·L | Bending moment at the left support of the span. |
| `moment_right` | F·L | Bending moment at the right support of the span. |
| `shear_left` | F | Shear force just right of the left support. |
| `shear_right` | F | Shear force just left of the right support. |

- **Errors:**

- `Error::InvalidInput { name, reason }`: the list is empty; a length is 0 or less; a number is not finite; `a` is outside its span; or a result is not finite. The field `name` tells which input is wrong. Correct that input so that it is inside the limits of the table above.
- `Error::NoValue { reason }`: a result is not finite in `f32` or `f64`. Use `f64`, or smaller loads and shorter spans.

- **Example:**

```rust
use ricemath_beams::{SpanLoad, continuous_span_ends};
// Two spans. Lengths in m, forces in kN.
let spans = [
    SpanLoad {
        length: 5.0_f64,
        w: 10.0,
        p: 0.0,
        a: 0.0,
    },
    SpanLoad {
        length: 6.0,
        w: 10.0,
        p: 20.0,
        a: 3.0,
    },
];
for (k, ends) in continuous_span_ends(&spans)?.iter().enumerate() {
    println!("span {k}: {ends:.3?}");
}
```

```text
span 0: SpanEnds { moment_left: 0.000, moment_right: -51.023, shear_left: 14.795, shear_right: -35.205 }
span 1: SpanEnds { moment_left: -51.023, moment_right: 0.000, shear_left: 48.504, shear_right: -31.496 }
```

- **Method:** Uses the three-moment equation: a set of equations that links the moments at neighbouring supports.

### `continuous_at`

- **In plain words:** Answers: what are shear, moment, slope and deflection at one place of a beam over several supports?

- **Call:**

```rust,ignore
pub fn continuous_at<T: Float, const N: usize>(
    spans: &[SpanLoad<T>; N],
    span: usize,
    x: T,
    e: T,
    i: T,
) -> Result<Response<T>, Error>
```

- **Inputs:**

  - `spans` (`&[SpanLoad<T>; N]`, unit see `SpanLoad`): a fixed-size list with one `SpanLoad` for each span. Limits: A `SpanLoad` has `length` (above 0), `w` (even load for each unit of length, positive down), `p` (one point force, positive down, 0 for none) and `a` (where `p` acts, from the left support of that span, from 0 up to `length`). All finite. The outer two supports are simple. There must be at least one span.
  - `span` (`usize`, unit none (count from 0)): the number of the span, counted from 0. Limits: Finite.
  - `x` (`T` (`f32` or `f64`), unit L): the place, measured from the left support of that span. Limits: From 0 up to its length.
  - `e` (`T` (`f32` or `f64`), unit F/L²): modulus of elasticity of the material (its stiffness). Limits: Above 0, finite.
  - `i` (`T` (`f32` or `f64`), unit L⁴): second moment of area of the cross section (how stiff its shape is). Limits: Above 0, finite. Use units that match the loads and lengths.

- **Result:** A `Response` with `shear`, `moment`, `slope` and `deflection`.

`Response` fields (all of type `T`):

| Field | Unit | Meaning |
|---|---|---|
| `shear` | F | Shear force `V = dM/dx`. At a point force it is the right-side value. |
| `moment` | F·L | Bending moment, sagging positive. At a couple it is the right-side value. |
| `slope` | rad | Slope of the deflection, counterclockwise positive, small angles. |
| `deflection` | L | Deflection, upward positive. A downward load on a simple span gives a negative value. |

- **Errors:**

- `Error::InvalidInput { name, reason }`: the spans are not valid (as for `continuous_span_ends`); `span` is not below the number of spans; `x` is outside the span; or `e` or `i` is not above 0 or not finite. The field `name` tells which input is wrong. Correct that input so that it is inside the limits of the table above.

- **Example:**

```rust
use ricemath_beams::{SpanLoad, continuous_at};
// Two spans. Look at 3 m from the left support of span 1.
let spans = [
    SpanLoad {
        length: 5.0_f64,
        w: 10.0,
        p: 0.0,
        a: 0.0,
    },
    SpanLoad {
        length: 6.0,
        w: 10.0,
        p: 20.0,
        a: 3.0,
    },
];
println!("{:.6?}", continuous_at(&spans, 1, 3.0, 210.0e6, 8.0e-5)?);
```

```text
Response { shear: -1.496212, moment: 49.488636, slope: -0.000759, deflection: -0.008568 }
```

- **Method:** Solves the three-moment equation for all spans, then adds the effect of the loads on the chosen span.

**Finding the largest values**

### `search_extremes`

- **In plain words:** Answers: where is the bending moment largest, and where does the beam bend most? Use it for a beam type that has no exact answer.

- **Call:**

```rust,ignore
pub fn search_extremes<T: Float, B: Beam<T>>(
    beam: &B,
    e: T,
    i: T,
    couples: &[T],
) -> Result<Extremes<T>, Error>
```

- **Inputs:**

  - `beam` (`&B` (any `Beam<T>`), no unit): any beam value of this library. Limits: Finite.
  - `e` (`T` (`f32` or `f64`), unit F/L²): modulus of elasticity (stiffness of the material). Limits: Above 0, finite.
  - `i` (`T` (`f32` or `f64`), unit L⁴): second moment of area (stiffness of the cross-section shape). Limits: Above 0, finite.
  - `couples` (`&[T]`, unit L): the positions of all couples on the beam, each from 0 up to the length of the beam. Limits: Use an empty list when there are none. If you leave one out, the search can miss a peak.

- **Result:** An `Extremes` value: the largest moment and the largest deflection, each with its position.

`Extremes` has two fields, `moment` and `deflection`. Each one is an `Extreme<T>`:

| Field | Unit | Meaning |
|---|---|---|
| `value` | F·L or L | The value with the largest absolute size. It keeps its sign. |
| `x` | L | Its position. When two positions tie, the smaller one. |

The value on each side of an applied couple counts.

- **Errors:**

- `Error::InvalidInput { name, reason }`: `e` or `i` is not above 0 or not finite; a couple position is outside the beam; the beam gives an error; or a result is not finite. The field `name` tells which input is wrong. Correct that input so that it is inside the limits of the table above.
- `Error::NoValue { reason }`: a result is not finite in `f32` or `f64`. Use `f64`, or smaller loads and shorter spans.

- **Example:**

```rust
use ricemath_beams::{SimpleUniform, search_extremes};
let beam = SimpleUniform::new(6.0_f64, 10.0)?;
// No couples on this beam.
println!("{:.6?}", search_extremes(&beam, 210.0e6, 8.0e-5, &[])?);
```

```text
Extremes { moment: Extreme { value: 45.000000, x: 3.000000 }, deflection: Extreme { value: -0.010045, x: 3.000000 } }
```

- **Method:** Looks at many points of the beam and refines the best ones. It can miss two peaks very close together.

### `beam_check`

- **In plain words:** Answers: what do the supports carry, how large is the shear, where and how large are the moment and the deflection, and how large is the bending stress? One call gives one record, so you do not select and join small functions.

- **Call:**

```rust,ignore
pub fn beam_check<T: Float>(
    length: T,
    case: BeamCase<T>,
    e: T,
    i: T,
    extreme_fibre: T,
) -> Result<BeamCheck<T>, Error>
```

Use `ricemath_beams::whole_task::{beam_check, BeamCase}`; the crate root does not export them. The crate has no units: use one set, for example N, m and Pa.

- **Inputs:**

  - `length` (`T`, unit L): length of the beam. Limits: Above 0, finite.
  - `case` (`BeamCase<T>`, no unit): `SimplePoint {a, p}`, `SimpleUniform {w}`, `CantileverPoint {a, p}`, `CantileverUniform {w}`, `FixedPoint {a, p}`, `FixedUniform {w}`, `ProppedPoint {a, p}` or `ProppedUniform {w}`. Limits: as the type of the same name.
  - `e` (`T`, unit F/L²): modulus of elasticity. Limits: Above 0, finite.
  - `i` (`T`, unit L⁴): second moment of area. Limits: Above 0, finite.
  - `extreme_fibre` (`T`, unit L): distance from the neutral axis to the outer edge. Limits: Above 0, finite.

- **Result:** A `BeamCheck`: `reactions`, `largest_shear`, `extremes`, `stress` (largest bending stress, absolute value) and `span_ratio` (`None` when the deflection is 0). It is a calculation, not a design check: it has no permitted stress and no safety factor.

- **Errors:**

- `Error::InvalidInput { name, reason }`: an input is not valid; `name` is the first bad argument in argument order.
- `Error::NoValue { reason }`: a result is not finite in `f32` or `f64`.

- **Example:**

```rust
use ricemath_beams::whole_task::{BeamCase, beam_check};
let c = beam_check(
    6.0_f64,
    BeamCase::SimpleUniform { w: 10000.0 },
    210e9,
    8.356e-5,
    0.15,
)?;
println!(
    "{} {:.4} {:.1}",
    c.reactions.force_a, c.extremes.deflection.value, c.stress
);
```

```text
30000 -0.0096 80780277.6
```

- **Method:** Joins the existing functions; no formula is written twice.

**Reading the results of a beam**

### `length`

- **In plain words:** Answers: how long is this beam? The positions that you can ask about run from 0 up to this length.

- **Call:**

```rust,ignore
// In `trait Beam<T: Float>`
fn length(&self) -> T
```

- **Inputs:**

None. The function takes only the beam (`&self`).

No inputs besides the beam.

- **Result:** The total length, in your length unit.

- **Errors:**

- None. This function does not fail.

- **Example:**

```rust
use ricemath_beams::{Beam, SimpleUniform};
let beam = SimpleUniform::new(6.0_f64, 10.0)?;
println!("{}", beam.length());
```

```text
6
```

- **Method:** Returns the length that you gave when you made the beam.

### `reactions`

- **In plain words:** Answers: how hard does each support push or hold the beam? Use it to size a post or a bolt.

- **Call:**

```rust,ignore
// In `trait Beam<T: Float>`
fn reactions(&self) -> Result<Reactions<T>, Error>
```

- **Inputs:**

None. The function takes only the beam (`&self`).

No inputs besides the beam.

- **Result:** A `Reactions` value: `force_a` and `force_b` (positive means up) and `moment_a` and `moment_b` (the holding moments of fixed ends; 0 for simple supports).

`Reactions` fields (all of type `T`):

| Field | Unit | Meaning |
|---|---|---|
| `force_a` | F | Force of support A (the left one), positive up. |
| `force_b` | F | Force of support B, positive up. 0 when the beam has no support B. |
| `moment_a` | F·L | Beam bending moment at a fixed support A, sagging positive. 0 at a simple support. |
| `moment_b` | F·L | Beam bending moment at a fixed support B. 0 at a simple support and at a free end. |

- **Errors:**

- `Error::NoValue { reason }`: a result is not finite in the number type. Use `f64`, or smaller loads and shorter spans.

- **Example:**

```rust
use ricemath_beams::{Beam, SimpleUniform};
let beam = SimpleUniform::new(6.0_f64, 10.0)?;
println!("{:.3?}", beam.reactions()?);
```

```text
Reactions { force_a: 30.000, force_b: 30.000, moment_a: 0.000, moment_b: 0.000 }
```

- **Method:** Uses the statics of the beam and the textbook equations of its type.

### `at`

- **In plain words:** Answers: what are shear, bending moment, slope and deflection at one place of the beam? Use it to draw a diagram.

- **Call:**

```rust,ignore
// In `trait Beam<T: Float>`
fn at(&self, x: T, e: T, i: T) -> Result<Response<T>, Error>
```

- **Inputs:**

  - `x` (`T` (`f32` or `f64`), unit L): the place, from 0 up to the length of the beam, finite. Limits: Finite.
  - `e` (`T` (`f32` or `f64`), unit F/L²): modulus of elasticity (stiffness of the material). Limits: Above 0, finite.
  - `i` (`T` (`f32` or `f64`), unit L⁴): second moment of area (stiffness of the cross-section shape). Limits: Above 0, finite.

- **Result:** A `Response` with `shear`, `moment`, `slope` (in radians) and `deflection`. A downward load gives a negative deflection.

- **Errors:**

- `Error::InvalidInput { name, reason }`: `x` is outside the beam or not finite; `e` or `i` is not above 0 or not finite; or a result is not finite. The field `name` tells which input is wrong. Correct that input so that it is inside the limits of the table above.
- `Error::NoValue { reason }`: a result is not finite in `f32` or `f64`. Use `f64`, or smaller loads and shorter spans.

- **Example:**

```rust
use ricemath_beams::{Beam, SimpleUniform};
// E = 210e6 kN/m², I = 8e-5 m⁴, at midspan.
let beam = SimpleUniform::new(6.0_f64, 10.0)?;
println!("{:.6?}", beam.at(3.0, 210.0e6, 8.0e-5)?);
```

```text
Response { shear: 0.000000, moment: 45.000000, slope: -0.000000, deflection: -0.010045 }
```

- **Method:** Evaluates the textbook equations of the beam type at `x`.

### `extremes`

- **In plain words:** Answers: what is the largest bending moment, and the largest bend, of this beam, and where are they? Types that have an exact form give it directly.

- **Call:**

```rust,ignore
// In `trait ClosedFormExtremes<T: Float>: Beam<T>`
fn extremes(&self, e: T, i: T) -> Result<Extremes<T>, Error>
```

- **Inputs:**

  - `e` (`T` (`f32` or `f64`), unit F/L²): modulus of elasticity. Limits: Above 0, finite.
  - `i` (`T` (`f32` or `f64`), unit L⁴): second moment of area. Limits: Above 0, finite.

- **Result:** An `Extremes` value: the largest moment and the largest deflection, each with its position `x`.

- **Errors:**

- `Error::InvalidInput { name, reason }`: `e` or `i` is not above 0 or not finite; or a result is not finite. The field `name` tells which input is wrong. Correct that input so that it is inside the limits of the table above.
- `Error::NoValue { reason }`: a result is not finite in `f32` or `f64`. Use `f64`, or smaller loads and shorter spans.

- **Example:**

```rust
use ricemath_beams::{ClosedFormExtremes, SimpleUniform};
let beam = SimpleUniform::new(6.0_f64, 10.0)?;
println!("{:.6?}", beam.extremes(210.0e6, 8.0e-5)?);
```

```text
Extremes { moment: Extreme { value: 45.000000, x: 3.000000 }, deflection: Extreme { value: -0.010045, x: 3.000000 } }
```

- **Method:** Uses the exact textbook equations for the peak of that beam type. Types without this method use `search_extremes`.

## Errors

`Error` is non-exhaustive: new variants can come in later releases. It implements `Display` and `core::error::Error`.
Constructors check their inputs. Evaluation checks its call arguments and finite results.

| Error | When returned |
|---|---|
| `InvalidInput { name, reason }` | Nonfinite input, nonpositive length/e/i, out-of-beam position, or partial load with a2 ≤ a1. Also empty axle/span arrays, negative axle loads, nonpositive spacings, or an invalid continuous span index. |
| `LengthMismatch { name, expected, found }` | The moving-load spacing count is not the axle count minus one. |
| `NoValue { reason }` | A calculated result is nonfinite in the chosen float type. |

Ordinary signed loads can be positive, zero or negative. They must be finite. Axle loads must be nonnegative.
Positions include both ends. Inputs are checked in argument order: `at` checks x, then e, then i.
An invalid slice element names its slice (`loads`, `spans`, `axles`, `spacings`, or `couples`).

## Number types

Use a `_f32` or `_f64` input suffix to choose the float type. The same public API supports both.
The crate allocates nothing. Square roots use `libm` through `Float`. `Float` is a sealed trait: only `f32` and `f64` implement it.

**Sign rules.** The same rules hold in every function:

- Measure x from the left end. For a continuous beam, measure in the selected span.
- Positive point and distributed forces act downward. Positive applied couples act clockwise.
- Support forces are positive upward. Shear is the sum of upward forces to the left: dM/dx = V and dV/dx = −w.
  At a point force, use the right-side shear. At the right end, do not count the support force, but count an applied end force.
- Positive bending moment sags. At an applied couple, use the right-side moment.
  `SimpleEndMoments` sets its right-end moment to mb. `CantileverEndCouple` sets it to −m.
  Reaction moments are beam bending moments at fixed supports, sagging positive.
- Positive deflection is upward. E I times its second derivative is M.
  Slope is its first derivative, in radians, positive counterclockwise.
- Extremes keep the sign of the value with the largest absolute magnitude. Ties use the smaller x.
  Both sides of applied couples count.

## Accuracy

The results of this crate were compared with independent calculations.

- 27 groups of reference cases were used. They hold 5,489 cases for `f64` and 5,374 for `f32`. In 396 cases for each type, the right answer is an error.
- The closed forms were compared with a calculation at 80 digits (mpmath).
- The largest error found is 1.135 for `f64` and 1.123 for `f32`. The unit is machine epsilon times the size of the result. These values come from the cases tested. They are not limits for all inputs.
- Exact fractions (SymPy) checked the formulas a second way.
- A coarse finite-difference calculation (NumPy) checked the beam responses.
- Rust tests check equilibrium, symmetry, superposition and Maxwell-Betti reciprocity.
- No other beam library was used for the comparison.

See the [validation report](https://github.com/ricemath/ricemath-beams/blob/main/docs/validation-report.json) for the numbers and the [specs](https://github.com/ricemath/ricemath-beams/blob/main/spec/) for each item.

## Sources

- **Methods:** Euler-Bernoulli beam theory, Macaulay singularity functions and superposition for single spans. Clapeyron's three-moment equation for continuous beams. Influence lines for moving loads.
- **Formulas:** No textbook text was read to write them. The formulas were derived for this crate and checked with exact fractions.
- **Tools for the checks:** mpmath 1.3.0, SymPy 1.14.0 and NumPy 2.3.5.
- **Details:** [PROVENANCE.md](https://github.com/ricemath/ricemath-beams/blob/main/PROVENANCE.md) has the table of sources and what was read.

The batch functions are in the Rust library only.

### influence_deflection

**In plain words:** Answers: how far does the beam bend at one chosen section when a moving weight stands at a given place? Multiply the result by the weight.

Give span, section, load position, E and I in that order. Span, E and I must be positive; positions must be inside the span. All inputs must be finite.

### influence_slope

**In plain words:** Answers: how much is the beam tilted at one chosen section when a moving weight stands at a given place? Multiply the result by the weight.

Give span, section, load position, E and I in that order. Span, E and I must be positive; positions must be inside the span. All inputs must be finite.

The [bibliography](https://github.com/ricemath/ricemath-beams/blob/main/docs/bibliography/README.md) names the source of each function.

## Numbers with an uncertainty

Plain calls keep the same signature, type, result bits and speed; there is no new argument or required dependency.
Use a measured number only when you want to carry an input standard deviation through a result.
Plain: `SimplePoint::new(4.0_f64, 2.0, 8.0)?`.
Uncertain: `SimplePoint::new_u(Measured::exact(4.0_f64), Measured::exact(2.0), Measured::new(8.0, 0.4)?)?`.
Import `ricemath_beams::uncertain::Measured`; call `reactions_u` or `at_u` and inspect each warning and unavailable field.
`Measured` is the type of the shared ricemath number crate, so the same value goes into the `_u` functions of the other ricemath libraries with no conversion. Read it with `value()` and `std_dev()`. `Measured::new` does not check the value; each `_u` function checks that the value is finite. `Measured::from_fraction` makes an input with no uncertainty from an exact fraction.
See [Numbers with an uncertainty](https://github.com/ricemath/ricemath-beams/blob/main/docs/guide/numbers-with-an-uncertainty.md) for complete examples, correlated inputs and limits.

## Release notes

Newest first. [The full CHANGELOG.md](https://github.com/ricemath/ricemath-beams/blob/main/CHANGELOG.md) has the notes for all languages.

### 0.1.1 (2026-12-08)

- A new README for users of the crate: install, example and licence.
- No change to the functions or their results.

### 0.1.0 (2026-12-07)

- First release on crates.io.
- Shared API: `f32` and `f64` through the `Float` trait, checked inputs with one `Error` type, and the types `Beam`, `ClosedFormExtremes`, `Response`, `Reactions`, `Extreme`, `Extremes`, `Load`, `Supports`, `MovingMoment`, `SpanLoad` and `SpanEnds`. The sign rules are the same in every function. The crate does not allocate, has no unsafe code and works with `no_std`.
- Simple spans, cantilevers, fixed and propped beams, and beams with one right overhang.
- `LoadedBeam` for many loads, and `search_extremes` for the largest values.
- Influence lines and moving axle trains.
- Continuous beams with the three-moment equation. The largest values of a continuous beam are not in this release.
- Results were checked against an 80-digit reference calculation and against exact rational statics.

## Help

Ask a question or report a problem on the [issues page](https://github.com/ricemath/ricemath-beams/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-beams/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-beams/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
