# Find maximum beam moment and deflection

Find the largest bending moment and the largest deflection of a beam, and where they occur. Types with a closed form use `ClosedFormExtremes::extremes`; any other beam uses the bounded search `search_extremes`.

## Compute extremes by closed form and by search

This complete example uses m and kN. Run `cargo test --test doc_examples maximum_beam_moment_and_deflection_block_1 -- --nocapture`.

```rust
fn main() -> Result<(), ricemath_beams::Error> {
    use ricemath_beams::{
        CantileverUniform, ClosedFormExtremes, Load, LoadedBeam, search_extremes,
    };
    let (e, i) = (210.0e6, 8.0e-5); // kN/m², m⁴
    let cantilever = CantileverUniform::new(4.0_f64, 2.0)?; // m, kN/m
    let closed = cantilever.extremes(e, i)?;
    assert!((closed.moment.value + 16.0).abs() < 1e-9); // kN·m at the fixed end
    let loads = [Load::Point { a: 1.0_f64, p: 8.0 }];
    let beam = LoadedBeam::simple(4.0, &loads)?;
    let found = search_extremes(&beam, e, i, &[])?;
    assert!((found.moment.value - 6.0).abs() < 1e-6);
    assert!(search_extremes(&beam, 0.0, i, &[]).is_err());
    Ok(())
}
```

## Inputs and results

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| e; i | kN/m²; m⁴ | Finite and > 0 | `InvalidInput` |
| couples (search only) | m | Each applied couple position, inside the beam | `InvalidInput` |

`extremes` and `search_extremes` return `Extremes`: `moment` and `deflection`, each with `value` and position `x` (m from the left end). The value with the largest absolute magnitude is kept with its sign; ties use the smaller x. Both sides of applied couples count.

## Handle errors

Use `?` to return errors. An error from `Beam::at` passes through. `NoValue` reports a nonfinite value or position: check units and magnitudes.

## Accuracy for these functions

The [validation report](../validation-report.json) lists `closed_form_max_o_err` and `search_max_o_err` for each beam group; for example `simple_point` f64 shows 0.4027 for both. The value is absolute error divided by `eps * scale` against the 80-digit oracle, measured on fixtures. See [PLAN B11–B12](../../PLAN.md#design-points).

## Pitfalls with bounded search

The search is bounded, not exact. Pass every applied couple position, or a jump in moment can be missed. For types with a closed form, prefer `extremes`. `SimplePartialUniform`, `SimpleCouple` and `SimpleEndMoments` have no closed form in the report; use the search.

## Related functions and guides

See [load superposition](beam-load-superposition.md), the [simply supported](simply-supported-beam-deflection.md), [cantilever](cantilever-beam-deflection.md), [fixed and propped](fixed-and-propped-beam-deflection.md) and [overhanging](overhanging-beam-deflection.md) guides, the [API index](../../README.md#function-index) and the [guide index](index.md).

## Numbers with an uncertainty

Plain calls keep the same signature, type, result bits and speed.
There is no new argument and nothing more to install for a plain call.
See [Numbers with an uncertainty](numbers-with-an-uncertainty.md) for optional
measured inputs, supported functions, warnings and unavailable outputs.
