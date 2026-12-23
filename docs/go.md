# Pure Go package beams

The module `go/` ports every public Rust function using only the Go standard library.

## Status

| Part | Content | Status |
|---|---|---|
| 1 | Module, floating-point helpers, shared types, errors and fixture reader | done |
| 2 | Simple spans and propped cantilevers | done |
| 3 | Cantilevers | done |
| 4 | Fixed spans and overhangs | done |
| 5 | Influence lines | done |
| 6 | Moving loads and extreme-value search | done |
| 7 | Simple moments, continuous beams and superposition | done |
| 8 | Document, checked examples and README | done |
| 9 | cgo package | done |

## Use

Use Go 1.24 or newer. The module path is `ricemath.com/beams`; its package name is
`beams`. Both `float32` and `float64`, including named types with those underlying types, satisfy the
`Float` type set (`~float32 | ~float64`). Each numeric type and function takes a type parameter `T Float`.
Functions return a result and an `error`; constructors check inputs before returning a usable beam.

Install from the module proxy:

```sh
go get ricemath.com/beams@latest
```

See [go/README.md](../go/README.md) and [go/INSTALL.md](../go/INSTALL.md).
Import as `beams "ricemath.com/beams"`. This module has no `require` or `go.sum`.

## API

Names are relative to `beams`; fields use Go capitalization (`force_a` becomes `ForceA`).
`Version` identifies the Rust version ported.

| Rust function | Go function |
|---|---|
| `influence_reaction_a` | `InfluenceReactionA` |
| `influence_reaction_b` | `InfluenceReactionB` |
| `influence_shear` | `InfluenceShear` |
| `influence_moment` | `InfluenceMoment` |
| `influence_deflection` | `InfluenceDeflection` |
| `influence_slope` | `InfluenceSlope` |
| `moving_max_moment_at` | `MovingMaxMomentAt` |
| `moving_max_moment` | `MovingMaxMoment` |
| `search_extremes` | `SearchExtremes` |
| `continuous_span_ends` | `ContinuousSpanEnds` |
| `continuous_at` | `ContinuousAt` |
| `continuous_extremes` | `ContinuousExtremes` |

| Rust type or trait | Go type or interface |
|---|---|
| `Float` | `Float` |
| `Beam` | `Beam[T]` |
| `ClosedFormExtremes` | `ClosedFormExtremes[T]` |
| `Response` | `Response[T]` |
| `Reactions` | `Reactions[T]` |
| `Extreme` | `Extreme[T]` |
| `Extremes` | `Extremes[T]` |
| `MovingMoment` | `MovingMoment[T]` |
| `SpanLoad` | `SpanLoad[T]` |
| `SpanEnds` | `SpanEnds[T]` |
| `Supports` | `Supports` |
| `Load` | `Load[T]`, selected by `LoadKind` |
| `Error` | `error`, with the concrete types below |

| Rust beam type and `::new` constructor | Go type | Go constructor |
|---|---|---|
| `SimplePoint` | `SimplePoint[T]` | `NewSimplePoint` |
| `SimpleUniform` | `SimpleUniform[T]` | `NewSimpleUniform` |
| `SimplePartialUniform` | `SimplePartialUniform[T]` | `NewSimplePartialUniform` |
| `SimpleTriangular` | `SimpleTriangular[T]` | `NewSimpleTriangular` |
| `SimpleCouple` | `SimpleCouple[T]` | `NewSimpleCouple` |
| `SimpleEndMoments` | `SimpleEndMoments[T]` | `NewSimpleEndMoments` |
| `CantileverPoint` | `CantileverPoint[T]` | `NewCantileverPoint` |
| `CantileverUniform` | `CantileverUniform[T]` | `NewCantileverUniform` |
| `CantileverEndCouple` | `CantileverEndCouple[T]` | `NewCantileverEndCouple` |
| `CantileverPartialUniform` | `CantileverPartialUniform[T]` | `NewCantileverPartialUniform` |
| `CantileverTriangular` | `CantileverTriangular[T]` | `NewCantileverTriangular` |
| `FixedPoint` | `FixedPoint[T]` | `NewFixedPoint` |
| `FixedUniform` | `FixedUniform[T]` | `NewFixedUniform` |
| `FixedPartialUniform` | `FixedPartialUniform[T]` | `NewFixedPartialUniform` |
| `ProppedPoint` | `ProppedPoint[T]` | `NewProppedPoint` |
| `ProppedUniform` | `ProppedUniform[T]` | `NewProppedUniform` |
| `ProppedPartialUniform` | `ProppedPartialUniform[T]` | `NewProppedPartialUniform` |
| `OverhangPoint` | `OverhangPoint[T]` | `NewOverhangPoint` |
| `OverhangUniform` | `OverhangUniform[T]` | `NewOverhangUniform` |
| `OverhangBothUniform` | `OverhangBothUniform[T]` | `NewOverhangBothUniform` |
| `OverhangBothPoint` | `OverhangBothPoint[T]` | `NewOverhangBothPoint` |
| `LoadedBeam` | `LoadedBeam[T]` | `NewLoadedBeam` |

| Rust associated function, method or variant | Go name |
|---|---|
| `Beam::length`, `Beam::reactions`, `Beam::at` | `Length`, `Reactions`, `At` |
| `ClosedFormExtremes::extremes` | `Extremes` |
| `LoadedBeam::simple` | `LoadedBeamSimple` |
| `Load::Point` | `NewPointLoad`, `LoadPoint` |
| `Load::Couple` | `NewCoupleLoad`, `LoadCouple` |
| `Load::Distributed` | `NewDistributedLoad`, `LoadDistributed` |
| `Supports::SimpleSimple` | `SupportsSimpleSimple` |
| `Supports::FixedFree` | `SupportsFixedFree` |
| `Supports::FixedFixed` | `SupportsFixedFixed` |
| `Supports::FixedSimple` | `SupportsFixedSimple` |
| `Error::InvalidInput` | `ErrInvalidInput`, `*InvalidInputError` |
| `Error::LengthMismatch` | `ErrLengthMismatch`, `*LengthMismatchError` |
| `Error::NoValue` | `ErrNoValue`, `*NoValueError` |

Load constructors are unchecked; `NewLoadedBeam` validates loads. `LoadedBeamSimple` selects simple supports.
Continuous functions validate `[]SpanLoad[T]`; span indices are zero-based and positions are local.
Construct beam types with their checked constructors before calling methods.

Use consistent caller-defined units: length L, force F, intensity F/L, moment F·L, `e` F/L², `i` L⁴,
deflection L and slope radians. Influence results are per unit force; reactions and shear are dimensionless.
Sign rules and endpoint conventions are those of `PLAN.md` S1 to S7: loads downward, couples clockwise,
reactions upward, moment sagging and deflection upward are positive; slope is positive counterclockwise.

## Errors

A successful call returns nil. Use `errors.Is` with the three sentinels in the API table for categories,
and `errors.As` with their concrete pointer types for fields, even through `%w` wrapping.
`InvalidInputError` has `Name`, `Reason`; `LengthMismatchError` has `Name`, `Expected`, `Found`;
`NoValueError` has `Reason`.

The concrete `Error()` texts match Rust `Display` (braces below denote substituted fields):

```text
invalid input {name}: {reason}
slice {name} has length {found}, needed is {expected}
no value: {reason}
```

Inputs are checked in argument order; `At` checks `x`, `e`, then `i`. Loads must be finite; lengths,
`e` and `i` positive and finite; positions inside the beam. Invalid slice elements name the slice;
nonfinite results give `ErrNoValue`. The example's zero span is also refused by Rust.

## Results and bits

Go functions follow the Rust steps, but Go's `math` transcendental functions are not the `libm`
algorithms, and Go computes the `float32` ones in `float64`. Results can differ in the last bits;
they are not guaranteed bit-identical to Rust. Go tests enforce each fixture row's Rust tolerance:
`abs(result - oracle) <= k * eps * scale` (`eps = 2^-52` for `float64`, `2^-23` for `float32`).
Products feeding sums use `T(x*y) + z` so explicit rounding prevents an architecture from fusing an FMA.
Closed-form types avoid forming `L^3`, `L^4` or `E * I`.

## Tests

Tests replay `tests/fixtures/beams.tsv` and `tests/fixtures/beams_f32.tsv`, including errors, plus
`tests/data/*` `.tsv`/`_f32.tsv` pairs for `fixed_partial_uniform`, `propped_partial_uniform`,
`overhang_both_uniform`, `overhang_both_point`, `influence_deflection` (also `influence_slope`),
and `continuous_extremes`. All fixture values come from the oracle generators.

Run `nice -n 10 tools/gate.sh` from the repository root. Its Go steps run these commands from `go/`;
formatters must print nothing, and `golangci-lint` reads `go/.golangci.yml`:

```sh
go build ./...
go vet ./...
gofumpt -l .
goimports -l .
staticcheck ./...
golangci-lint run ./...
CGO_ENABLED=1 go test -race -count=1 ./...
CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
    CGO_ENABLED=0 GOOS=${pair%/*} GOARCH=${pair#*/} go build ./...
done
CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...
```

The race detector needs a C compiler; without one the gate uses `CGO_ENABLED=0` tests and benchmarks.
Cross builds include big-endian linux/s390x. The gate reports unavailable tools as skipped and disables
module downloads. Focused check: `cd go && go test -race -run 'Example|Docs' -v ./...`.

## Example

The four examples in `go/example_test.go` use the first good fixture inputs or a Rust-rejected error.
They print 10 significant digits with `fmt.Printf`; Go checks their `Output` comments.
The marked bodies below need imports `fmt`, `errors` and `beams`. `TestDocsGoHoldsTheExample` checks
code and combined output; `TestDocsGoNamesEveryFunction` checks the 12-function map.

```go
reaction, err := beams.InfluenceReactionA[float64](1, 0)
if err != nil {
	panic(err)
}
fmt.Printf("reaction A %.10g\n", reaction)
```

```go
_, err := beams.InfluenceReactionA[float64](0, 0)
fmt.Printf("invalid input: %t\n", errors.Is(err, beams.ErrInvalidInput))
var input *beams.InvalidInputError
if errors.As(err, &input) {
	fmt.Printf("%s: %s\n", input.Name, input.Reason)
}
```

<!-- expected output of go/example_test.go -->
```text
reaction A 1
invalid input: true
span: must be finite and greater than 0
```

## cgo package

The optional package `ricemath.com/beams/cgo` (package name `beamscgo`)
returns Rust results through the C library. Build the static library before building a cgo consumer:

```sh
cargo build --release -p ricemath-beams-capi
```

It needs cgo and a C compiler and links `target/release/libricemath_beams_capi.a`.
Constructors return a checked `Beam[float64]`; `F32` functions and constructors use `float32`.
Its methods return the shared `beams` result types and errors support `errors.Is` and `errors.As`.
The package covers all computing entry points in the C header, including the 17 beam kinds and
loaded beams. Continuous functions accept at most 16 spans, as the C API requires.
The package comment lists the types and functions that remain pure Go only.
With `CGO_ENABLED=0`, only the package documentation builds.

One run of `cd go && go test -run '^$' -bench . -benchtime 1x ./cgo/`,
CPU model Intel(R) Xeon(R) CPU @ 2.80GHz:

| Benchmark | ns/op |
|---|---:|
| ContinuousSpanEndsGo | 1973 |
| ContinuousSpanEndsCgo | 28719 |
| InfluenceReactionAGo | 872 |
| InfluenceReactionACgo | 6198 |

These single-iteration measurements include cold-call overhead; they are not steady-state estimates.
The inputs are the first successful fixture row for each function.
Choose pure Go by default for simpler builds, cross compilation and lower call overhead.
Choose cgo when the Rust implementation and its exact results are required. The agreement test
checks both precisions against their oracle and logs the number of rows with equal result bits.

## Optional uncertainty

Plain calls do not change: their signatures, errors, result types and result bits stay the same.
Use one `Measured[T]` per input to opt in, in the same order as the plain call:

```go
plain, err := beams.InfluenceReactionA(4.0, 1.0)
measured, err := beams.InfluenceReactionAU(
    beams.Measured[float64]{Value: 4, StdDev: 0.01},
    beams.Measured[float64]{Value: 1, StdDev: 0.02},
)
```

Check `err` after each call. `measured.Value` has the same bits as `plain`.
`StdDev` has the output unit; `Gradient` lists partial derivatives in input order.
`Exact(value)` supplies an exact input. All exact inputs give zero standard deviation.
`NewMeasured(value, stdDev)` checks finite values and finite, nonnegative standard deviations;
public fields are checked again by each uncertain call.

The six influence functions have `U` and `Propagate` forms. For example,
`InfluenceReactionAPropagate(values, stdDev, correlation)` accepts two slices and a
correlation matrix (`nil` means independent inputs). A matrix must be symmetric,
positive semidefinite, have diagonal entries of one, and contain finite entries between
minus one and one. Propagation uses the full covariance sum and f64 derivatives for both
`float32` and `float64` callers.

Measured beams use `NewSimpleUniformU(span, w)`, followed by `ReactionsU()`,
`AtU(x, e, i)` and `ExtremesU(e, i)`. The same forms exist for `SimpleTriangular`,
`CantileverUniform`, `CantileverTriangular`, `CantileverEndCouple`, `FixedUniform`,
`ProppedUniform`, `SimplePoint` and `CantileverPoint`. `SimpleEndMoments` provides
measured construction, reactions and section responses. Correlated beam calls are
package functions such as `SimplePointAtPropagate(values, stdDev, correlation)`;
input slices contain constructor arguments followed by method arguments.
The remaining beam types, moving loads, continuous beams, search and cgo have no uncertainty adapter.

A result can have a `Warning` with `err == nil`. Its `String()` includes `near_limit`
and every affected input. Check or display it: the nominal plus or minus two standard
deviations reaches an input limit or a formula corner. At a corner, propagation uses
the complete gradient of the side with the greatest standard deviation, with the runtime
step added conservatively. Correlation determines whether a seam is near.

A discontinuous scalar returns `*JumpError`. In a multi-output result, only the
unavailable field has `Value` and `StdDev` set to NaN and an `Err` naming the seam;
other fields remain usable. Check every field's `Err` and `Warning` before using it.
`errors.As` reads `*InvalidInputError`, `*CorrelationError`, `*JumpError`,
`*UnavailableError` and `*NonFiniteUncertaintyError`; nominal errors retain the plain error type and text.

The derivatives and adapters are native Go and add no dependency. Regenerate the Go
adapters and reference copy with `python3 tools/go_uncertain.py` in a repository checkout.

See [Numbers with an uncertainty](https://github.com/ricemath/ricemath-beams/blob/main/docs/guide/numbers-with-an-uncertainty.md) for plain and uncertain calls,
`near_limit` warnings, unavailable outputs and correlated inputs.
