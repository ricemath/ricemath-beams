# Pure Go package beams

The module `go/` ports every public function of the Rust crate to pure Go. It uses the standard library
only and has no C or Rust build step. It is not published.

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
| 9 | cgo package | planned |

## Use

Use Go 1.24 or newer. The module path is `github.com/ricemath/ricemath-beams-rust/go`; its package name is
`beams`. Both `float32` and `float64`, including named types with those underlying types, satisfy the
`Float` type set (`~float32 | ~float64`). Each numeric type and function takes a type parameter `T Float`.
Functions return a result and an `error`; constructors check inputs before returning a usable beam.

Until publication, use a clone. In the caller's `go.mod`, add the requirement and a local replacement
(adjust the path to the clone):

```gomod
require github.com/ricemath/ricemath-beams-rust/go v0.0.0

replace github.com/ricemath/ricemath-beams-rust/go => ../ricemath-beams-rust/go
```

Import the package with:

```go
import beams "github.com/ricemath/ricemath-beams-rust/go"
```

The Go module itself has no `require` and no `go.sum`. It needs no third-party Go module.

## API

Names below are relative to `beams`. Exported struct fields use Go capitalization: for example,
`force_a` becomes `ForceA`, `moment_left` becomes `MomentLeft`, and `load_x` arguments become `loadX`.
`Version` names the Rust crate version ported by this module.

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

Influence reactions and shear are dimensionless per unit force; influence moment has length units.
Influence deflection and slope include `e` and `i` and give displacement and rotation per unit force.
Moving functions take axle-force and spacing slices and return `MovingMoment`.
`SearchExtremes` takes a `Beam`, `e`, `i`, and every applied couple position. It uses 64 panels and up to
200 bisection steps; two roots in one panel can be missed. Extreme values keep their sign, maximize
absolute value, and choose the smaller position on a tie.

Continuous functions take `[]SpanLoad[T]`. `ContinuousSpanEnds` returns `[]SpanEnds[T]`, `ContinuousAt`
takes a zero-based span index and local `x`, and `ContinuousExtremes` returns `[]Extremes[T]` with local
positions. End supports are simple, with zero outer moments; stiffness is constant.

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

Load constructors make unchecked values. `NewLoadedBeam` validates them for the chosen support pair;
`LoadedBeamSimple` selects two simple supports. Result structs and `SpanLoad` are containers; continuous
functions validate their span inputs. Use checked constructors for beam types before calling their methods.

There are no built-in units. Give every input in one consistent unit system. With length L and force F,
positions and deflection use L, loads `p` use F, intensities `w` use F/L, moments use F·L, `e` uses F/L²,
and `i` uses L⁴. Slope is in radians. For example, use m, N, N/m, N/m² and m⁴ together.

Sign rules S1 to S7 of `PLAN.md` apply: positions run from the left end; downward loads and clockwise
couples are positive; reactions are upward positive; shear is dM/dx and uses the right side at a point
force; sagging moment is positive and uses the right side at a couple. Deflection is upward positive,
`E I * deflection'' = M`, and slope is its derivative, positive counterclockwise. See `PLAN.md` for the
endpoint conventions. A downward simple-span load gives negative deflection.

## Errors

A successful call returns a nil error. Use `errors.Is` for the category and `errors.As` to read fields,
even if an error has been wrapped with `%w`. The three sentinels and concrete pointer types are:

| Sentinel | Concrete type | Fields |
|---|---|---|
| `ErrInvalidInput` | `*InvalidInputError` | `Name`, `Reason` |
| `ErrLengthMismatch` | `*LengthMismatchError` | `Name`, `Expected`, `Found` |
| `ErrNoValue` | `*NoValueError` | `Reason` |

The concrete `Error()` texts match Rust `Display` (braces below denote substituted fields):

```text
invalid input {name}: {reason}
slice {name} has length {found}, needed is {expected}
no value: {reason}
```

Inputs are checked in argument order: loads must be finite; lengths, `e` and `i` must be finite and
positive; positions must be finite and inside the beam. `At` checks `x`, `e`, `i` in that order.
An invalid slice element names the slice. A nonfinite computed result gives `ErrNoValue`.
The error example below uses a zero span, which Rust also refuses.

## Results and bits

Go functions take the steps of the Rust code. Go's `math` transcendental functions do not use the Rust
`libm` algorithms, and Go evaluates the `float32` ones in `float64` before rounding back. A Go result can
therefore differ from a Rust result in the last bits: the two ports are not guaranteed bit-identical.
The Go tests hold every result within each fixture row's tolerance, using the same bounds as the Rust
tests: `abs(result - oracle) <= k * eps * scale`, with `eps = 2^-52` for `float64` and `2^-23` for `float32`.
The row defines `k` and `scale`; a zero scale requires an exact zero.

Products that feed a sum are written `T(x*y) + z`. That explicit conversion rounds the product so no
architecture fuses the multiply and add into an FMA. Closed-form beam types use ratios and stiffness
factors to avoid forming `L^3`, `L^4` or `E * I`.

## Tests

The Go tests replay `tests/fixtures/beams.tsv` and `tests/fixtures/beams_f32.tsv`, including error rows.
They also replay the supplementary `tests/data/*` pairs for `fixed_partial_uniform`,
`propped_partial_uniform`, `overhang_both_uniform`, `overhang_both_point`, `influence_deflection`,
and `continuous_extremes` (each `.tsv` and `_f32.tsv`); the `influence_deflection` files also hold
`influence_slope` rows. Fixtures come from the oracle
scripts; no fixture value is entered by hand.

Run the full gate from the repository root:

```sh
nice -n 10 tools/gate.sh
```

The Go steps run the following from `go/` (formatters print nothing on success; the gate checks this).
`golangci-lint` reads `go/.golangci.yml` from that directory:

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

The race detector needs a C compiler; the package itself does not. Without one, the gate runs tests and
benchmarks with `CGO_ENABLED=0` instead. Cross builds include big-endian linux/s390x. The gate skips
unavailable tools and reports each skip; it uses the local Go toolchain and disables module downloads.
To check only the examples and document tests, run `go test -race -run 'Example|Docs' -v ./...` in `go/`.

## Example

`go/example_test.go` contains four executable examples, using the first successful fixture inputs for
influence reaction A, a simple point beam's extreme-value search, and continuous span ends, plus an error
case. They print values to 10 significant digits with `fmt.Printf`; `go test` checks their `Output` comments.
The two marked example bodies below run inside functions after importing `fmt`, `errors` and `beams` as
needed. `TestDocsGoHoldsTheExample` checks these bodies and their combined output against this document.
`TestDocsGoNamesEveryFunction` checks the 12-function Rust-to-Go map.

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
