# Changelog

## Unreleased

- Repository seeded from the ricemath-finite-math seed (gate, rules, licences).
- Shared API: the sealed `Float` trait (f32, f64, libm), `Error`, the input checks, the result types
  (`Response`, `Reactions`, `Extremes`), the traits `Beam` and `ClosedFormExtremes`, the load and support types
  of the superposition engine, the singularity function helper, the sign rules.
- `SimplePoint` and `SimpleUniform` (a simply supported span with a point force, and with a full uniform load):
  reactions, shear, moment, slope and deflection at a position, and the extreme values, with the replay of
  every fixture row (f64 and f32) and the property tests.
- Stub modules and specs for the other 26 items; fixtures for all of them with an mpmath oracle, an exact
  rational route and a coarse numpy check; fixture and spec checks in the gate.
