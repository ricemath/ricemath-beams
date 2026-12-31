# Worked examples

These examples use consistent units. Check every result against the beam and its supports before using it.

**Languages:** [Rust](https://github.com/ricemath/ricemath-beams/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-beams/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-beams/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-beams/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-beams/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-beams/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-beams/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-beams/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-beams/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-beams/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-beams/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-beams/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-beams/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-beams/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-beams/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-beams/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-beams/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-beams/blob/main/cobol/README.md)

## Find reactions under a uniform floor load

A simply supported span is 6 m long. A uniform load of 10 kN/m acts along the full span. Each support carries 30 kN upward.

```rust
use ricemath_beams::{Beam, SimpleUniform};
let beam = SimpleUniform::new(6.0_f64, 10.0)?;
let reactions = beam.reactions()?;
println!("{:.0} {:.0}", reactions.force_a, reactions.force_b);
```

```python
from ricemath_beams import SimpleUniform
beam = SimpleUniform(6.0, 10.0)
reactions = beam.reactions()
print(f"{reactions.force_a:.0f} {reactions.force_b:.0f}")
```

```text
30 30
```

The two equal support forces balance the 60 kN total load.

## Check a bridge section under two axles

A 10 m simply supported bridge carries two 10 kN axles spaced 2 m apart. The largest moment at midspan is 40 kN·m.

```rust
use ricemath_beams::moving_max_moment_at;
let result = moving_max_moment_at(10.0_f64, 5.0, &[10.0, 10.0], &[2.0])?;
println!("{:.0}", result.value);
```

```python
from ricemath_beams import moving_max_moment_at
result = moving_max_moment_at(10.0, 5.0, [10.0, 10.0], [2.0])
print(f"{result.value:.0f}")
```

```text
40
```

This value is the largest sagging moment at the checked section as the axle pair moves across the span.

## Check the middle support of two continuous spans

Two 4 m spans each carry 3 kN/m. The middle support moment is -6 kN·m, where a negative sign means hogging.

```rust
use ricemath_beams::{SpanLoad, continuous_span_ends};
let spans = [SpanLoad { length: 4.0_f64, w: 3.0, p: 0.0, a: 0.0 }; 2];
let ends = continuous_span_ends(&spans)?;
println!("{:.0}", ends[0].moment_right);
```

```python
from ricemath_beams import SpanLoad, continuous_span_ends
spans = [SpanLoad(4.0, 3.0, 0.0, 0.0), SpanLoad(4.0, 3.0, 0.0, 0.0)]
ends = continuous_span_ends(spans)
print(f"{ends[0].moment_right:.0f}")
```

```text
-6
```

The negative moment marks bending over the shared support.

## Release notes

These examples use the Rust and Python APIs for beam reactions, moving loads and continuous spans.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-beams/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-beams/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
