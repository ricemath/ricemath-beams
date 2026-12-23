# Combine beam loads by superposition

Add point forces, couples and linearly varying distributed loads on one beam and read shear, bending moment, slope and deflection with `LoadedBeam`. It uses linear Euler-Bernoulli theory and Macaulay singularity functions; the supports are simple-simple, fixed-free, fixed-fixed or fixed-simple.

## Compute reactions and moment for a point force plus a uniform load

This complete example uses m and kN. Run `cargo test --test doc_examples beam_load_superposition_block_1 -- --nocapture`.

```rust
fn main() -> Result<(), ricemath_beams::Error> {
    use ricemath_beams::{Beam, Load, LoadedBeam};
    // Lengths in m, forces in kN, w in kN/m.
    let loads = [
        Load::Point {
            a: 2.0_f64,
            p: 12.0,
        },
        Load::Distributed {
            a1: 0.0,
            a2: 6.0,
            w1: 2.0,
            w2: 2.0,
        },
    ];
    let beam = LoadedBeam::simple(6.0, &loads)?;
    let reactions = beam.reactions()?;
    assert!((reactions.force_a - 14.0).abs() < 1e-12);
    assert!((reactions.force_b - 10.0).abs() < 1e-12);
    let response = beam.at(2.0, 210.0e6, 8.0e-5)?;
    assert!((response.moment - 24.0).abs() < 1e-12); // kN·m, sagging
    assert!(LoadedBeam::simple(6.0, &[Load::Point { a: 7.0, p: 1.0 }]).is_err());
    Ok(())
}
```

## Inputs and load choices

All inputs must be finite. No unit conversion is built in.

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| length | m | > 0 | `InvalidInput` |
| `Point` a; p | m; kN | 0 ≤ a ≤ length; any finite p | `InvalidInput` |
| `Couple` a; m | m; kN·m | 0 ≤ a ≤ length; any finite m | `InvalidInput` |
| `Distributed` a1, a2; w1, w2 | m; kN/m | 0 ≤ a1 < a2 ≤ length; any finite w | `InvalidInput` |
| x; e; i | m; kN/m²; m⁴ | 0 ≤ x ≤ length; e, i > 0 | `InvalidInput` |

`LoadedBeam::simple(length, &loads)` uses simple supports. `LoadedBeam::new(length, supports, &loads)` takes `Supports::SimpleSimple`, `FixedFree`, `FixedFixed` or `FixedSimple`; the fixed end is at the left. An empty load slice is valid. `Distributed` is a straight line from w1 at a1 to w2 at a2.

## Handle errors

Use `?` to return errors. The constructor checks length, then each load in order. `at` checks x, e, i. `NoValue` reports a nonfinite computed result: check magnitudes and units. Include a fallback when matching the non-exhaustive `Error` enum.

## Accuracy for these functions

The [validation report](../validation-report.json) gives `max_o_err` for f64: 0.8333 (`loaded_beam`) and 0.9111 (`loaded_beam_supports`). The value is absolute error divided by `eps * scale` against the 80-digit oracle. It is a fixture measurement, not a relative-error guarantee. See [PLAN B11–B12](../../PLAN.md#design-points).

## Pitfalls with signs and positions

Positive p and w act downward; positive m is clockwise. Measure positions from the left end. Shear at a point force is the right-side value; moment at a couple is the right-side value. A downward load gives a negative deflection. Keep force, length and E in the same unit system.

## Related functions and guides

For one load on a standard beam use the [simply supported](simply-supported-beam-deflection.md), [cantilever](cantilever-beam-deflection.md) or [fixed and propped](fixed-and-propped-beam-deflection.md) guide. Find extremes of a `LoadedBeam` with [search_extremes](maximum-beam-moment-and-deflection.md). See the [API index](../../README.md#function-index) and the [guide index](index.md).

## Numbers with an uncertainty

Plain calls keep the same signature, type, result bits and speed.
There is no new argument and nothing more to install for a plain call.
See [Numbers with an uncertainty](numbers-with-an-uncertainty.md) for optional
measured inputs, supported functions, warnings and unavailable outputs.
