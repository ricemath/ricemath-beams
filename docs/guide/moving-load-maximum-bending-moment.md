# Find maximum bending moment under moving axle loads

Find the largest bending moment on a simply supported span as an axle train (truck, crane, vehicle loads) crosses it, either at one section or anywhere on the span. The functions use influence ordinates and linear beam theory.

## Compute the maximum moment for two axles

This complete example uses m and kN. Run `cargo test --test doc_examples moving_load_maximum_bending_moment_block_1 -- --nocapture`.

```rust
fn main() -> Result<(), ricemath_beams::Error> {
    use ricemath_beams::{moving_max_moment, moving_max_moment_at};
    // Span 10 m, two 10 kN axles 2 m apart.
    let anywhere = moving_max_moment(10.0_f64, &[10.0, 10.0], &[2.0])?;
    let at_mid = moving_max_moment_at(10.0_f64, 5.0, &[10.0, 10.0], &[2.0])?;
    assert!((anywhere.value - 40.5).abs() < 1e-9); // kN·m
    assert!((at_mid.value - 40.0).abs() < 1e-9);
    assert!(moving_max_moment(10.0_f64, &[10.0, 10.0], &[]).is_err());
    Ok(())
}
```

## Inputs and results

All inputs must be finite. Axle i is behind axle i−1.

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| span | m | > 0 | `InvalidInput` |
| section (`moving_max_moment_at` only) | m | 0 ≤ section ≤ span | `InvalidInput` |
| axles | kN | One value per axle, finite | `InvalidInput` |
| spacings | m | One fewer than axles, each > 0 | `InvalidInput` |

Both functions return `MovingMoment`: `value` (kN·m), `section` (m, where the moment occurs) and `front` (m, position of the first axle). Axles off the span carry no load.

## Handle errors

Use `?` to return errors. A wrong count of spacings, an empty train or a bad value gives `InvalidInput`. `NoValue` reports a nonfinite result.

## Accuracy for these functions

The [validation report](../validation-report.json) gives f64 `max_o_err` of 0.2778 for `moving_max_moment_at` and 0.2883 for `moving_max_moment`. The value is absolute error divided by `eps * scale` against the 80-digit oracle, measured on fixtures. See [PLAN B11–B12](../../PLAN.md#design-points).

## Pitfalls with train geometry

The first axle is the one that leads. `spacings[k]` is the gap between axle k and axle k+1. The result is a moment, not an envelope of shear. The span is simple; no continuous or overhanging beam is supported.

## Related functions and guides

See [influence lines](beam-influence-lines.md), the [simply supported guide](simply-supported-beam-deflection.md), the [API index](../../README.md#function-index) and the [guide index](index.md).

## Numbers with an uncertainty

Plain calls keep the same signature, type, result bits and speed.
There is no new argument and nothing more to install for a plain call.
See [Numbers with an uncertainty](numbers-with-an-uncertainty.md) for optional
measured inputs, supported functions, warnings and unavailable outputs.
