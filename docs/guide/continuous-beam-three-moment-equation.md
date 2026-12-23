# Compute continuous beams by the three-moment equation

Compute support moments, end shears and the response of a continuous beam (multi-span beam on simple supports) with Clapeyron's three-moment equation. Each span has a uniform load and one point force; stiffness is constant.

## Compute support moments for two equal spans

This complete example uses m and kN. Run `cargo test --test doc_examples continuous_beam_three_moment_equation_block_1 -- --nocapture`.

```rust
fn main() -> Result<(), ricemath_beams::Error> {
    use ricemath_beams::{SpanLoad, continuous_at, continuous_span_ends};
    // Two 4 m spans, w = 3 kN/m, no point force.
    let spans = [SpanLoad {
        length: 4.0_f64,
        w: 3.0,
        p: 0.0,
        a: 0.0,
    }; 2];
    let ends = continuous_span_ends(&spans)?;
    assert!((ends[0].moment_right + 6.0).abs() < 1e-12); // kN·m, hogging
    assert!((ends[0].shear_left - 4.5).abs() < 1e-12); // kN
    let at = continuous_at(&spans, 0, 4.0, 210.0e6, 8.0e-5)?;
    assert!((at.moment + 6.0).abs() < 1e-12);
    assert!(continuous_at(&spans, 2, 1.0, 210.0e6, 8.0e-5).is_err());
    Ok(())
}
```

## Inputs and results

All inputs must be finite. The outer supports are simple, so the outer moments are zero.

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| `SpanLoad.length` | m | > 0 | `InvalidInput` |
| `w` | kN/m | Any finite value, full span | `InvalidInput` |
| `p`; `a` | kN; m | Any finite p; 0 ≤ a ≤ length, local to the span | `InvalidInput` |
| span index | none | Less than the span count | `InvalidInput` |
| x | m | 0 ≤ x ≤ length of that span, local | `InvalidInput` |
| e; i | kN/m²; m⁴ | > 0, constant on all spans | `InvalidInput` |

`continuous_span_ends` returns one `SpanEnds` per span: `moment_left`, `moment_right`, `shear_left`, `shear_right`. `continuous_at` returns a `Response`.

## Handle errors

Use `?` to return errors. A zero span count, a bad length or a bad position gives `InvalidInput`. `NoValue` reports a nonfinite result; use `f64`, because `f32` can overflow when it forms length cubed.

## Accuracy for these functions

The [validation report](../validation-report.json) gives f64 `max_o_err` of 0.2638 for `continuous_span_ends` and 0.4493 for `continuous_at`. The value is absolute error divided by `eps * scale` against the 80-digit oracle, measured on fixtures. See [PLAN B11–B12](../../PLAN.md#design-points).

## Pitfalls with local positions

`a` and `x` are local to one span, not measured from the first support. Hogging moments at interior supports are negative. Spans are in an array of fixed size. Settling supports and varying stiffness are not supported.

## Related functions and guides

For one span with known end moments use `SimpleEndMoments`. See [load superposition](beam-load-superposition.md), the [simply supported guide](simply-supported-beam-deflection.md), the [API index](../../README.md#function-index) and the [guide index](index.md).

## Numbers with an uncertainty

Plain calls keep the same signature, type, result bits and speed.
There is no new argument and nothing more to install for a plain call.
See [Numbers with an uncertainty](numbers-with-an-uncertainty.md) for optional
measured inputs, supported functions, warnings and unavailable outputs.
