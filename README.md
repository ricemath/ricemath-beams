# ricemath-beams

<!-- factory-progress:start -->
## Factory progress

Updated: 2026-12-09 03:19:24 UTC
Development cycle: 2
Commits ahead of main: 1
Commits to the 500 close: 499

| Done | Ready | Blocked | In work |
| ---: | ---: | ---: | ---: |
| 127 | 0 | 0 | 0 |

Last 10 merged tasks:
- None recorded.

In work now:
- None.

Last cycle close: none recorded.
<!-- factory-progress:end -->

This crate calculates the shear force, bending moment, slope and deflection of beams.
It is for engineers and scientists who use Rust.
It uses closed-form Euler-Bernoulli beam theory and Macaulay singularity functions.
Continuous beams use Clapeyron's three-moment equation.
You choose the units; keep them consistent.

- `no_std` support (set `default-features = false`).
- No allocation.
- No unsafe code.
- `f32` and `f64` through one public API.
- The same bits on every platform: all math that is not exact in IEEE 754 goes through `libm`.

## Install

```sh
cargo add ricemath-beams
```

Or add this line to the `[dependencies]` section of your `Cargo.toml`:

```toml
ricemath-beams = "0.1"
```

For `no_std`, set `default-features = false` in the dependency entry.

## Example

Calculate the reactions and the midspan deflection of a simply supported beam under a uniform load:

```rust
use ricemath_beams::{Beam, ClosedFormExtremes, SimpleUniform};
// Lengths in m, forces in kN: w in kN/m, E in kN/m², I in m⁴.
let beam = SimpleUniform::new(6.0_f64, 10.0)?;
let reactions = beam.reactions()?;
assert_eq!((reactions.force_a, reactions.force_b), (30.0, 30.0));
let response = beam.at(3.0, 210.0e6, 8.0e-5)?;
assert_eq!(response.moment, 45.0); // kN·m, sagging
assert!(response.deflection < 0.0); // m, downward
let extremes = beam.extremes(210.0e6, 8.0e-5)?;
assert_eq!(extremes.moment.x, 3.0); // m from the left support
```

The example body runs in a function that returns `Result<(), ricemath_beams::Error>`.
End that function with `Ok(())`.

## What you can calculate

Each task has a guide page. See also the [guide index](docs/guide/index.md).

- [Compute simply supported beam reactions and deflection](docs/guide/simply-supported-beam-deflection.md): point, uniform, partial uniform, triangular and moment loads.
- [Compute cantilever beam reactions and deflection](docs/guide/cantilever-beam-deflection.md): point, uniform, partial uniform, triangular and free-end couple loads.
- [Compute fixed beam and propped cantilever deflection](docs/guide/fixed-and-propped-beam-deflection.md): point and uniform loads.
- [Compute overhanging beam reactions and deflection](docs/guide/overhanging-beam-deflection.md): one right overhang, with a free-end force or full uniform load.
- [Combine beam loads by superposition](docs/guide/beam-load-superposition.md): point forces, couples and linearly varying distributed loads.
- [Compute beam influence lines](docs/guide/beam-influence-lines.md): support reactions, section shear and section moment.
- [Find maximum bending moment under moving axle loads](docs/guide/moving-load-maximum-bending-moment.md): at a section or anywhere on a simple span.
- [Compute continuous beams by the three-moment equation](docs/guide/continuous-beam-three-moment-equation.md): uniform load and one point force per span.
- [Find maximum beam moment and deflection](docs/guide/maximum-beam-moment-and-deflection.md): closed forms or bounded search.

## Function index

This index follows the re-exports in [src/lib.rs](src/lib.rs).
The crate has no built-in units. `L` is length and `F` is force.
For SI, use m and N, `e` in N/m² and `i` in m⁴.
Loads `p` use F. Intensities `w` use F/L. Couples and end moments use F·L.
Each fallible entry returns `Result<…, Error>`.

| Function | Returns (units) | Main inputs (units) | Note |
|---|---|---|---|
| `influence_reaction_a` | Reaction per unit force (dimensionless) | span, load_x (L) | Simply supported span; A at the left. |
| `influence_reaction_b` | Reaction per unit force (dimensionless) | span, load_x (L) | B at the right. |
| `influence_shear` | Shear per unit force (dimensionless) | span, section, load_x (L) | Right-side value when the force is at the section. |
| `influence_moment` | Moment per unit force (L) | span, section, load_x (L) | Multiply by force F to get moment F·L. |
| `moving_max_moment_at` | `MovingMoment`: value (F·L), section/front (L) | span, section (L), axles (F), spacings (L) | Largest moment at a given section. |
| `moving_max_moment` | `MovingMoment`: value (F·L), section/front (L) | span (L), axles (F), spacings (L) | Largest moment anywhere on a simple span. |
| `continuous_span_ends` | Array of `SpanEnds`: moments (F·L), shears (F) | spans: length/a (L), w (F/L), p (F) | Clapeyron equation on simple supports; outer moments zero. |
| `continuous_at` | `Response`: shear (F), moment (F·L), slope (rad), deflection (L) | spans as above, span index (dimensionless), x (L), e (F/L²), i (L⁴) | x is local to the selected span; constant stiffness. |
| `search_extremes` | `Extremes`: moment (F·L), deflection (L), positions (L) | beam, e (F/L²), i (L⁴), couples (L) | Bounded search; give each applied couple position. |

The root also exports these beam constructors. Each one returns a checked beam. Use the methods below on it.

| Constructor | Returns | Main inputs (units) | Note |
|---|---|---|---|
| `SimplePoint::new` | `SimplePoint` | span, a (L), p (F) | Simple span; point force. |
| `SimpleUniform::new` | `SimpleUniform` | span (L), w (F/L) | Simple span; full uniform load. |
| `SimplePartialUniform::new` | `SimplePartialUniform` | span, a1, a2 (L), w (F/L) | Simple span; partial uniform load. |
| `SimpleTriangular::new` | `SimpleTriangular` | span (L), w (F/L) | Simple span; zero intensity left, w right. |
| `SimpleCouple::new` | `SimpleCouple` | span, a (L), m (F·L) | Simple span; applied clockwise couple. |
| `SimpleEndMoments::new` | `SimpleEndMoments` | span (L), ma, mb (F·L) | Given sagging-positive end bending moments. |
| `CantileverPoint::new` | `CantileverPoint` | length, a (L), p (F) | Fixed left; point force. |
| `CantileverUniform::new` | `CantileverUniform` | length (L), w (F/L) | Fixed left; full uniform load. |
| `CantileverEndCouple::new` | `CantileverEndCouple` | length (L), m (F·L) | Clockwise free-end couple; moment is −m throughout. |
| `CantileverPartialUniform::new` | `CantileverPartialUniform` | length, a1, a2 (L), w (F/L) | Uniform load between a1 and a2. |
| `CantileverTriangular::new` | `CantileverTriangular` | length (L), w (F/L) | w at the fixed end, zero at the free end. |
| `FixedPoint::new` | `FixedPoint` | span, a (L), p (F) | Both ends fixed; point force. |
| `FixedUniform::new` | `FixedUniform` | span (L), w (F/L) | Both ends fixed; full uniform load. |
| `ProppedPoint::new` | `ProppedPoint` | span, a (L), p (F) | Fixed left, simple support right. |
| `ProppedUniform::new` | `ProppedUniform` | span (L), w (F/L) | Propped cantilever; full uniform load. |
| `OverhangPoint::new` | `OverhangPoint` | span, overhang (L), p (F) | Supports at 0 and span; force at right free end. |
| `OverhangUniform::new` | `OverhangUniform` | span, overhang (L), w (F/L) | Uniform load over span plus right overhang. |
| `LoadedBeam::new` | `LoadedBeam` | length (L), supports, loads: positions (L), forces (F), couples (F·L), intensities (F/L) | Macaulay superposition; simple-simple, fixed-free, fixed-fixed or fixed-simple. |
| `LoadedBeam::simple` | `LoadedBeam` | length (L), loads as above | Simple-simple shortcut constructor; borrows the load slice. |

| Method | Returns (units) | Main inputs (units) | Note |
|---|---|---|---|
| `Beam::length` | Total length (L) | Checked beam | Includes an overhang when there is one. |
| `Beam::reactions` | `Reactions`: forces (F), moments (F·L) | Checked beam | Fields of absent supports are zero. |
| `Beam::at` | `Response`: shear (F), moment (F·L), slope (rad), deflection (L) | x (L), e (F/L²), i (L⁴) | Each beam type implements `Beam`. |
| `ClosedFormExtremes::extremes` | `Extremes`: moment (F·L), deflection (L), positions (L) | e (F/L²), i (L⁴) | Only on types that implement this trait; else use search. |

The root also exports `Float` (sealed for `f32` and `f64`), `Load`, `Supports`, `SpanLoad` and the result types above.
It also exports `Extreme` (one signed value and its position), `Error` and the version string `VERSION`.
Release 0.1 does not calculate continuous-beam extremes or do general stiffness-method analysis.

## Errors and input rules

`Error` is non-exhaustive. It implements `Display` and `core::error::Error`.
Constructors check their inputs. Evaluation checks its call arguments and finite results.

| Error | When returned |
|---|---|
| `InvalidInput { name, reason }` | Nonfinite input, nonpositive length/e/i, out-of-beam position, or partial load with a2 ≤ a1. Also empty axle/span arrays, negative axle loads, nonpositive spacings, or an invalid continuous span index. |
| `LengthMismatch { name, expected, found }` | The moving-load spacing count is not the axle count minus one. |
| `NoValue { reason }` | A calculated result is nonfinite in the chosen float type. |

Ordinary signed loads can be positive, zero or negative. They must be finite. Axle loads must be nonnegative.
Positions include both ends. Inputs are checked in argument order: `at` checks x, then e, then i.
An invalid slice element names its slice (`loads`, `spans`, `axles`, `spacings`, or `couples`).

Use a `_f32` or `_f64` input suffix to choose the float type. The same public API supports both.
The crate allocates nothing. Square roots use `libm` through `Float`.

Sign conventions follow [PLAN.md, S1–S7](PLAN.md):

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

## Accuracy and validation

The [validation report](docs/validation-report.json) records 27 fixture groups.
They have 5,489 f64 rows and 5,374 f32 rows, with 396 expected-error rows for each type.
Route O compares closed forms with mpmath at 80 digits.
The largest reported `max_o_err` is 1.135 for f64 and 1.123 for f32, in eps × scale units.
These values are measured on the fixtures; they are not global bounds.
Route S uses independent exact rational calculations in SymPy.
Route X uses coarse NumPy finite differences for beam responses.
Route P checks properties in Rust: equilibrium, symmetry, superposition and Maxwell-Betti reciprocity.
See [the specs](spec/) for the routes and tests of each item.
The report counts fixture replays and records route O errors. It does not give separate S, X or P counts.
No independent beam-package route is used.

## Other languages

### Python

The repository of this crate also contains a binding over the C library for Python (`pyrmathbeams`).
The package `python/pyrmathbeams/` calls the C library through `ctypes` (standard library only) and gives
the bits of the Rust result. The PyPI package is `pyrmathbeams` (`pip install pyrmathbeams`), a platform wheel with the C library inside.
Status: complete, not yet published. See [docs/python.md](docs/python.md).

### C

The repository of this crate also contains a binding over the crate for C: the C library `capi/`, with the bits of the Rust result.
Status: complete, not yet published. See [docs/c-api.md](docs/c-api.md).

### WebAssembly and JavaScript

The repository of this crate also contains a binding over the crate for WebAssembly and JavaScript, in f64 and f32.
Status: complete, not yet published. See [docs/wasm.md](docs/wasm.md).

### Go

The repository of this crate also contains a complete port for Go (package `beams`, standard library only, `float32` and `float64`).
Status: complete, not yet published. See [docs/go.md](docs/go.md).

### Perl

The repository of this crate also contains a binding over the C library for Perl, through FFI::Platypus.
Status: complete, not yet published. See [docs/perl.md](docs/perl.md).

### Excel (Office add-in)

The repository of this crate also contains a binding over the WebAssembly module for Excel, as an Office.js add-in.
Status: complete, not yet published. See [docs/excel.md](docs/excel.md).

### Excel (XLL add-in)

The repository of this crate also contains a binding over the C library for Excel, as an XLL for 64-bit Excel for Windows desktop.
Status: partial. See [docs/excel-xll.md](docs/excel-xll.md).

### MATLAB and Octave

The repository of this crate also contains a binding over the C library for MATLAB and Octave, through a MEX gateway.
Status: complete, not yet published. See [docs/matlab.md](docs/matlab.md).

## Citations and licence

The [specs](spec/) record textbook Euler-Bernoulli beam theory, Macaulay singularity functions and superposition.
The continuous-beam specs record Clapeyron's three-moment equation.
Both citation groups have `read: none` and `locator: missing`.
No textbook text was read for the seed. The formulas were derived for the crate and checked by route S.
[PROVENANCE.md](PROVENANCE.md) records mpmath 1.3.0, SymPy 1.14.0 and NumPy 2.3.5 as oracle tools.
It permits their documentation, but it does not give them a citation read state.

Licence: `MIT OR Apache-2.0`, as declared in [Cargo.toml](Cargo.toml).

Development cycle 2 (dev-002) starts from the dev-001 close-out (4d61305a7b58).
