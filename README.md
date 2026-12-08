# ricemath-beams

Compute beam shear force, bending moment, slope and deflection in Rust for engineers and scientists using closed-form Euler-Bernoulli beam theory, Macaulay singularity functions and Clapeyron's three-moment equation, with consistent caller-chosen units.

## What you can compute

Each task has a guide page; see also the [guide index](docs/guide/index.md).
The APIs listed in the function index are implemented.

- [Compute simply supported beam reactions and deflection](docs/guide/simply-supported-beam-deflection.md): point, uniform, partial uniform, triangular and moment loads.
- [Compute cantilever beam reactions and deflection](docs/guide/cantilever-beam-deflection.md): point, uniform, partial uniform, triangular and free-end couple loads.
- [Compute fixed beam and propped cantilever deflection](docs/guide/fixed-and-propped-beam-deflection.md): point and uniform loads.
- [Compute overhanging beam reactions and deflection](docs/guide/overhanging-beam-deflection.md): one right overhang, with a free-end force or full uniform load.
- [Combine beam loads by superposition](docs/guide/beam-load-superposition.md): point forces, couples and linearly varying distributed loads.
- [Compute beam influence lines](docs/guide/beam-influence-lines.md): support reactions, section shear and section moment.
- [Find maximum bending moment under moving axle loads](docs/guide/moving-load-maximum-bending-moment.md): at a section or anywhere on a simple span.
- [Compute continuous beams by the three-moment equation](docs/guide/continuous-beam-three-moment-equation.md): uniform load and one point force per span.
- [Find maximum beam moment and deflection](docs/guide/maximum-beam-moment-and-deflection.md): closed forms or bounded search.

## Install

Version 0.1.0 is prepared for the owner's first publication; it is not yet on crates.io.
After publication, add this dependency to your `Cargo.toml`:

```toml
[dependencies]
ricemath-beams = "0.1.0"
```

Before publication, use a local checkout with `ricemath-beams = { path = "../ricemath-beams-rust" }`.
Compute reactions and midspan deflection for a simply supported beam under a uniform load:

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

The example body runs inside a function returning `Result<(), ricemath_beams::Error>`;
finish that function with `Ok(())`. Its executable copy is in [tests/doc_examples.rs](tests/doc_examples.rs).

## Function index

This index follows the re-exports in [src/lib.rs](src/lib.rs).
The crate has no built-in units. Here `L` means length and `F` means force: for SI use m and N,
`e` in N/m² and `i` in m⁴. Loads `p` use F, intensities `w` use F/L, and couples or end moments use F·L.
Every fallible entry returns `Result<…, Error>`.

| Function | Returns (units) | Main inputs (units) | Note |
|---|---|---|---|
| `influence_reaction_a` | Reaction per unit force (dimensionless) | span, load_x (L) | Simply supported span; A at the left. |
| `influence_reaction_b` | Reaction per unit force (dimensionless) | span, load_x (L) | B at the right. |
| `influence_shear` | Shear per unit force (dimensionless) | span, section, load_x (L) | Right-side value when the force is at the section. |
| `influence_moment` | Moment per unit force (L) | span, section, load_x (L) | Multiply by force F to obtain moment F·L. |
| `moving_max_moment_at` | `MovingMoment`: value (F·L), section/front (L) | span, section (L), axles (F), spacings (L) | Largest moment at a given section. |
| `moving_max_moment` | `MovingMoment`: value (F·L), section/front (L) | span (L), axles (F), spacings (L) | Largest moment anywhere on a simple span. |
| `continuous_span_ends` | Array of `SpanEnds`: moments (F·L), shears (F) | spans: length/a (L), w (F/L), p (F) | Clapeyron equation on simple supports; outer moments zero. |
| `continuous_at` | `Response`: shear (F), moment (F·L), slope (rad), deflection (L) | spans as above, span index (dimensionless), x (L), e (F/L²), i (L⁴) | x is local to the selected span; constant stiffness. |
| `search_extremes` | `Extremes`: moment (F·L), deflection (L), positions (L) | beam, e (F/L²), i (L⁴), couples (L) | Bounded search; supply every applied couple position. |

The root also exports these beam constructors. Each returns a checked beam, evaluated with the methods below.

| Constructor | Returns | Main inputs (units) | Note |
|---|---|---|---|
| `SimplePoint::new` | `SimplePoint` | span, a (L), p (F) | Simple span; point force. |
| `SimpleUniform::new` | `SimpleUniform` | span (L), w (F/L) | Simple span; full uniform load. |
| `SimplePartialUniform::new` | `SimplePartialUniform` | span, a1, a2 (L), w (F/L) | Simple span; partial uniform load. |
| `SimpleTriangular::new` | `SimpleTriangular` | span (L), w (F/L) | Simple span; zero intensity left, w right. |
| `SimpleCouple::new` | `SimpleCouple` | span, a (L), m (F·L) | Simple span; applied clockwise couple. |
| `SimpleEndMoments::new` | `SimpleEndMoments` | span (L), ma, mb (F·L) | Prescribed sagging-positive end bending moments. |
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
| `LoadedBeam::simple` | `LoadedBeam` | length (L), loads as above | Simple-simple convenience constructor; borrows the load slice. |

| Method | Returns (units) | Main inputs (units) | Note |
|---|---|---|---|
| `Beam::length` | Total length (L) | Checked beam | Includes an overhang when present. |
| `Beam::reactions` | `Reactions`: forces (F), moments (F·L) | Checked beam | Absent support fields are zero. |
| `Beam::at` | `Response`: shear (F), moment (F·L), slope (rad), deflection (L) | x (L), e (F/L²), i (L⁴) | Every beam type implements `Beam`. |
| `ClosedFormExtremes::extremes` | `Extremes`: moment (F·L), deflection (L), positions (L) | e (F/L²), i (L⁴) | Available where the type implements this trait; otherwise use search. |

The root exports `Float` (sealed for `f32` and `f64`), `Load`, `Supports`, `SpanLoad`, the result types
listed above, `Extreme` (one signed value and its position), `Error` and the version string `VERSION`.
Continuous-beam extremes and general stiffness-method analysis are outside release 0.1.

## Errors and input rules

`Error` is non-exhaustive and implements `Display` and `core::error::Error`.
Constructors check inputs; evaluation checks its call arguments and finite results.

| Error | When returned |
|---|---|
| `InvalidInput { name, reason }` | Nonfinite input, nonpositive length/e/i, out-of-beam position, or partial load with a2 ≤ a1. Also empty axle/span arrays, negative axle loads, nonpositive spacings, or an invalid continuous span index. |
| `LengthMismatch { name, expected, found }` | Moving-load spacing count differs from axle count minus one. |
| `NoValue { reason }` | A computed result is nonfinite in the chosen float type. |

Ordinary signed loads may be positive, zero or negative, but must be finite. Axle loads must be nonnegative.
Positions include both ends. Inputs are checked in argument order; `at` checks x, e, then i.
An invalid slice element names its slice (`loads`, `spans`, `axles`, `spacings`, or `couples`).

Use a `_f32` or `_f64` input suffix to choose the float type. The same public API supports both.
For `no_std`, set `default-features = false` in the dependency entry. The crate allocates nothing;
square roots use `libm` through `Float`.

Sign conventions follow [PLAN.md, S1–S7](PLAN.md):

- Measure x from the left end; for a continuous beam, measure within its selected span.
- Positive point and distributed forces act downward; positive applied couples act clockwise.
- Support forces are positive upward. Shear sums upward forces to the left: dM/dx = V and dV/dx = −w.
  At a point force, use the right-side shear. At the right end, exclude the support force but count any applied end force.
- Positive bending moment sags. At an applied couple, use the right-side moment.
  `SimpleEndMoments` sets its right-end moment to mb; `CantileverEndCouple` sets it to −m.
  Reaction moments are beam bending moments at fixed supports, sagging positive.
- Positive deflection is upward; E I times its second derivative equals M.
  Slope is its first derivative, in radians, positive counterclockwise.
- Extremes keep the sign of the value with largest absolute magnitude; ties use the smaller x.
  Both sides of applied couples count.

## Accuracy and validation

The [validation report](docs/validation-report.json) records 27 fixture groups: 5,489 f64 rows and 5,374 f32 rows, including 396 expected-error rows per type.
Route O compares closed forms with mpmath at 80 digits; the largest reported `max_o_err` is 1.135 for f64 and 1.123 for f32, in eps × scale units, measured on these fixtures rather than global bounds.
Route S uses independent exact rational calculations in SymPy; route X uses coarse NumPy finite differences for beam responses.
Route P checks properties in Rust, including equilibrium, symmetry, superposition and Maxwell-Betti reciprocity; see [the specs](spec/) for each item's routes and tests.
The report counts fixture replays and records route O errors; it does not give separate S, X or P counts. No independent beam-package route is used.

## Other languages

- [Excel add-in](docs/excel.md)
- [Excel XLL](docs/excel-xll.md)
- [C library](capi/): C header in [capi/include/ricemath_beams.h](capi/include/ricemath_beams.h).
- [WebAssembly and JavaScript](docs/wasm.md): bindings in [wasm/](wasm/).
- Perl binding through FFI::Platypus: [docs/perl.md](docs/perl.md).
- MATLAB/Octave functions through a MEX gateway: [docs/matlab.md](docs/matlab.md).

## Citations

The [specs](spec/) record textbook Euler-Bernoulli beam theory, Macaulay singularity functions and
superposition; continuous-beam specs record Clapeyron's three-moment equation.
Both citation groups have `read: none` and `locator: missing`: no textbook text was read for the seed;
the formulas were derived for the crate and checked by route S.
[PROVENANCE.md](PROVENANCE.md) records mpmath 1.3.0, SymPy 1.14.0 and NumPy 2.3.5 as oracle tools;
it permits their documentation but does not assign them a citation read state.

## C library

The C library `capi/` gives every public item to C with the bits of the Rust result. It uses `unsafe` only at
the C boundary; the Rust crate has no unsafe code. It is not published.
How to build, link and call it: [docs/c-api.md](docs/c-api.md).

A pure Go port of every function is in `go/` (package `beams`, standard library only, `float32` and `float64`); see [docs/go.md](docs/go.md).

## JavaScript and WebAssembly

The WebAssembly module and JavaScript wrapper expose the beam APIs in f64 and f32.
See [docs/wasm.md](docs/wasm.md) for build commands and a Node example.
The JavaScript wrapper is private and not published.

## Python

The package `python/pyrmathbeams/` calls the C library through `ctypes` (standard library only) and gives
the bits of the Rust result. The PyPI package is `pyrmathbeams` (`pip install pyrmathbeams`), a platform wheel with the C library inside.
Setup, API and a checked example: [docs/python.md](docs/python.md).

## Licence

Licence: `MIT OR Apache-2.0`, as declared in [Cargo.toml](Cargo.toml).
