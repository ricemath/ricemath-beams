# ricemath-beams

Closed-form beam analysis in Rust for `f32` and `f64`: shear force, bending moment, slope and deflection of
Euler-Bernoulli beams with a constant stiffness `E I`, for standard supports and loads; a superposition engine
for a list of loads; influence lines; moving loads; continuous beams by the three-moment equation. `no_std`,
no allocation, no unsafe code, results bit-identical on every platform (the square root through `libm`).

The crate has no units. Give lengths, forces, `e` (the modulus of elasticity) and `i` (the second moment of
area) in one consistent unit system.

## Sign rules

The rules are the same in every function (`PLAN.md`, S1 to S7).

- `x` is measured from the left end of the beam.
- A positive force and a positive distributed load act downward. A positive couple acts clockwise.
- A support force is positive upward.
- The shear force `V` is the sum of the upward forces on the left of the section, so `dM/dx = V`. At a point
  force, `V` is the value on the right side. At the right end of the beam, `V` is the value just left of the
  support.
- A positive bending moment `M` is a sagging moment (tension at the bottom). At a couple, `M` is the value on
  the right side. The moment of a fixed support in `Reactions` is the bending moment of the beam at that
  support, so a downward load gives a negative value.
- A positive deflection is upward: a downward load on a simple span gives a negative deflection. The slope is
  the derivative of the deflection (radians, positive counterclockwise).
- An extreme value is the value with the largest absolute value. It keeps its sign. A tie gives the smaller
  `x`.

## Example

```rust
use ricemath_beams::{Beam, ClosedFormExtremes, Load, LoadedBeam, SimplePoint, Supports};

// A span of 4 with a force of 10 at x = 1; E I = 1.
let beam = SimplePoint::new(4.0_f64, 1.0, 10.0).unwrap();
let r = beam.reactions().unwrap();
assert_eq!((r.force_a, r.force_b), (7.5, 2.5));
let at = beam.at(1.0, 1.0, 1.0).unwrap();
assert_eq!((at.shear, at.moment), (-2.5, 7.5)); // the shear on the right side of the force
let ext = beam.extremes(1.0, 1.0).unwrap();
assert_eq!((ext.moment.value, ext.moment.x), (7.5, 1.0));
assert!(ext.deflection.value < 0.0); // downward

// The same load through the superposition engine.
let loads = [Load::Point { a: 1.0, p: 10.0 }];
let loaded = LoadedBeam::new(4.0_f64, Supports::SimpleSimple, &loads).unwrap();
assert_eq!(loaded.reactions().unwrap(), r);
assert_eq!(loaded.at(1.0, 1.0, 1.0).unwrap().moment, at.moment);
```

## Status: release 0.1 ready for the owner

All release 0.1 items are implemented and validated. Nothing is on crates.io yet; version 0.1.0 keeps
`publish = false`. The owner performs the first publish using [the release checklist](docs/release-checklist-0.1.md).

Every item is checked against its closed form at 80 digits (mpmath), against an independent calculation that
does not use the closed form (exact piecewise integration of the load with rational numbers), by a coarse
finite-difference check, and by properties (equilibrium, `dM/dx = V`, symmetry, linear superposition,
Maxwell-Betti). No other beam library was read or run, so there is no independent package route.

## Items

The 17 beam types, `LoadedBeam` and nine public functions are listed below. Load cases and extreme-value
methods follow `spec/`. Errors are the largest measured route O errors in units of `eps * scale`, from
[the validation report](docs/validation-report.json), field `max_o_err`; they are measured fixture results,
not error bounds. `LoadedBeam` takes the maximum of `loaded_beam` and `loaded_beam_supports`.
`search_extremes` takes the maximum of all non-null `search_max_o_err` fields. Search requires the caller
to supply the positions of applied couples. Continuous-beam extremes are outside release 0.1.

| Item | Module | Load case | Extremes | f64 route O | f32 route O |
|---|---|---|---|---|---|
| `SimplePoint` | `simple` | Simple span; point force at a | closed form | 4.156e-01 | 3.910e-01 |
| `SimpleUniform` | `simple` | Simple span; full uniform load | closed form | 3.116e-01 | 3.457e-01 |
| `SimplePartialUniform` | `simple_distributed` | Simple span; uniform load from a1 to a2 | search | 4.272e-01 | 4.252e-01 |
| `SimpleTriangular` | `simple_distributed` | Simple span; triangular load, zero left, w right | closed form | 3.796e-01 | 2.872e-01 |
| `SimpleCouple` | `simple_moments` | Simple span; clockwise couple at a | search | 4.562e-01 | 3.764e-01 |
| `SimpleEndMoments` | `simple_moments` | Simple span; prescribed end bending moments | search | 5.728e-01 | 5.394e-01 |
| `CantileverPoint` | `cantilever` | Cantilever; point force at a | closed form | 3.620e-01 | 3.151e-01 |
| `CantileverUniform` | `cantilever` | Cantilever; full uniform load | closed form | 3.974e-01 | 3.457e-01 |
| `CantileverEndCouple` | `cantilever_couple` | Cantilever; clockwise couple at free end | closed form | 2.823e-01 | 2.108e-01 |
| `CantileverPartialUniform` | `cantilever_distributed` | Cantilever; uniform load from a1 to a2 | closed form | 5.194e-01 | 3.724e-01 |
| `CantileverTriangular` | `cantilever_distributed` | Cantilever; triangular load, w fixed, zero free | closed form | 4.617e-01 | 4.329e-01 |
| `FixedPoint` | `fixed` | Fixed at both ends; point force at a | closed form | 7.111e-01 | 4.530e-01 |
| `FixedUniform` | `fixed` | Fixed at both ends; full uniform load | closed form | 7.731e-01 | 1.123e+00 |
| `ProppedPoint` | `propped` | Fixed left, simple right; point force at a | search | 4.914e-01 | 5.373e-01 |
| `ProppedUniform` | `propped` | Fixed left, simple right; full uniform load | closed form | 4.968e-01 | 7.665e-01 |
| `OverhangPoint` | `overhang` | Right overhang; point force at free end | closed form | 3.333e-01 | 3.408e-01 |
| `OverhangUniform` | `overhang` | Right overhang; uniform load on full length | search | 1.135e+00 | 6.485e-01 |
| `LoadedBeam` | `superposition` | Caller slice of point, couple and linear distributed loads; four support pairs | search | 9.111e-01 | 8.290e-01 |
| `influence_reaction_a` | `influence` | Simple span; left reaction for moving unit force | none | 0.000e+00 | 1.875e-01 |
| `influence_reaction_b` | `influence` | Simple span; right reaction for moving unit force | none | 0.000e+00 | 8.333e-02 |
| `influence_shear` | `influence` | Simple span; section shear for moving unit force | none | 0.000e+00 | 1.875e-01 |
| `influence_moment` | `influence` | Simple span; section moment for moving unit force | none | 3.378e-01 | 1.280e-01 |
| `search_extremes` | `search` | Any beam; largest absolute moment and deflection | search | 9.167e-01 | 5.009e-01 |
| `moving_max_moment_at` | `moving` | Simple span; axle train, largest moment at section | none | 2.778e-01 | 1.620e-01 |
| `moving_max_moment` | `moving` | Simple span; axle train, absolute largest span moment | none | 2.883e-01 | 2.976e-01 |
| `continuous_span_ends` | `continuous` | N simple spans; uniform load and point force per span, end actions | none | 2.638e-01 | 2.382e-01 |
| `continuous_at` | `continuous` | Same continuous beam; response within selected span | none | 4.493e-01 | 2.593e-01 |

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
