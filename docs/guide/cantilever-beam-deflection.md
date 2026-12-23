# Compute cantilever beam reactions and deflection

Compute cantilever beam shear (kN), bending moment (kN·m), slope (rad) and deflection (m) with closed-form Euler-Bernoulli beam theory. The left end is fixed and the right end is free; stiffness is constant.

## Compute the free-end response

This complete example uses m and kN. Run `cargo test --test doc_examples cantilever_beam_deflection_block_1 -- --nocapture`.

```rust
fn main() -> Result<(), ricemath_beams::Error> {
    use ricemath_beams::{Beam, CantileverUniform};
    let beam = CantileverUniform::new(6.0_f64, 10.0)?; // length m, w kN/m
    let (e, i) = (210.0e6, 8.0e-5); // E kN/m², I m⁴
    let reactions = beam.reactions()?;
    let response = beam.at(beam.length(), e, i)?;
    println!("Reactions (kN, kN·m): {reactions:?}");
    println!("Tip response (kN, kN·m, rad, m): {response:?}");
    assert!(response.deflection < 0.0);
    assert_eq!(beam.at(0.0, e, i)?.slope, 0.0);
    assert!(beam.at(0.0, 0.0, i).is_err());
    Ok(())
}
```

## Inputs and load choices

All inputs must be finite. Units below match the example; there is no unit conversion.

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| length | m | > 0 | `InvalidInput` |
| a (point force), x | m | 0 ≤ value ≤ length | `InvalidInput` |
| a1, a2 (partial load) | m | 0 ≤ a1 < a2 ≤ length | `InvalidInput`; ordering names a2 |
| p; w; m | kN; kN/m; kN·m | Any finite signed value | `InvalidInput` |
| e; i | kN/m²; m⁴ | > 0 | `InvalidInput` |

Use `CantileverPoint::new(length, a, p)` for a point force and `CantileverPartialUniform::new(length, a1, a2, w)` for a patch load.
`CantileverTriangular::new(length, w)` falls from w at the fixed end to zero at the free end.
`CantileverEndCouple::new(length, m)` applies a clockwise-positive couple at the free end.

## Handle errors

Use `?` to return an error, or display it and correct the named input. Constructors check arguments in order; `at` checks x, e, i. `NoValue` reports a nonfinite result: check magnitudes and units and consider f64. Include a fallback when matching the non-exhaustive `Error` enum.

## Accuracy for these functions

The [validation report](../validation-report.json) gives these `max_o_err` values: absolute error divided by `eps * scale` against the 80-digit oracle. These are fixture measurements, not relative-error guarantees. [PLAN B11–B12](../../PLAN.md#design-points) defines scales and validation routes.

| Fixture group | f64 | f32 |
|---|---|---|
| cantilever_point | 0.3620 | 0.3151 |
| cantilever_uniform | 0.3974 | 0.3457 |
| cantilever_end_couple | 0.2823 | 0.2108 |
| cantilever_partial_uniform | 0.5194 | 0.3724 |
| cantilever_triangular | 0.4617 | 0.4329 |

## Pitfalls at the fixed and free ends

Measure a and x from the fixed end, including both endpoints. Positive forces act downward; downward deflection is negative. The fixed-end reaction moment is the beam's bending moment, sagging positive. The absent B support fields are zero.
Shear at a point force is the right-side value, including a force at the free end. For `CantileverEndCouple`, bending moment is −m everywhere, including the free end.
Use consistent force units in p, w and E. Ratio-based formulas avoid explicit length cubed, length to the fourth power and E times I; they do not prevent every f32 overflow. The [plan](../../PLAN.md#not-measured-or-not-done-in-the-seed) records f32 fixture omissions near overflow or underflow.

## Related functions and guides

All these cantilever types support `ClosedFormExtremes::extremes`; `Beam::at` returns a section response. See the [API index](../../README.md#function-index), [simply supported guide](simply-supported-beam-deflection.md), [fixed and propped guide](fixed-and-propped-beam-deflection.md), and [overhang guide](overhanging-beam-deflection.md).

## Numbers with an uncertainty

Plain calls keep the same signature, type, result bits and speed.
There is no new argument and nothing more to install for a plain call.
See [Numbers with an uncertainty](numbers-with-an-uncertainty.md) for optional
measured inputs, supported functions, warnings and unavailable outputs.
