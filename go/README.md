# beams

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/beams.svg)](https://pkg.go.dev/ricemath.com/beams)

The package `beams` calculates the response of Euler-Bernoulli beams: reactions, shear, moment, slope and deflection, influence lines, moving loads and continuous beams. It is a port of the Rust crate of the repository https://github.com/ricemath/ricemath-beams.

## Install

```sh
go get ricemath.com/beams@latest
```

Use the Go version of the `go` line of go.mod (Go 1.24 or later). The package needs no cgo and no other module.

## Example

```go
package main

import (
	"fmt"

	beams "ricemath.com/beams"
)

func main() {
	reaction, err := beams.InfluenceReactionA[float64](1, 0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("reaction A %.10g\n", reaction)
}
```

```text
reaction A 1
```

## Functions

| Name | Use |
|---|---|
| `InfluenceReactionA`, `InfluenceReactionB` | Influence of a unit load on a support reaction |
| `InfluenceShear`, `InfluenceMoment` | Influence of a unit load on shear and moment |
| `InfluenceDeflection`, `InfluenceSlope` | Influence of a unit load on deflection and slope |
| `MovingMaxMomentAt`, `MovingMaxMoment` | Largest moment of a moving axle load |
| `SearchExtremes` | Extreme moment and deflection of a beam |
| `ContinuousSpanEnds`, `ContinuousAt`, `ContinuousExtremes` | Continuous beams |
| `Beam[T]` | Interface with `Length`, `Reactions` and `At` |
| `ClosedFormExtremes[T]` | Interface with `Extremes` |
| `NewSimplePoint` and the other `New...` constructors | Checked beam types for simple, cantilever, fixed, propped and overhang beams |
| `LoadedBeam[T]`, `NewLoadedBeam`, `LoadedBeamSimple` | A beam from a list of loads |
| `Load[T]`, `NewPointLoad`, `NewCoupleLoad`, `NewDistributedLoad` | Loads |
| `Supports` | Support kinds |
| `Float` | Type set of float32 and float64 |

Each function takes a type parameter `T Float`. The full list of Rust and Go names is in docs/go.md (see Documentation).

## Errors

A function returns a result and an `error`. Use `errors.Is` with `ErrInvalidInput`, `ErrLengthMismatch` or `ErrNoValue` to find the category. Use `errors.As` with `*InvalidInputError`, `*LengthMismatchError` or `*NoValueError` to read the fields. The error texts match the Rust `Display` texts.

## Accuracy

Go functions follow the steps of the Rust functions. The Go `math` functions are not the `libm` algorithms of the Rust crate. Results can differ in the last bits. They are not guaranteed to be identical to Rust. The tests replay the fixture rows of the repository. Each row must meet its tolerance `abs(result - oracle) <= k * eps * scale`.

## Versions

Each release is the git tag `go/vX.Y.Z`, for example `go/v0.1.1`. The version is the version of the Rust crate. The constant `Version` holds it. A v0 version makes no promise of stability. See [CHANGELOG.md](CHANGELOG.md).

## Documentation

- https://pkg.go.dev/ricemath.com/beams
- https://github.com/ricemath/ricemath-beams/blob/HEAD/docs/go.md

## Licence

MIT OR Apache-2.0. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
