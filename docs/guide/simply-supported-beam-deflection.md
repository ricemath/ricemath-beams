# Compute simply supported beam reactions and deflection

Compute simply supported beam shear (kN), bending moment (kN·m), slope (rad) and deflection (m) with closed-form Euler-Bernoulli beam theory. Supports are at the two ends; stiffness is constant.

## Compute a uniform-load response

This complete example uses m and kN. Run its test with `cargo test --test doc_examples simply_supported_beam_deflection_block_1 -- --nocapture`.

```rust
fn main() -> Result<(), ricemath_beams::Error> {
    use ricemath_beams::{Beam, SimpleUniform};
    let beam = SimpleUniform::new(6.0_f64, 10.0)?; // span m, w kN/m
    let (e, i) = (210.0e6, 8.0e-5); // E kN/m², I m⁴
    let reactions = beam.reactions()?;
    let response = beam.at(3.0, e, i)?; // x m from left support
    println!("Reactions (kN, kN·m): {reactions:?}");
    println!("Response (kN, kN·m, rad, m): {response:?}");
    assert!(response.deflection < 0.0); // downward
    assert_eq!(beam.at(0.0, e, i)?.deflection, 0.0);
    assert!(beam.at(-1.0, e, i).is_err());
    Ok(())
}
```

## Inputs and load choices

All inputs must be finite. Units below match the example; the crate does not convert units.

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| span | m | > 0 | `InvalidInput` |
| a (point force or couple), x | m | 0 ≤ value ≤ span | `InvalidInput` |
| a1, a2 (partial load) | m | 0 ≤ a1 < a2 ≤ span | `InvalidInput`; ordering names a2 |
| p; w; m, ma, mb | kN; kN/m; kN·m | Any finite signed value | `InvalidInput` |
| e; i | kN/m²; m⁴ | > 0 | `InvalidInput` |

Use `SimplePoint::new(span, a, p)` for a point force and `SimplePartialUniform::new(span, a1, a2, w)` for a patch load.
`SimpleTriangular::new(span, w)` rises from zero on the left to w on the right.
`SimpleCouple::new(span, a, m)` applies a clockwise-positive couple; `SimpleEndMoments::new(span, ma, mb)` prescribes sagging-positive end moments.

## Handle errors

Propagate errors with `?`, as above, or display the error and correct the named input. Checks follow argument order; `at` checks x, e, i. `NoValue` means a computed result is nonfinite: check magnitudes and consistent units, then consider f64. `Error` is non-exhaustive; include a fallback when matching it.

## Accuracy for these functions

The [validation report](../validation-report.json) records these `max_o_err` values, measured as absolute error divided by `eps * scale` against the 80-digit oracle. They describe tested fixtures, not a relative-error guarantee. See [PLAN B11–B12](../../PLAN.md#design-points) for scales and validation routes.

| Fixture group | f64 | f32 |
|---|---|---|
| simple_point | 0.4156 | 0.3910 |
| simple_uniform | 0.3116 | 0.3457 |
| simple_partial_uniform | 0.4272 | 0.4252 |
| simple_triangular | 0.3796 | 0.2872 |
| simple_couple | 0.4562 | 0.3764 |
| simple_end_moments | 0.5728 | 0.5394 |

## Pitfalls at loads and limits

Positive forces act downward; positive deflection is upward. At a point force use right-side shear; at a couple use right-side moment. At the right end shear excludes the support force. `SimpleEndMoments` returns mb at the right end.
Keep force and stiffness units consistent. Both f32 and f64 are supported; ratio-based formulas avoid forming span cubed, span to the fourth power, or E times I, but overflow remains possible. The [plan's validation limits](../../PLAN.md#not-measured-or-not-done-in-the-seed) include omitted f32 rows near overflow or underflow.

## Related functions and guides

See the [constructor and method index](../../README.md#function-index), [cantilever guide](cantilever-beam-deflection.md), [fixed and propped guide](fixed-and-propped-beam-deflection.md), and [overhang guide](overhanging-beam-deflection.md).
`ClosedFormExtremes::extremes` serves point, uniform and triangular loads; use `search_extremes` for partial uniform, couple and end-moment cases, supplying every applied couple position.

## Numbers with an uncertainty

Plain calls keep the same signature, type, result bits and speed.
There is no new argument and nothing more to install for a plain call.
See [Numbers with an uncertainty](numbers-with-an-uncertainty.md) for optional
measured inputs, supported functions, warnings and unavailable outputs.
