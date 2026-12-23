# Compute overhanging beam reactions and deflection

Compute overhanging beam shear (kN), bending moment (kN·m), slope (rad) and deflection (m) with closed-form Euler-Bernoulli beam theory. These types have simple supports at 0 and span, one right overhang, and constant stiffness.

## Compute a free-end point-load response

This complete example uses m and kN. Run `cargo test --test doc_examples overhanging_beam_deflection_block_1 -- --nocapture`.

```rust
fn main() -> Result<(), ricemath_beams::Error> {
    use ricemath_beams::{Beam, OverhangPoint};
    let beam = OverhangPoint::new(6.0_f64, 2.0, 3.0)?; // span m, overhang m, p kN
    let (e, i) = (210.0e6, 8.0e-5); // E kN/m², I m⁴
    let reactions = beam.reactions()?;
    let response = beam.at(beam.length(), e, i)?;
    println!("Reactions (kN, kN·m): {reactions:?}");
    println!("Tip response (kN, kN·m, rad, m): {response:?}");
    assert!(reactions.force_a < 0.0); // downward reaction
    assert!(response.deflection < 0.0);
    assert_eq!(beam.at(6.0, e, i)?.deflection, 0.0);
    assert!(OverhangPoint::new(6.0_f64, 0.0, 3.0).is_err());
    Ok(())
}
```

## Inputs and load choices

All inputs must be finite. Units below match the example; no conversion is built in.

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| span; overhang | m | Each > 0 | `InvalidInput` |
| x | m | 0 ≤ x ≤ span + overhang | `InvalidInput` |
| p; w | kN; kN/m | Any finite signed value | `InvalidInput` |
| e; i | kN/m²; m⁴ | > 0 | `InvalidInput` |

`OverhangPoint::new(span, overhang, p)` puts p at the free end. `OverhangUniform::new(span, overhang, w)` applies w over the entire beam, including the supported span and the overhang. `Beam::length` includes both lengths.

## Handle errors

Use `?` to return errors, or display them and correct the named input. Constructors check span, overhang, then load; `at` checks x, e, i. `NoValue` reports a nonfinite computed result: check magnitudes and units and consider f64. Also keep span + overhang representable in the chosen type. Include a fallback when matching the non-exhaustive `Error` enum.

## Accuracy for these functions

The [validation report](../validation-report.json) gives these `max_o_err` values: absolute error divided by `eps * scale` against the 80-digit oracle. These are fixture measurements, not a relative-error guarantee. See [PLAN B11–B12](../../PLAN.md#design-points) for scales and validation routes.

| Fixture group | f64 | f32 |
|---|---|---|
| overhang_point | 0.3333 | 0.3408 |
| overhang_uniform | 1.135 | 0.6485 |

## Pitfalls at supports and the free end

Measure x from the left support, including points beyond the right support. A negative `force_a` means a downward reaction. Reaction moment fields are zero at these simple supports; beam bending moment at the right support can be nonzero. Positive deflection is upward.
Shear at a point force uses the right-side value, including a force at the free end. The right support is inside this beam, so its force contributes to shear there.
Do not mix force units between loads and E. Ratio-based formulas avoid explicit span cubed, span to the fourth power and E times I, but do not prevent every f32 overflow. The [plan](../../PLAN.md#not-measured-or-not-done-in-the-seed) records f32 fixture omissions near overflow or underflow. Zero overhang is invalid; use a simply supported type instead.

## Related functions and guides

`OverhangPoint` supports `ClosedFormExtremes::extremes`; `OverhangUniform` uses `search_extremes(beam, e, i, &[])`. See the [API index](../../README.md#function-index), [simply supported guide](simply-supported-beam-deflection.md), [cantilever guide](cantilever-beam-deflection.md), and [fixed and propped guide](fixed-and-propped-beam-deflection.md).

## Numbers with an uncertainty

Plain calls keep the same signature, type, result bits and speed.
There is no new argument and nothing more to install for a plain call.
See [Numbers with an uncertainty](numbers-with-an-uncertainty.md) for optional
measured inputs, supported functions, warnings and unavailable outputs.
