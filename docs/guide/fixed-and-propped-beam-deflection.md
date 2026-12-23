# Compute fixed beam and propped cantilever deflection

Compute fixed-fixed beam or propped cantilever shear (kN), bending moment (kN·m), slope (rad) and deflection (m) with closed-form Euler-Bernoulli beam theory. Stiffness is constant; the propped case is fixed at the left and simply supported at the right.

## Compute and compare midspan responses

This complete example uses m and kN. Run `cargo test --test doc_examples fixed_and_propped_beam_deflection_block_1 -- --nocapture`.

```rust
fn main() -> Result<(), ricemath_beams::Error> {
    use ricemath_beams::{Beam, FixedUniform, ProppedUniform};
    let fixed = FixedUniform::new(6.0_f64, 10.0)?; // span m, w kN/m
    let propped = ProppedUniform::new(6.0_f64, 10.0)?;
    let (e, i) = (210.0e6, 8.0e-5); // E kN/m², I m⁴
    println!("Fixed reactions (kN, kN·m): {:?}", fixed.reactions()?);
    println!("Propped reactions (kN, kN·m): {:?}", propped.reactions()?);
    println!(
        "Fixed at 3 m (kN, kN·m, rad, m): {:?}",
        fixed.at(3.0, e, i)?
    );
    println!(
        "Propped at 3 m (kN, kN·m, rad, m): {:?}",
        propped.at(3.0, e, i)?
    );
    assert!(fixed.at(3.0, e, i)?.deflection < 0.0);
    assert!(propped.at(3.0, e, i)?.deflection < 0.0);
    assert_eq!(fixed.at(0.0, e, i)?.slope, 0.0);
    assert_eq!(propped.at(propped.length(), e, i)?.deflection, 0.0);
    assert!(FixedUniform::new(0.0_f64, 10.0).is_err());
    Ok(())
}
```

## Inputs and support choices

All inputs must be finite. Units below match the example; the caller chooses a consistent unit system.

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| span | m | > 0 | `InvalidInput` |
| a (point force), x | m | 0 ≤ value ≤ span | `InvalidInput` |
| p; w | kN; kN/m | Any finite signed value | `InvalidInput` |
| e; i | kN/m²; m⁴ | > 0 | `InvalidInput` |

For a point force, use `FixedPoint::new(span, a, p)` or `ProppedPoint::new(span, a, p)`. Uniform types load the whole span. Both fixed ends restrain slope and deflection; the right prop restrains deflection only.

## Handle errors

Propagate `Error` with `?`, or display it and correct the named input. Constructors check arguments in order; `at` checks x, e, i. `NoValue` reports a nonfinite computed field: check magnitudes and unit consistency, then consider f64. `Error` is non-exhaustive, so matches need a fallback.

## Accuracy for these functions

The [validation report](../validation-report.json) gives these `max_o_err` values: absolute error divided by `eps * scale` against the 80-digit oracle. These describe tested fixtures, not a relative-error guarantee. [PLAN B11–B12](../../PLAN.md#design-points) defines scales and validation routes.

| Fixture group | f64 | f32 |
|---|---|---|
| fixed_point | 0.7111 | 0.4530 |
| fixed_uniform | 0.7731 | 1.123 |
| propped_point | 0.4914 | 0.5373 |
| propped_uniform | 0.4968 | 0.7665 |

## Pitfalls with support moments and limits

Reaction moments are the beam's bending moments at fixed supports, sagging positive. The right prop has zero moment. Positive forces act downward; deflection is positive upward. At a point force, shear is the right-side value; right-end shear excludes the support force.
Do not mix N-based E with kN-based loads. Ratio-based formulas avoid forming span cubed, span to the fourth power, or E times I, but f32 may still overflow. The [plan](../../PLAN.md#not-measured-or-not-done-in-the-seed) records f32 fixture omissions near overflow or underflow.

## Related functions and guides

Use `ClosedFormExtremes::extremes` for fixed point, fixed uniform and propped uniform cases; use `search_extremes(beam, e, i, &[])` for a propped point force. See the [API index](../../README.md#function-index), [simply supported guide](simply-supported-beam-deflection.md), [cantilever guide](cantilever-beam-deflection.md), and [overhang guide](overhanging-beam-deflection.md).

## Numbers with an uncertainty

Plain calls keep the same signature, type, result bits and speed.
There is no new argument and nothing more to install for a plain call.
See [Numbers with an uncertainty](numbers-with-an-uncertainty.md) for optional
measured inputs, supported functions, warnings and unavailable outputs.
