# Compute beam influence lines

Compute influence line ordinates for the support reactions, the shear at a section and the bending moment at a section of a simply supported span. Each ordinate is the effect of one unit force at `load_x`.

## Compute the influence ordinates for a unit force

This complete example uses m. Run `cargo test --test doc_examples beam_influence_lines_block_1 -- --nocapture`.

```rust
fn main() -> Result<(), ricemath_beams::Error> {
    use ricemath_beams::{
        influence_moment, influence_reaction_a, influence_reaction_b, influence_shear,
    };
    // Span 10 m, section at 4 m, unit force at 6 m.
    let ra = influence_reaction_a(10.0_f64, 6.0)?;
    let rb = influence_reaction_b(10.0_f64, 6.0)?;
    let v = influence_shear(10.0_f64, 4.0, 6.0)?;
    let m = influence_moment(10.0_f64, 4.0, 6.0)?; // metres per unit force
    assert!((ra - 0.4).abs() < 1e-12 && (rb - 0.6).abs() < 1e-12);
    assert!((v - 0.4).abs() < 1e-12);
    assert!((m - 1.6).abs() < 1e-12);
    assert!(influence_moment(10.0_f64, 4.0, 11.0).is_err());
    Ok(())
}
```

## Inputs and results

All inputs must be finite. The span A is at 0 and B is at the span.

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| span | m | > 0 | `InvalidInput` |
| section | m | 0 ≤ section ≤ span | `InvalidInput` |
| load_x | m | 0 ≤ load_x ≤ span | `InvalidInput` |

The reactions and the shear are dimensionless. The moment has the unit of length per unit force: multiply by a force F to get F·L. To get an influence line, call the function for many `load_x` values.

## Handle errors

Use `?` to return errors. Each function checks span, then section where it has one, then load_x. `NoValue` reports a nonfinite result.

## Accuracy for these functions

The [validation report](../validation-report.json) gives f64 `max_o_err` of 0 for `influence_reaction_a`, `influence_reaction_b` and `influence_shear`, and 0.3378 for `influence_moment`. The value is absolute error divided by `eps * scale` against the 80-digit oracle, measured on fixtures. See [PLAN B11–B12](../../PLAN.md#design-points).

## Pitfalls at the section

When the force is at the section, the shear ordinate is the right-side value (sign rule S4). Shear is positive when the upward forces on the left of the section exceed the downward ones. Moment is positive when sagging.

## Related functions and guides

For moving axle trains see [maximum moment under moving loads](moving-load-maximum-bending-moment.md), which uses `influence_moment`. For one fixed force see the [simply supported guide](simply-supported-beam-deflection.md). See the [API index](../../README.md#function-index) and the [guide index](index.md).

## Numbers with an uncertainty

Plain calls keep the same signature, type, result bits and speed.
There is no new argument and nothing more to install for a plain call.
See [Numbers with an uncertainty](numbers-with-an-uncertainty.md) for optional
measured inputs, supported functions, warnings and unavailable outputs.
