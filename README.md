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
use ricemath_beams::{Beam, ClosedFormExtremes, SimplePoint};

// A span of 4 with a force of 10 at x = 1; E I = 1.
let beam = SimplePoint::new(4.0_f64, 1.0, 10.0).unwrap();
let r = beam.reactions().unwrap();
assert_eq!((r.force_a, r.force_b), (7.5, 2.5));
let at = beam.at(1.0, 1.0, 1.0).unwrap();
assert_eq!((at.shear, at.moment), (-2.5, 7.5)); // the shear on the right side of the force
let ext = beam.extremes(1.0, 1.0).unwrap();
assert_eq!((ext.moment.value, ext.moment.x), (7.5, 1.0));
assert!(ext.deflection.value < 0.0); // downward
```

## Status: started, nothing published

The repository is seeded: the shared API, `SimplePoint` and `SimpleUniform`, the fixtures of every planned
item and the gate. The SkyBuild factory writes the other items row by row (`PLAN.md`). Nothing is on
crates.io; the crate has `publish = false`.

Every item is checked against its closed form at 80 digits (mpmath), against an independent calculation that
does not use the closed form (exact piecewise integration of the load with rational numbers), by a coarse
finite-difference check, and by properties (equilibrium, `dM/dx = V`, symmetry, linear superposition,
Maxwell-Betti). No other beam library was read or run, so there is no independent package route.

## Items

The release row fills this table (item, load case, measured agreement).

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
