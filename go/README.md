# beams, for Go

**Languages:** [Rust](https://github.com/ricemath/ricemath-beams/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-beams/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-beams/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-beams/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-beams/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-beams/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-beams/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-beams/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-beams/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-beams/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-beams/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-beams/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-beams/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-beams/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-beams/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-beams/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-beams/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-beams/blob/main/cobol/README.md)

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/beams.svg)](https://pkg.go.dev/ricemath.com/beams)

A beam is a long, stiff bar that carries weight, like a joist under a floor or a shelf on a wall. When a weight sits on a beam, the beam bends a little. This library tells you how much it bends and how hard the beam and its supports work. You give it the length of the beam, how it is held and what weight it carries. It gives back numbers that you can check against a limit. Engineers, builders, students and design programs use it. For example, give it a 4 metre beam on two supports with a weight of 10 kilonewtons in the middle (a kilonewton is a force of about 100 kilograms of weight). It answers that each support carries 5 kilonewtons.

The package `beams` is the Go port of the Rust crate `ricemath-beams`. It uses only the Go standard library. It covers Euler-Bernoulli beams: reactions, shear, moment, slope and deflection, influence lines, moving loads and continuous beams.

## Install

Install the module with `go get ricemath.com/beams@v0.1.2`. To build it from a checkout of the repository instead:

```sh
git clone https://github.com/ricemath/ricemath-beams
cd ricemath-beams/go
go test ./...
```

- Go version: Go 1.24 or later (the `go` line of `go.mod`).
- Platforms: all platforms that Go supports. The package needs no cgo and no other module.
- To use the package from your own program, make a workspace next to your program with `go work init . ../path/to/ricemath-beams/go`. Go then finds the package `ricemath.com/beams` in the checkout.
- The import line is:

```go
import beams "ricemath.com/beams"
```

## Quick start

A complete program that gets a result:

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

A complete program that shows an error. A span of 0 is not valid, so the call fails:

```go
package main

import (
	"errors"
	"fmt"

	beams "ricemath.com/beams"
)

func main() {
	_, err := beams.InfluenceReactionA[float64](0, 0)
	fmt.Println(errors.Is(err, beams.ErrInvalidInput))
	var bad *beams.InvalidInputError
	if errors.As(err, &bad) {
		fmt.Println(bad.Name, "-", bad.Reason)
	}
	fmt.Println(err)
}
```

```text
true
span - must be finite and greater than 0
invalid input span: must be finite and greater than 0
```

## Functions

Each section below has one function. Each example is the body of `func main()`, with `fmt` and `beams` imported. The tests run every example and compare its output with the page.

Every function takes a type parameter `T`. `T` is `float64` or `float32`. Write `[float64]` or `[float32]` after the name to choose it. The inputs and the result then have that type.

| Function | Use |
|---|---|
| [`NewSimplePoint`](#newsimplepoint) | what happens in a beam that rests on two supports, with one heavy weight on it? |
| [`NewSimpleUniform`](#newsimpleuniform) | what happens in a beam on two supports when a load is spread evenly along its whole length? |
| [`NewSimplePartialUniform`](#newsimplepartialuniform) | what happens in a beam on two supports when an even load covers only a part of it? |
| [`NewSimpleTriangular`](#newsimpletriangular) | what happens in a beam on two supports when the load grows in a straight line from zero at the left support to a peak at the right support? |
| [`NewSimpleCouple`](#newsimplecouple) | what happens in a beam on two supports when a pure twist (a couple) acts at one point? |
| [`NewSimpleEndMoments`](#newsimpleendmoments) | what happens in a beam on two supports when the two ends are pushed by given bending moments and nothing else loads the beam? |
| [`NewCantileverPoint`](#newcantileverpoint) | what happens in a beam that is built into a wall at one end, with one weight on it? |
| [`NewCantileverUniform`](#newcantileveruniform) | what happens in a beam built into a wall when an even load covers its whole length? |
| [`NewCantileverEndCouple`](#newcantileverendcouple) | what happens in a beam built into a wall when a twist (a couple) acts at the free end? |
| [`NewCantileverPartialUniform`](#newcantileverpartialuniform) | what happens in a beam built into a wall when an even load covers only a part of it? |
| [`NewCantileverTriangular`](#newcantilevertriangular) | what happens in a beam built into a wall when the load is largest at the wall and falls in a straight line to zero at the free end? |
| [`NewFixedPoint`](#newfixedpoint) | what happens in a beam that is held firmly at both ends, with one weight on it? |
| [`NewFixedUniform`](#newfixeduniform) | what happens in a beam that is held firmly at both ends when an even load covers it? |
| [`NewProppedPoint`](#newproppedpoint) | what happens in a beam that is built into a wall at the left and rests on a support at the right, with one weight on it? |
| [`NewProppedUniform`](#newproppeduniform) | what happens in a beam that is built into a wall at the left and rests on a support at the right when an even load covers it? |
| [`NewOverhangPoint`](#newoverhangpoint) | what happens in a beam that rests on two supports and reaches past the right one, with one weight at the tip? |
| [`NewOverhangUniform`](#newoverhanguniform) | what happens in a beam that rests on two supports and reaches past the right one, when an even load covers the whole beam? |
| [`NewLoadedBeam`](#newloadedbeam) | what happens in a beam that carries many loads at the same time? |
| [`InfluenceReactionA`](#influencereactiona) | how much of a moving weight does the left support carry? |
| [`InfluenceReactionB`](#influencereactionb) | how much of a moving weight does the right support carry? |
| [`InfluenceShear`](#influenceshear) | how much shear (the sideways cutting force) does a moving weight cause at one chosen section of the beam? |
| [`InfluenceMoment`](#influencemoment) | how much bending moment does a moving weight cause at one chosen section of the beam? |
| [`MovingMaxMomentAt`](#movingmaxmomentat) | what is the largest bending moment at one chosen section when a train of wheel loads drives over a beam? |
| [`MovingMaxMoment`](#movingmaxmoment) | what is the largest bending moment anywhere in the beam when a train of wheel loads drives over it, and where is it? |
| [`ContinuousSpanEnds`](#continuousspanends) | what bending moments and shear forces act at the supports of a beam that lies over three or more supports? |
| [`ContinuousAt`](#continuousat) | what are shear, moment, slope and deflection at one place of a beam over several supports? |
| [`SearchExtremes`](#searchextremes) | where is the bending moment largest, and where does the beam bend most? |
| [`Length`](#length) | how long is this beam? |
| [`Reactions`](#reactions) | how hard does each support push or hold the beam? |
| [`At`](#at) | what are shear, bending moment, slope and deflection at one place of the beam? |
| [`Extremes`](#extremes) | what is the largest bending moment, and the largest bend, of this beam, and where are they? |

### `NewSimplePoint`

**In plain words:** Answers: what happens in a beam that rests on two supports, with one heavy weight on it? Use it for a plank on two blocks with one load.

- **Call:** `beams.NewSimplePoint[T Float](span, a, p T) (SimplePoint[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `span` | `T` | length | length of the beam between its supports. | Above 0, finite. |
| `a` | `T` | length | where the force acts. Measured from the left end. | From 0 up to the span (or length), finite. |
| `p` | `T` | force | the force, in force units. Positive means down. | Any finite number. |

- **Result:** a `SimplePoint[T]` value and an `error`. The value is a `Beam[T]`: call `Length`, `Reactions` and `At` on it. Types with an exact peak form also have `Extremes`. `Reactions` gives `ForceA`, `ForceB` (positive up), `MomentA` and `MomentB` (holding moments, 0 for simple supports).
- **Errors:**
  - Cause: An input is not a finite number, `span` is 0 or less, or `a` is outside the beam. The error names the input. Inputs are checked in the order of the argument list.
  - A failed call returns a non-nil `error`. `errors.Is(err, beams.ErrInvalidInput)` is true for a wrong input. `errors.As` with `*beams.InvalidInputError` gives `Name` (the wrong input) and `Reason`. A wrong slice length gives `ErrLengthMismatch`. A result that is not finite gives `ErrNoValue`.
  - Correct the input that `Name` gives, then call again.
- **Example:**

```go
b, err := beams.NewSimplePoint[float64](4, 2, 10)
if err != nil {
	panic(err)
}
fmt.Println(b.Reactions())
```

```text
{5 5 0 0} <nil>
```
- **Single precision:** use `[float32]` in place of `[float64]`. Inputs and result are `float32`.
- **Method:** Uses the standard textbook equations for a simply supported beam with one point force.

### `NewSimpleUniform`

**In plain words:** Answers: what happens in a beam on two supports when a load is spread evenly along its whole length? Use it for a floor joist that carries a floor.

- **Call:** `beams.NewSimpleUniform[T Float](span, w T) (SimpleUniform[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `span` | `T` | length | length of the beam between its supports. | Above 0, finite. |
| `w` | `T` | force per length | the load for each unit of length, in force per length. Positive means down. | Any finite number. |

- **Result:** a `SimpleUniform[T]` value and an `error`. The value is a `Beam[T]`: call `Length`, `Reactions` and `At` on it. Types with an exact peak form also have `Extremes`. `Reactions` gives `ForceA`, `ForceB` (positive up), `MomentA` and `MomentB` (holding moments, 0 for simple supports).
- **Errors:**
  - Cause: An input is not a finite number, or `span` is 0 or less. The error names the input. Inputs are checked in the order of the argument list.
  - A failed call returns a non-nil `error`. `errors.Is(err, beams.ErrInvalidInput)` is true for a wrong input. `errors.As` with `*beams.InvalidInputError` gives `Name` (the wrong input) and `Reason`. A wrong slice length gives `ErrLengthMismatch`. A result that is not finite gives `ErrNoValue`.
  - Correct the input that `Name` gives, then call again.
- **Example:**

```go
b, err := beams.NewSimpleUniform[float64](4, 5)
if err != nil {
	panic(err)
}
fmt.Println(b.Reactions())
```

```text
{10 10 0 0} <nil>
```
- **Single precision:** use `[float32]` in place of `[float64]`. Inputs and result are `float32`.
- **Method:** Uses the standard textbook equations for a simply supported beam with an even load.

### `NewSimplePartialUniform`

**In plain words:** Answers: what happens in a beam on two supports when an even load covers only a part of it? Use it for a pile of bricks that lies on a part of a plank.

- **Call:** `beams.NewSimplePartialUniform[T Float](span, a1, a2, w T) (SimplePartialUniform[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `span` | `T` | length | length of the beam between its supports. | Above 0, finite. |
| `w` | `T` | force per length | the load for each unit of length, in force per length. Positive means down. | Any finite number. |

- **Result:** a `SimplePartialUniform[T]` value and an `error`. The value is a `Beam[T]`: call `Length`, `Reactions` and `At` on it. Types with an exact peak form also have `Extremes`. `Reactions` gives `ForceA`, `ForceB` (positive up), `MomentA` and `MomentB` (holding moments, 0 for simple supports).
- **Errors:**
  - Cause: An input is not a finite number, `span` is 0 or less, a position is outside the beam, or `a2` is not greater than `a1`. The error names the input. Inputs are checked in the order of the argument list.
  - A failed call returns a non-nil `error`. `errors.Is(err, beams.ErrInvalidInput)` is true for a wrong input. `errors.As` with `*beams.InvalidInputError` gives `Name` (the wrong input) and `Reason`. A wrong slice length gives `ErrLengthMismatch`. A result that is not finite gives `ErrNoValue`.
  - Correct the input that `Name` gives, then call again.
- **Example:**

```go
b, err := beams.NewSimplePartialUniform[float64](6, 1, 4, 5)
if err != nil {
	panic(err)
}
fmt.Println(b.Reactions())
```

```text
{8.75 6.25 0 0} <nil>
```
- **Single precision:** use `[float32]` in place of `[float64]`. Inputs and result are `float32`.
- **Method:** Uses the standard textbook equations for a simply supported beam with an even load on a part of the span.

### `NewSimpleTriangular`

**In plain words:** Answers: what happens in a beam on two supports when the load grows in a straight line from zero at the left support to a peak at the right support? Use it for water that pushes on a sloping beam.

- **Call:** `beams.NewSimpleTriangular[T Float](span, w T) (SimpleTriangular[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `span` | `T` | length | length of the beam between its supports. | Above 0, finite. |
| `w` | `T` | force per length | the load at the right support, in force per length. Positive means down. It is the peak, not the average and not the total. | Any finite number. |

- **Result:** a `SimpleTriangular[T]` value and an `error`. The value is a `Beam[T]`: call `Length`, `Reactions` and `At` on it. Types with an exact peak form also have `Extremes`. `Reactions` gives `ForceA`, `ForceB` (positive up), `MomentA` and `MomentB` (holding moments, 0 for simple supports).
- **Errors:**
  - Cause: An input is not a finite number, or `span` is 0 or less. The error names the input. Inputs are checked in the order of the argument list.
  - A failed call returns a non-nil `error`. `errors.Is(err, beams.ErrInvalidInput)` is true for a wrong input. `errors.As` with `*beams.InvalidInputError` gives `Name` (the wrong input) and `Reason`. A wrong slice length gives `ErrLengthMismatch`. A result that is not finite gives `ErrNoValue`.
  - Correct the input that `Name` gives, then call again.
- **Example:**

```go
b, err := beams.NewSimpleTriangular[float64](6, 5)
if err != nil {
	panic(err)
}
fmt.Println(b.Reactions())
```

```text
{5 10 0 0} <nil>
```
- **Single precision:** use `[float32]` in place of `[float64]`. Inputs and result are `float32`.
- **Method:** Uses the standard textbook equations for a simply supported beam with a triangular load.

### `NewSimpleCouple`

**In plain words:** Answers: what happens in a beam on two supports when a pure twist (a couple) acts at one point? Use it for a bracket that twists the beam.

- **Call:** `beams.NewSimpleCouple[T Float](span, a, m T) (SimpleCouple[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `span` | `T` | length | length of the beam between its supports. | Above 0, finite. |
| `a` | `T` | length | where the couple acts. Measured from the left end. | From 0 up to the span (or length), finite. |
| `m` | `T` | force times length | the couple, in force times length. Positive means clockwise. | Any finite number. |

- **Result:** a `SimpleCouple[T]` value and an `error`. The value is a `Beam[T]`: call `Length`, `Reactions` and `At` on it. Types with an exact peak form also have `Extremes`. `Reactions` gives `ForceA`, `ForceB` (positive up), `MomentA` and `MomentB` (holding moments, 0 for simple supports).
- **Errors:**
  - Cause: An input is not a finite number, `span` is 0 or less, or `a` is outside the beam. The error names the input. Inputs are checked in the order of the argument list.
  - A failed call returns a non-nil `error`. `errors.Is(err, beams.ErrInvalidInput)` is true for a wrong input. `errors.As` with `*beams.InvalidInputError` gives `Name` (the wrong input) and `Reason`. A wrong slice length gives `ErrLengthMismatch`. A result that is not finite gives `ErrNoValue`.
  - Correct the input that `Name` gives, then call again.
- **Example:**

```go
b, err := beams.NewSimpleCouple[float64](4, 1, 8)
if err != nil {
	panic(err)
}
fmt.Println(b.Reactions())
```

```text
{-2 2 0 0} <nil>
```
- **Single precision:** use `[float32]` in place of `[float64]`. Inputs and result are `float32`.
- **Method:** Uses the standard textbook equations for a simply supported beam with one couple.

### `NewSimpleEndMoments`

**In plain words:** Answers: what happens in a beam on two supports when the two ends are pushed by given bending moments and nothing else loads the beam? Use it when a joint at each end holds a known bending moment.

- **Call:** `beams.NewSimpleEndMoments[T Float](span, ma, mb T) (SimpleEndMoments[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `span` | `T` | length | length of the beam between its supports. | Above 0, finite. |

- **Result:** a `SimpleEndMoments[T]` value and an `error`. The value is a `Beam[T]`: call `Length`, `Reactions` and `At` on it. Types with an exact peak form also have `Extremes`. `Reactions` gives `ForceA`, `ForceB` (positive up), `MomentA` and `MomentB` (holding moments, 0 for simple supports).
- **Errors:**
  - Cause: An input is not a finite number, or `span` is 0 or less. The error names the input. Inputs are checked in the order of the argument list.
  - A failed call returns a non-nil `error`. `errors.Is(err, beams.ErrInvalidInput)` is true for a wrong input. `errors.As` with `*beams.InvalidInputError` gives `Name` (the wrong input) and `Reason`. A wrong slice length gives `ErrLengthMismatch`. A result that is not finite gives `ErrNoValue`.
  - Correct the input that `Name` gives, then call again.
- **Example:**

```go
b, err := beams.NewSimpleEndMoments[float64](4, 3, 1)
if err != nil {
	panic(err)
}
fmt.Println(b.Reactions())
```

```text
{-0.5 0.5 -0 -0} <nil>
```
- **Single precision:** use `[float32]` in place of `[float64]`. Inputs and result are `float32`.
- **Method:** Uses the standard textbook equations for a simply supported beam with end moments.

### `NewCantileverPoint`

**In plain words:** Answers: what happens in a beam that is built into a wall at one end, with one weight on it? Use it for a shelf bracket with one load.

- **Call:** `beams.NewCantileverPoint[T Float](length, a, p T) (CantileverPoint[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `length` | `T` | length | length of the beam from the wall to the free end. | Above 0, finite. |
| `a` | `T` | length | where the force acts, measured from the wall (the fixed end). | From 0 up to the length, finite. |
| `p` | `T` | force | the force, in force units. Positive means down. | Any finite number. |

- **Result:** a `CantileverPoint[T]` value and an `error`. The value is a `Beam[T]`: call `Length`, `Reactions` and `At` on it. Types with an exact peak form also have `Extremes`. `Reactions` gives `ForceA`, `ForceB` (positive up), `MomentA` and `MomentB` (holding moments, 0 for simple supports).
- **Errors:**
  - Cause: An input is not a finite number, `length` is 0 or less, or `a` is outside the beam. The error names the input. Inputs are checked in the order of the argument list.
  - A failed call returns a non-nil `error`. `errors.Is(err, beams.ErrInvalidInput)` is true for a wrong input. `errors.As` with `*beams.InvalidInputError` gives `Name` (the wrong input) and `Reason`. A wrong slice length gives `ErrLengthMismatch`. A result that is not finite gives `ErrNoValue`.
  - Correct the input that `Name` gives, then call again.
- **Example:**

```go
b, err := beams.NewCantileverPoint[float64](3, 3, 10)
if err != nil {
	panic(err)
}
fmt.Println(b.Reactions())
```

```text
{10 0 -30 0} <nil>
```
- **Single precision:** use `[float32]` in place of `[float64]`. Inputs and result are `float32`.
- **Method:** Uses the standard textbook equations for a cantilever with one point force.

### `NewCantileverUniform`

**In plain words:** Answers: what happens in a beam built into a wall when an even load covers its whole length? Use it for a balcony slab that carries its own weight.

- **Call:** `beams.NewCantileverUniform[T Float](length, w T) (CantileverUniform[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `length` | `T` | length | length of the beam. | Above 0, finite. |
| `w` | `T` | force per length | the load for each unit of length, in force per length. Positive means down. | Any finite number. |

- **Result:** a `CantileverUniform[T]` value and an `error`. The value is a `Beam[T]`: call `Length`, `Reactions` and `At` on it. Types with an exact peak form also have `Extremes`. `Reactions` gives `ForceA`, `ForceB` (positive up), `MomentA` and `MomentB` (holding moments, 0 for simple supports).
- **Errors:**
  - Cause: An input is not a finite number, or `length` is 0 or less. The error names the input. Inputs are checked in the order of the argument list.
  - A failed call returns a non-nil `error`. `errors.Is(err, beams.ErrInvalidInput)` is true for a wrong input. `errors.As` with `*beams.InvalidInputError` gives `Name` (the wrong input) and `Reason`. A wrong slice length gives `ErrLengthMismatch`. A result that is not finite gives `ErrNoValue`.
  - Correct the input that `Name` gives, then call again.
- **Example:**

```go
b, err := beams.NewCantileverUniform[float64](3, 5)
if err != nil {
	panic(err)
}
fmt.Println(b.Reactions())
```

```text
{15 0 -22.5 0} <nil>
```
- **Single precision:** use `[float32]` in place of `[float64]`. Inputs and result are `float32`.
- **Method:** Uses the standard textbook equations for a cantilever with an even load.

### `NewCantileverEndCouple`

**In plain words:** Answers: what happens in a beam built into a wall when a twist (a couple) acts at the free end? Use it for a lever that you turn at its tip.

- **Call:** `beams.NewCantileverEndCouple[T Float](length, m T) (CantileverEndCouple[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `length` | `T` | length | length of the beam. | Above 0, finite. |
| `m` | `T` | force times length | the couple at the free end, in force times length. Positive means clockwise. | Any finite number. |

- **Result:** a `CantileverEndCouple[T]` value and an `error`. The value is a `Beam[T]`: call `Length`, `Reactions` and `At` on it. Types with an exact peak form also have `Extremes`. `Reactions` gives `ForceA`, `ForceB` (positive up), `MomentA` and `MomentB` (holding moments, 0 for simple supports).
- **Errors:**
  - Cause: An input is not a finite number, or `length` is 0 or less. The error names the input. Inputs are checked in the order of the argument list.
  - A failed call returns a non-nil `error`. `errors.Is(err, beams.ErrInvalidInput)` is true for a wrong input. `errors.As` with `*beams.InvalidInputError` gives `Name` (the wrong input) and `Reason`. A wrong slice length gives `ErrLengthMismatch`. A result that is not finite gives `ErrNoValue`.
  - Correct the input that `Name` gives, then call again.
- **Example:**

```go
b, err := beams.NewCantileverEndCouple[float64](3, 6)
if err != nil {
	panic(err)
}
fmt.Println(b.Reactions())
```

```text
{0 0 -6 0} <nil>
```
- **Single precision:** use `[float32]` in place of `[float64]`. Inputs and result are `float32`.
- **Method:** Uses the standard textbook equations for a cantilever with an end couple.

### `NewCantileverPartialUniform`

**In plain words:** Answers: what happens in a beam built into a wall when an even load covers only a part of it? Use it for a shelf with books on the middle part.

- **Call:** `beams.NewCantileverPartialUniform[T Float](length, a1, a2, w T) (CantileverPartialUniform[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `length` | `T` | length | length of the beam. | Above 0, finite. |
| `w` | `T` | force per length | the load for each unit of length, in force per length. Positive means down. | Any finite number. |

- **Result:** a `CantileverPartialUniform[T]` value and an `error`. The value is a `Beam[T]`: call `Length`, `Reactions` and `At` on it. Types with an exact peak form also have `Extremes`. `Reactions` gives `ForceA`, `ForceB` (positive up), `MomentA` and `MomentB` (holding moments, 0 for simple supports).
- **Errors:**
  - Cause: An input is not a finite number, `length` is 0 or less, a position is outside the beam, or `a2` is not greater than `a1`. The error names the input. Inputs are checked in the order of the argument list.
  - A failed call returns a non-nil `error`. `errors.Is(err, beams.ErrInvalidInput)` is true for a wrong input. `errors.As` with `*beams.InvalidInputError` gives `Name` (the wrong input) and `Reason`. A wrong slice length gives `ErrLengthMismatch`. A result that is not finite gives `ErrNoValue`.
  - Correct the input that `Name` gives, then call again.
- **Example:**

```go
b, err := beams.NewCantileverPartialUniform[float64](4, 1, 3, 5)
if err != nil {
	panic(err)
}
fmt.Println(b.Reactions())
```

```text
{10 0 -20 0} <nil>
```
- **Single precision:** use `[float32]` in place of `[float64]`. Inputs and result are `float32`.
- **Method:** Uses the standard textbook equations for a cantilever with an even load on a part of it.

### `NewCantileverTriangular`

**In plain words:** Answers: what happens in a beam built into a wall when the load is largest at the wall and falls in a straight line to zero at the free end? Use it for loose soil that leans on a short wall.

- **Call:** `beams.NewCantileverTriangular[T Float](length, w T) (CantileverTriangular[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `length` | `T` | length | length of the beam. | Above 0, finite. |
| `w` | `T` | force per length | the load at the wall, in force per length. Positive means down. It is the peak, not the total. | Any finite number. |

- **Result:** a `CantileverTriangular[T]` value and an `error`. The value is a `Beam[T]`: call `Length`, `Reactions` and `At` on it. Types with an exact peak form also have `Extremes`. `Reactions` gives `ForceA`, `ForceB` (positive up), `MomentA` and `MomentB` (holding moments, 0 for simple supports).
- **Errors:**
  - Cause: An input is not a finite number, or `length` is 0 or less. The error names the input. Inputs are checked in the order of the argument list.
  - A failed call returns a non-nil `error`. `errors.Is(err, beams.ErrInvalidInput)` is true for a wrong input. `errors.As` with `*beams.InvalidInputError` gives `Name` (the wrong input) and `Reason`. A wrong slice length gives `ErrLengthMismatch`. A result that is not finite gives `ErrNoValue`.
  - Correct the input that `Name` gives, then call again.
- **Example:**

```go
b, err := beams.NewCantileverTriangular[float64](4, 5)
if err != nil {
	panic(err)
}
fmt.Println(b.Reactions())
```

```text
{10 0 -13.333333333333334 0} <nil>
```
- **Single precision:** use `[float32]` in place of `[float64]`. Inputs and result are `float32`.
- **Method:** Uses the standard textbook equations for a cantilever with a triangular load.

### `NewFixedPoint`

**In plain words:** Answers: what happens in a beam that is held firmly at both ends, with one weight on it? Use it for a beam that is cast into two walls.

- **Call:** `beams.NewFixedPoint[T Float](span, a, p T) (FixedPoint[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `span` | `T` | length | length of the beam between its supports. | Above 0, finite. |
| `a` | `T` | length | where the force acts. Measured from the left end. | From 0 up to the span (or length), finite. |
| `p` | `T` | force | the force, in force units. Positive means down. | Any finite number. |

- **Result:** a `FixedPoint[T]` value and an `error`. The value is a `Beam[T]`: call `Length`, `Reactions` and `At` on it. Types with an exact peak form also have `Extremes`. `Reactions` gives `ForceA`, `ForceB` (positive up), `MomentA` and `MomentB` (holding moments, 0 for simple supports).
- **Errors:**
  - Cause: An input is not a finite number, `span` is 0 or less, or `a` is outside the beam. The error names the input. Inputs are checked in the order of the argument list.
  - A failed call returns a non-nil `error`. `errors.Is(err, beams.ErrInvalidInput)` is true for a wrong input. `errors.As` with `*beams.InvalidInputError` gives `Name` (the wrong input) and `Reason`. A wrong slice length gives `ErrLengthMismatch`. A result that is not finite gives `ErrNoValue`.
  - Correct the input that `Name` gives, then call again.
- **Example:**

```go
b, err := beams.NewFixedPoint[float64](4, 2, 10)
if err != nil {
	panic(err)
}
fmt.Println(b.Reactions())
```

```text
{5 5 -5 -5} <nil>
```
- **Single precision:** use `[float32]` in place of `[float64]`. Inputs and result are `float32`.
- **Method:** Uses the standard textbook equations for a beam fixed at both ends with one point force.

### `NewFixedUniform`

**In plain words:** Answers: what happens in a beam that is held firmly at both ends when an even load covers it? Use it for a slab that is cast into two walls.

- **Call:** `beams.NewFixedUniform[T Float](span, w T) (FixedUniform[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `span` | `T` | length | length of the beam between its supports. | Above 0, finite. |
| `w` | `T` | force per length | the load for each unit of length, in force per length. Positive means down. | Any finite number. |

- **Result:** a `FixedUniform[T]` value and an `error`. The value is a `Beam[T]`: call `Length`, `Reactions` and `At` on it. Types with an exact peak form also have `Extremes`. `Reactions` gives `ForceA`, `ForceB` (positive up), `MomentA` and `MomentB` (holding moments, 0 for simple supports).
- **Errors:**
  - Cause: An input is not a finite number, or `span` is 0 or less. The error names the input. Inputs are checked in the order of the argument list.
  - A failed call returns a non-nil `error`. `errors.Is(err, beams.ErrInvalidInput)` is true for a wrong input. `errors.As` with `*beams.InvalidInputError` gives `Name` (the wrong input) and `Reason`. A wrong slice length gives `ErrLengthMismatch`. A result that is not finite gives `ErrNoValue`.
  - Correct the input that `Name` gives, then call again.
- **Example:**

```go
b, err := beams.NewFixedUniform[float64](4, 5)
if err != nil {
	panic(err)
}
fmt.Println(b.Reactions())
```

```text
{10 10 -6.666666666666667 -6.666666666666667} <nil>
```
- **Single precision:** use `[float32]` in place of `[float64]`. Inputs and result are `float32`.
- **Method:** Uses the standard textbook equations for a beam fixed at both ends with an even load.

### `NewProppedPoint`

**In plain words:** Answers: what happens in a beam that is built into a wall at the left and rests on a support at the right, with one weight on it? Use it for a beam with a post under its far end.

- **Call:** `beams.NewProppedPoint[T Float](span, a, p T) (ProppedPoint[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `span` | `T` | length | length of the beam between its supports. | Above 0, finite. |
| `a` | `T` | length | where the force acts. Measured from the left end. | From 0 up to the span (or length), finite. |
| `p` | `T` | force | the force, in force units. Positive means down. | Any finite number. |

- **Result:** a `ProppedPoint[T]` value and an `error`. The value is a `Beam[T]`: call `Length`, `Reactions` and `At` on it. Types with an exact peak form also have `Extremes`. `Reactions` gives `ForceA`, `ForceB` (positive up), `MomentA` and `MomentB` (holding moments, 0 for simple supports).
- **Errors:**
  - Cause: An input is not a finite number, `span` is 0 or less, or `a` is outside the beam. The error names the input. Inputs are checked in the order of the argument list.
  - A failed call returns a non-nil `error`. `errors.Is(err, beams.ErrInvalidInput)` is true for a wrong input. `errors.As` with `*beams.InvalidInputError` gives `Name` (the wrong input) and `Reason`. A wrong slice length gives `ErrLengthMismatch`. A result that is not finite gives `ErrNoValue`.
  - Correct the input that `Name` gives, then call again.
- **Example:**

```go
b, err := beams.NewProppedPoint[float64](4, 2, 10)
if err != nil {
	panic(err)
}
fmt.Println(b.Reactions())
```

```text
{6.875 3.125 -7.5 0} <nil>
```
- **Single precision:** use `[float32]` in place of `[float64]`. Inputs and result are `float32`.
- **Method:** Uses the standard textbook equations for a propped cantilever with one point force.

### `NewProppedUniform`

**In plain words:** Answers: what happens in a beam that is built into a wall at the left and rests on a support at the right when an even load covers it? Use it for a floor beam with a post at one end.

- **Call:** `beams.NewProppedUniform[T Float](span, w T) (ProppedUniform[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `span` | `T` | length | length of the beam between its supports. | Above 0, finite. |
| `w` | `T` | force per length | the load for each unit of length, in force per length. Positive means down. | Any finite number. |

- **Result:** a `ProppedUniform[T]` value and an `error`. The value is a `Beam[T]`: call `Length`, `Reactions` and `At` on it. Types with an exact peak form also have `Extremes`. `Reactions` gives `ForceA`, `ForceB` (positive up), `MomentA` and `MomentB` (holding moments, 0 for simple supports).
- **Errors:**
  - Cause: An input is not a finite number, or `span` is 0 or less. The error names the input. Inputs are checked in the order of the argument list.
  - A failed call returns a non-nil `error`. `errors.Is(err, beams.ErrInvalidInput)` is true for a wrong input. `errors.As` with `*beams.InvalidInputError` gives `Name` (the wrong input) and `Reason`. A wrong slice length gives `ErrLengthMismatch`. A result that is not finite gives `ErrNoValue`.
  - Correct the input that `Name` gives, then call again.
- **Example:**

```go
b, err := beams.NewProppedUniform[float64](4, 5)
if err != nil {
	panic(err)
}
fmt.Println(b.Reactions())
```

```text
{12.5 7.5 -10 0} <nil>
```
- **Single precision:** use `[float32]` in place of `[float64]`. Inputs and result are `float32`.
- **Method:** Uses the standard textbook equations for a propped cantilever with an even load.

### `NewOverhangPoint`

**In plain words:** Answers: what happens in a beam that rests on two supports and reaches past the right one, with one weight at the tip? Use it for a diving board with a person at the end.

- **Call:** `beams.NewOverhangPoint[T Float](span, overhang, p T) (OverhangPoint[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `span` | `T` | length | length of the beam between its supports. | Above 0, finite. |
| `overhang` | `T` | length | how far the beam reaches past the right support. Above 0, finite. | It is not the total length. |
| `p` | `T` | force | the force at the tip, in force units. Positive means down. | Any finite number. |

- **Result:** a `OverhangPoint[T]` value and an `error`. The value is a `Beam[T]`: call `Length`, `Reactions` and `At` on it. Types with an exact peak form also have `Extremes`. `Reactions` gives `ForceA`, `ForceB` (positive up), `MomentA` and `MomentB` (holding moments, 0 for simple supports).
- **Errors:**
  - Cause: An input is not a finite number, `span` or `overhang` is 0 or less. The error names the input. Inputs are checked in the order of the argument list.
  - A failed call returns a non-nil `error`. `errors.Is(err, beams.ErrInvalidInput)` is true for a wrong input. `errors.As` with `*beams.InvalidInputError` gives `Name` (the wrong input) and `Reason`. A wrong slice length gives `ErrLengthMismatch`. A result that is not finite gives `ErrNoValue`.
  - Correct the input that `Name` gives, then call again.
- **Example:**

```go
b, err := beams.NewOverhangPoint[float64](4, 1, 10)
if err != nil {
	panic(err)
}
fmt.Println(b.Reactions())
```

```text
{-2.5 12.5 0 0} <nil>
```
- **Single precision:** use `[float32]` in place of `[float64]`. Inputs and result are `float32`.
- **Method:** Uses the standard textbook equations for a beam with one overhang and a force at its tip.

### `NewOverhangUniform`

**In plain words:** Answers: what happens in a beam that rests on two supports and reaches past the right one, when an even load covers the whole beam? Use it for a roof beam that sticks out over a porch.

- **Call:** `beams.NewOverhangUniform[T Float](span, overhang, w T) (OverhangUniform[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `span` | `T` | length | length of the beam between its supports. | Above 0, finite. |
| `overhang` | `T` | length | how far the beam reaches past the right support. | Above 0, finite. |
| `w` | `T` | force per length | the load for each unit of length, in force per length. Positive means down. | Any finite number. |

- **Result:** a `OverhangUniform[T]` value and an `error`. The value is a `Beam[T]`: call `Length`, `Reactions` and `At` on it. Types with an exact peak form also have `Extremes`. `Reactions` gives `ForceA`, `ForceB` (positive up), `MomentA` and `MomentB` (holding moments, 0 for simple supports).
- **Errors:**
  - Cause: An input is not a finite number, `span` or `overhang` is 0 or less. The error names the input. Inputs are checked in the order of the argument list.
  - A failed call returns a non-nil `error`. `errors.Is(err, beams.ErrInvalidInput)` is true for a wrong input. `errors.As` with `*beams.InvalidInputError` gives `Name` (the wrong input) and `Reason`. A wrong slice length gives `ErrLengthMismatch`. A result that is not finite gives `ErrNoValue`.
  - Correct the input that `Name` gives, then call again.
- **Example:**

```go
b, err := beams.NewOverhangUniform[float64](4, 1, 5)
if err != nil {
	panic(err)
}
fmt.Println(b.Reactions())
```

```text
{9.375 15.625 0 0} <nil>
```
- **Single precision:** use `[float32]` in place of `[float64]`. Inputs and result are `float32`.
- **Method:** Uses the standard textbook equations for a beam with one overhang and an even load. This type has no exact extremes, so use `search_extremes`.

### `NewLoadedBeam`

**In plain words:** Answers: what happens in a beam that carries many loads at the same time? Use it when one load type is not enough. It adds the effect of each load.

- **Call:** `beams.NewLoadedBeam[T Float](length T, supports Supports, loads []Load[T]) (LoadedBeam[T], error)`. `beams.LoadedBeamSimple(length, loads)` makes a beam on two simple supports.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `length` | `T` | length | length of the beam. | Above 0, finite. |
| `supports` | `Supports` | none | how the beam is held: `SupportsSimpleSimple`, `SupportsFixedFree` (a cantilever), `SupportsFixedFixed` or `SupportsFixedSimple` (a propped cantilever). | One of the four. |
| `loads` | `[]Load[T]` | see the load | a list of loads from `NewPointLoad(a, p)`, `NewCoupleLoad(a, m)` and `NewDistributedLoad(a1, a2, w1, w2)`. | Positions from 0 up to the length; for a distributed load `a2` is above `a1`; all finite. The list may be empty. |

- **Result:** a `LoadedBeam[T]` value and an `error`. Call `Length`, `Reactions` and `At` on it. Use `SearchExtremes` for its largest values.
- **Errors:**
  - Cause: `length` is not finite or is 0 or less; or a load number is not finite, a position is outside the beam, or a distributed load ends before it starts.
  - A failed call returns a non-nil `error`. `errors.Is(err, beams.ErrInvalidInput)` is true for a wrong input. `errors.As` with `*beams.InvalidInputError` gives `Name` (the wrong input) and `Reason`. A wrong slice length gives `ErrLengthMismatch`. A result that is not finite gives `ErrNoValue`.
  - Correct the input that `Name` gives, then call again.
- **Example:**

```go
loads := []beams.Load[float64]{beams.NewPointLoad[float64](2, 10)}
b, err := beams.NewLoadedBeam[float64](4, beams.SupportsSimpleSimple, loads)
if err != nil {
	panic(err)
}
fmt.Println(b.Reactions())
```

```text
{5 5 0 0} <nil>
```
- **Single precision:** use `[float32]` in place of `[float64]`. Inputs and result are `float32`.
- **Method:** Adds the effect of each load with the superposition rule: the effects of single loads add up.

### `InfluenceReactionA`

**In plain words:** Answers: how much of a moving weight does the left support carry? You get a number for each place of the weight. Multiply it by the weight.

- **Call:** `beams.InfluenceReactionA[T Float](span, loadX T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `span` | `T` | length | length of the simple span. | Above 0, finite. |
| `load_x` | `T` | length | where the unit force is, measured from the left support. | From 0 up to the span. |

- **Result:** `T` and an `error`. A number for one unit force. 1 means the left support carries all of it.
- **Errors:**
  - Cause: `span` is 0 or less or not finite; `load_x` is outside the span or not finite.
  - A failed call returns a non-nil `error`. `errors.Is(err, beams.ErrInvalidInput)` is true for a wrong input. `errors.As` with `*beams.InvalidInputError` gives `Name` (the wrong input) and `Reason`. A wrong slice length gives `ErrLengthMismatch`. A result that is not finite gives `ErrNoValue`.
  - Correct the input that `Name` gives, then call again.
- **Example:**

```go
fmt.Println(beams.InfluenceReactionA[float64](6, 2))
```

```text
0.6666666666666666 <nil>
```
- **Single precision:** use `[float32]` in place of `[float64]`. Inputs and result are `float32`.
- **Method:** Uses the statics of a simple span: the two supports share the force by the distance to the force.

### `InfluenceReactionB`

**In plain words:** Answers: how much of a moving weight does the right support carry? You get a number for each place of the weight. Multiply it by the weight.

- **Call:** `beams.InfluenceReactionB[T Float](span, loadX T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `span` | `T` | length | length of the simple span. | Above 0, finite. |
| `load_x` | `T` | length | where the unit force is, measured from the left support (not from the right one). | From 0 up to the span. |

- **Result:** `T` and an `error`. A number for one unit force.
- **Errors:**
  - Cause: `span` is 0 or less or not finite; `load_x` is outside the span or not finite.
  - A failed call returns a non-nil `error`. `errors.Is(err, beams.ErrInvalidInput)` is true for a wrong input. `errors.As` with `*beams.InvalidInputError` gives `Name` (the wrong input) and `Reason`. A wrong slice length gives `ErrLengthMismatch`. A result that is not finite gives `ErrNoValue`.
  - Correct the input that `Name` gives, then call again.
- **Example:**

```go
fmt.Println(beams.InfluenceReactionB[float64](6, 2))
```

```text
0.3333333333333333 <nil>
```
- **Single precision:** use `[float32]` in place of `[float64]`. Inputs and result are `float32`.
- **Method:** Uses the statics of a simple span: the two supports share the force by the distance to the force.

### `InfluenceShear`

**In plain words:** Answers: how much shear (the sideways cutting force) does a moving weight cause at one chosen section of the beam? Multiply the result by the weight.

- **Call:** `beams.InfluenceShear[T Float](span, section, loadX T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `span` | `T` | length | length of the simple span. | Above 0, finite. |
| `section` | `T` | length | the place that you look at, measured from the left support. | From 0 up to the span. |
| `load_x` | `T` | length | where the unit force is, measured from the left support. From 0 up to the span. | Give `section` first, then `load_x`. |

- **Result:** `T` and an `error`. The shear at the section for one unit force.
- **Errors:**
  - Cause: `span` is 0 or less or not finite; `section` or `load_x` is outside the span or not finite.
  - A failed call returns a non-nil `error`. `errors.Is(err, beams.ErrInvalidInput)` is true for a wrong input. `errors.As` with `*beams.InvalidInputError` gives `Name` (the wrong input) and `Reason`. A wrong slice length gives `ErrLengthMismatch`. A result that is not finite gives `ErrNoValue`.
  - Correct the input that `Name` gives, then call again.
- **Example:**

```go
fmt.Println(beams.InfluenceShear[float64](6, 3, 2))
```

```text
-0.3333333333333333 <nil>
```
- **Single precision:** use `[float32]` in place of `[float64]`. Inputs and result are `float32`.
- **Method:** Uses the statics of a simple span: the shear is the left support force, less the unit force when it is left of the section.

### `InfluenceMoment`

**In plain words:** Answers: how much bending moment does a moving weight cause at one chosen section of the beam? Multiply the result by the weight.

- **Call:** `beams.InfluenceMoment[T Float](span, section, loadX T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `span` | `T` | length | length of the simple span. | Above 0, finite. |
| `section` | `T` | length | the place that you look at, measured from the left support. | From 0 up to the span. |
| `load_x` | `T` | length | where the unit force is, measured from the left support. From 0 up to the span. | Give `section` first, then `load_x`. |

- **Result:** `T` and an `error`. The bending moment at the section for one unit force, in length units.
- **Errors:**
  - Cause: `span` is 0 or less or not finite; `section` or `load_x` is outside the span or not finite.
  - A failed call returns a non-nil `error`. `errors.Is(err, beams.ErrInvalidInput)` is true for a wrong input. `errors.As` with `*beams.InvalidInputError` gives `Name` (the wrong input) and `Reason`. A wrong slice length gives `ErrLengthMismatch`. A result that is not finite gives `ErrNoValue`.
  - Correct the input that `Name` gives, then call again.
- **Example:**

```go
fmt.Println(beams.InfluenceMoment[float64](6, 3, 2))
```

```text
1 <nil>
```
- **Single precision:** use `[float32]` in place of `[float64]`. Inputs and result are `float32`.
- **Method:** Uses the statics of a simple span: the moment is the moment of the forces on one side of the section.

### `MovingMaxMomentAt`

**In plain words:** Answers: what is the largest bending moment at one chosen section when a train of wheel loads drives over a beam? Use it to check one place of a bridge.

- **Call:** `beams.MovingMaxMomentAt[T Float](span, section T, axles, spacings []T) (MovingMoment[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `span` | `T` | length | length of the simple span. | Above 0, finite. |
| `section` | `T` | length | the place that you look at, measured from the left support. | From 0 up to the span. |
| `axles` | `[]T` | force | the forces of the axles, front axle first. At least one axle. | Each is 0 or more, finite. |
| `spacings` | `[]T` | length | the distances between neighbouring axles. One fewer than the axles. Each is above 0, finite. | They are not positions. |

- **Result:** `MovingMoment[T]` and an `error`. Fields: `Value` (the largest moment), `Section` (its place), `Front` (the place of the first axle). A `MovingMoment` with the largest `value`, the `section` and the position of the first axle (`front`).
- **Errors:**
  - Cause: An input is not valid or the train is empty; the number of spacings is not one fewer than the axles (a length mismatch error); or the result is not finite.
  - A failed call returns a non-nil `error`. `errors.Is(err, beams.ErrInvalidInput)` is true for a wrong input. `errors.As` with `*beams.InvalidInputError` gives `Name` (the wrong input) and `Reason`. A wrong slice length gives `ErrLengthMismatch`. A result that is not finite gives `ErrNoValue`.
  - Correct the input that `Name` gives, then call again.
- **Example:**

```go
fmt.Println(beams.MovingMaxMomentAt[float64](20, 5, []float64{10, 10}, []float64{2}))
```

```text
{70 5 7} <nil>
```
- **Single precision:** use `[float32]` in place of `[float64]`. Inputs and result are `float32`.
- **Method:** Tries the train at the places where an axle is at the section or at a support, and keeps the largest moment.

### `MovingMaxMoment`

**In plain words:** Answers: what is the largest bending moment anywhere in the beam when a train of wheel loads drives over it, and where is it? The answer is not always at the middle.

- **Call:** `beams.MovingMaxMoment[T Float](span T, axles, spacings []T) (MovingMoment[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `span` | `T` | length | length of the simple span. | Above 0, finite. |
| `axles` | `[]T` | force | the forces of the axles, front axle first. At least one axle. | Each is 0 or more, finite. |
| `spacings` | `[]T` | length | the distances between neighbouring axles. One fewer than the axles. Each is above 0, finite. | They are not positions. |

- **Result:** `MovingMoment[T]` and an `error`. Fields: `Value` (the largest moment), `Section` (its place), `Front` (the place of the first axle). A `MovingMoment` with the largest `value`, its `section` and the position of the first axle (`front`).
- **Errors:**
  - Cause: An input is not valid or the train is empty; the number of spacings is not one fewer than the axles (a length mismatch error); or the result is not finite.
  - A failed call returns a non-nil `error`. `errors.Is(err, beams.ErrInvalidInput)` is true for a wrong input. `errors.As` with `*beams.InvalidInputError` gives `Name` (the wrong input) and `Reason`. A wrong slice length gives `ErrLengthMismatch`. A result that is not finite gives `ErrNoValue`.
  - Correct the input that `Name` gives, then call again.
- **Example:**

```go
fmt.Println(beams.MovingMaxMoment[float64](20, []float64{10, 10}, []float64{2}))
```

```text
{90.25 10.5 10.5} <nil>
```
- **Single precision:** use `[float32]` in place of `[float64]`. Inputs and result are `float32`.
- **Method:** Searches the places of the train that can give the largest moment and keeps the largest one.

### `ContinuousSpanEnds`

**In plain words:** Answers: what bending moments and shear forces act at the supports of a beam that lies over three or more supports? Use it for a floor beam that rests on several walls.

- **Call:** `beams.ContinuousSpanEnds[T Float](spans []SpanLoad[T]) ([]SpanEnds[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `spans` | `[]SpanLoad[T]` | none | a slice with one `SpanLoad[T]` for each span. A `SpanLoad` has `Length`, `W` (even load for each unit of length, positive down), `P` (one point force, positive down, 0 for none) and `A` (where `P` acts, from the left support of that span). The outer two supports are simple. | At least one span; `Length` above 0; `A` from 0 up to `Length`; all finite. |

- **Result:** `[]SpanEnds[T]` and an `error`. One value for each span, in order. Fields: `MomentLeft`, `MomentRight`, `ShearLeft` and `ShearRight` of one span. One `SpanEnds` for each span: bending moments and shear forces at its left and right ends.
- **Errors:**
  - Cause: The list is empty; a length is 0 or less; a number is not finite; `a` is outside its span; or a result is not finite.
  - A failed call returns a non-nil `error`. `errors.Is(err, beams.ErrInvalidInput)` is true for a wrong input. `errors.As` with `*beams.InvalidInputError` gives `Name` (the wrong input) and `Reason`. A wrong slice length gives `ErrLengthMismatch`. A result that is not finite gives `ErrNoValue`.
  - Correct the input that `Name` gives, then call again.
- **Example:**

```go
fmt.Println(beams.ContinuousSpanEnds([]beams.SpanLoad[float64]{{Length: 3, W: 2}, {Length: 3, W: 2}}))
```

```text
[{0 -2.25 2.25 -3.75} {-2.25 0 3.75 -2.25}] <nil>
```
- **Single precision:** use `[float32]` in place of `[float64]`. Inputs and result are `float32`.
- **Method:** Uses the three-moment equation: a set of equations that links the moments at neighbouring supports.

### `ContinuousAt`

**In plain words:** Answers: what are shear, moment, slope and deflection at one place of a beam over several supports?

- **Call:** `beams.ContinuousAt[T Float](spans []SpanLoad[T], span int, x, e, i T) (Response[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `spans` | `[]SpanLoad[T]` | none | a slice with one `SpanLoad[T]` for each span. A `SpanLoad` has `Length`, `W` (even load for each unit of length, positive down), `P` (one point force, positive down, 0 for none) and `A` (where `P` acts, from the left support of that span). The outer two supports are simple. | At least one span; `Length` above 0; `A` from 0 up to `Length`; all finite. |
| `span` | `int` | length | the number of the span, counted from 0. | none |
| `x` | `T` | length | the place, measured from the left support of that span. | From 0 up to its length. |
| `e` | `T` | force per length squared | modulus of elasticity of the material (its stiffness). | Above 0, finite. |
| `i` | `T` | length to the fourth power | second moment of area of the cross section (how stiff its shape is). Use units that match the loads and lengths. | Above 0, finite. |

- **Result:** `Response[T]` and an `error`. Fields: `Shear`, `Moment`, `Slope` (in radians) and `Deflection`. A `Response` with `shear`, `moment`, `slope` and `deflection`.
- **Errors:**
  - Cause: The spans are not valid (as for `continuous_span_ends`); `span` is not below the number of spans; `x` is outside the span; or `e` or `i` is not above 0 or not finite.
  - A failed call returns a non-nil `error`. `errors.Is(err, beams.ErrInvalidInput)` is true for a wrong input. `errors.As` with `*beams.InvalidInputError` gives `Name` (the wrong input) and `Reason`. A wrong slice length gives `ErrLengthMismatch`. A result that is not finite gives `ErrNoValue`.
  - Correct the input that `Name` gives, then call again.
- **Example:**

```go
fmt.Println(beams.ContinuousAt([]beams.SpanLoad[float64]{{Length: 3, W: 2}, {Length: 3, W: 2}}, 0, 1.5, 210e6, 8e-5))
```

```text
{-0.75 1.125 1.6741071428571426e-05 -5.022321428571428e-05} <nil>
```
- **Single precision:** use `[float32]` in place of `[float64]`. Inputs and result are `float32`.
- **Method:** Solves the three-moment equation for all spans, then adds the effect of the loads on the chosen span.

### `SearchExtremes`

**In plain words:** Answers: where is the bending moment largest, and where does the beam bend most? Use it for a beam type that has no exact answer.

- **Call:** `beams.SearchExtremes[T Float](beam Beam[T], e, i T, couples []T) (Extremes[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `beam` | `Beam[T]` | none | any beam value of this library. | none |
| `e` | `T` | force per length squared | modulus of elasticity (stiffness of the material). | Above 0, finite. |
| `i` | `T` | length to the fourth power | second moment of area (stiffness of the cross-section shape). | Above 0, finite. |
| `couples` | `[]T` | length | the positions of all couples on the beam, each from 0 up to the length of the beam. Use an empty list when there are none. | If you leave one out, the search can miss a peak. |

- **Result:** `Extremes[T]` and an `error`. Fields: `Moment` and `Deflection`, each an `Extreme[T]` with `Value` and `X` (its place). An `Extremes` value: the largest moment and the largest deflection, each with its position.
- **Errors:**
  - Cause: `e` or `i` is not above 0 or not finite; a couple position is outside the beam; the beam gives an error; or a result is not finite.
  - A failed call returns a non-nil `error`. `errors.Is(err, beams.ErrInvalidInput)` is true for a wrong input. `errors.As` with `*beams.InvalidInputError` gives `Name` (the wrong input) and `Reason`. A wrong slice length gives `ErrLengthMismatch`. A result that is not finite gives `ErrNoValue`.
  - Correct the input that `Name` gives, then call again.
- **Example:**

```go
b, err := beams.NewSimpleUniform[float64](6, 10)
if err != nil {
	panic(err)
}
fmt.Println(beams.SearchExtremes[float64](b, 210e6, 8e-5, nil))
```

```text
{{45 2.9999999999999996} {-0.010044642857142856 2.9999999999999996}} <nil>
```
- **Single precision:** use `[float32]` in place of `[float64]`. Inputs and result are `float32`.
- **Method:** Looks at many points of the beam and refines the best ones. It can miss two peaks very close together.

### `Length`

**In plain words:** Answers: how long is this beam? The positions that you can ask about run from 0 up to this length.

- **Call:** `b.Length() T`, where `b` is a beam value from a `New...` constructor. `Extremes` is on the types that have an exact peak form.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `b` | `Beam[T]` | none | the beam value. | Made by a checked constructor. |

- **Result:** `T`. The total length, in your length unit.
- **Errors:** none. `Length` returns no `error`.
- **Example:**

```go
b, err := beams.NewSimpleUniform[float64](4, 5)
if err != nil {
	panic(err)
}
fmt.Println(b.Length())
```

```text
4
```
- **Single precision:** use `[float32]` in place of `[float64]`. Inputs and result are `float32`.
- **Method:** Returns the length that you gave when you made the beam.

### `Reactions`

**In plain words:** Answers: how hard does each support push or hold the beam? Use it to size a post or a bolt.

- **Call:** `b.Reactions() (Reactions[T], error)`, where `b` is a beam value from a `New...` constructor. `Extremes` is on the types that have an exact peak form.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `b` | `Beam[T]` | none | the beam value. | Made by a checked constructor. |

- **Result:** `Reactions[T]` and an `error`. Fields: `ForceA`, `ForceB` (positive up), `MomentA` and `MomentB` (holding moments, 0 for simple supports). A `Reactions` value: `force_a` and `force_b` (positive means up) and `moment_a` and `moment_b` (the holding moments of fixed ends; 0 for simple supports).
- **Errors:**
  - Cause: A result is not finite in the number type (a no-value error).
  - A failed call returns a non-nil `error`. `errors.Is(err, beams.ErrInvalidInput)` is true for a wrong input. `errors.As` with `*beams.InvalidInputError` gives `Name` (the wrong input) and `Reason`. A wrong slice length gives `ErrLengthMismatch`. A result that is not finite gives `ErrNoValue`.
  - Correct the input that `Name` gives, then call again.
- **Example:**

```go
b, err := beams.NewSimpleUniform[float64](4, 5)
if err != nil {
	panic(err)
}
fmt.Println(b.Reactions())
```

```text
{10 10 0 0} <nil>
```
- **Single precision:** use `[float32]` in place of `[float64]`. Inputs and result are `float32`.
- **Method:** Uses the statics of the beam and the textbook equations of its type.

### `At`

**In plain words:** Answers: what are shear, bending moment, slope and deflection at one place of the beam? Use it to draw a diagram.

- **Call:** `b.At(x, e, i T) (Response[T], error)`, where `b` is a beam value from a `New...` constructor. `Extremes` is on the types that have an exact peak form.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `b` | `Beam[T]` | none | the beam value. | Made by a checked constructor. |
| `x` | `T` | length | the place, from 0 up to the length of the beam, finite. | none |
| `e` | `T` | force per length squared | modulus of elasticity (stiffness of the material). | Above 0, finite. |
| `i` | `T` | length to the fourth power | second moment of area (stiffness of the cross-section shape). | Above 0, finite. |

- **Result:** `Response[T]` and an `error`. Fields: `Shear`, `Moment`, `Slope` (in radians) and `Deflection`. A `Response` with `shear`, `moment`, `slope` (in radians) and `deflection`. A downward load gives a negative deflection.
- **Errors:**
  - Cause: `x` is outside the beam or not finite; `e` or `i` is not above 0 or not finite; or a result is not finite.
  - A failed call returns a non-nil `error`. `errors.Is(err, beams.ErrInvalidInput)` is true for a wrong input. `errors.As` with `*beams.InvalidInputError` gives `Name` (the wrong input) and `Reason`. A wrong slice length gives `ErrLengthMismatch`. A result that is not finite gives `ErrNoValue`.
  - Correct the input that `Name` gives, then call again.
- **Example:**

```go
b, err := beams.NewSimpleUniform[float64](4, 5)
if err != nil {
	panic(err)
}
fmt.Println(b.At(2, 210e6, 8e-5))
```

```text
{0 10 -0 -0.000992063492063492} <nil>
```
- **Single precision:** use `[float32]` in place of `[float64]`. Inputs and result are `float32`.
- **Method:** Evaluates the textbook equations of the beam type at `x`.

### `Extremes`

**In plain words:** Answers: what is the largest bending moment, and the largest bend, of this beam, and where are they? Types that have an exact form give it directly.

- **Call:** `b.Extremes(e, i T) (Extremes[T], error)`, where `b` is a beam value from a `New...` constructor. `Extremes` is on the types that have an exact peak form.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `b` | `Beam[T]` | none | the beam value. | Made by a checked constructor. |
| `e` | `T` | force per length squared | modulus of elasticity. | Above 0, finite. |
| `i` | `T` | length to the fourth power | second moment of area. | Above 0, finite. |

- **Result:** `Extremes[T]` and an `error`. Fields: `Moment` and `Deflection`, each an `Extreme[T]` with `Value` and `X` (its place). An `Extremes` value: the largest moment and the largest deflection, each with its position `x`.
- **Errors:**
  - Cause: `e` or `i` is not above 0 or not finite; or a result is not finite.
  - A failed call returns a non-nil `error`. `errors.Is(err, beams.ErrInvalidInput)` is true for a wrong input. `errors.As` with `*beams.InvalidInputError` gives `Name` (the wrong input) and `Reason`. A wrong slice length gives `ErrLengthMismatch`. A result that is not finite gives `ErrNoValue`.
  - Correct the input that `Name` gives, then call again.
- **Example:**

```go
b, err := beams.NewSimpleUniform[float64](4, 5)
if err != nil {
	panic(err)
}
fmt.Println(b.Extremes(210e6, 8e-5))
```

```text
{{10 2} {-0.000992063492063492 2}} <nil>
```
- **Single precision:** use `[float32]` in place of `[float64]`. Inputs and result are `float32`.
- **Method:** Uses the exact textbook equations for the peak of that beam type. Types without this method use `search_extremes`.

---

## Errors

A function returns a result and an `error`. A successful call returns `nil`.

- `ErrInvalidInput`: an input is not valid (not finite, out of its range, or in the wrong place). The type is `*InvalidInputError`, with the fields `Name` (the input) and `Reason`.
- `ErrLengthMismatch`: a slice has the wrong length. The type is `*LengthMismatchError`, with the fields `Name`, `Expected` and `Found`.
- `ErrNoValue`: a result cannot be shown as a finite number. The type is `*NoValueError`, with the field `Reason`.

Test the kind with `errors.Is(err, beams.ErrInvalidInput)`. Read the fields with `errors.As(err, &target)`, where `target` is a `*beams.InvalidInputError`. Both work through `%w` wrapping. The error texts are:

```text
invalid input {name}: {reason}
slice {name} has length {found}, needed is {expected}
no value: {reason}
```

## Number types

- Every function takes a type parameter `T`. `T` is `float32`, `float64` or a named type with one of them as its base.
- Use one set of units for all inputs. Metres and kilonewtons are a good choice. The library has no units.
- Positions are measured from the left end. Loads that act down are positive. Reactions up are positive. A sagging moment is positive. A deflection up is positive, so a downward load gives a negative deflection. A slope is in radians and is positive when it turns counterclockwise. A couple is positive when it turns clockwise.
- The constant `Version` holds the version of the Rust crate that the package follows.

## Accuracy

The results were compared with reference results from an 80-digit calculation, with exact rational statics and with coarse finite differences.
The reference data holds 5,489 rows for `float64` and 5,374 rows for `float32`, with 396 expected-error rows for each type.
The largest error is 1.135 for `float64` and 1.123 for `float32`, in units of machine epsilon times the size of the result. These values were measured on that data. They are not global limits.
The Go `math` functions are not the `libm` functions of the Rust crate, so a result can differ from the Rust result in the last bits.

Not in this language: ExactNumber, Fraction, influence_reaction_a_batch, influence_reaction_b_batch, influence_shear_batch, influence_moment_batch, BatchError, batch_kernel

The batch functions are in the Rust library only.

### InfluenceDeflection

**In plain words:** Answers: how far does the beam bend at one chosen section when a moving weight stands at a given place? Multiply the result by the weight.

Give span, section, load position, E and I in that order. Span, E and I must be positive; positions must be inside the span. All inputs must be finite.

### InfluenceSlope

**In plain words:** Answers: how much is the beam tilted at one chosen section when a moving weight stands at a given place? Multiply the result by the weight.

Give span, section, load position, E and I in that order. Span, E and I must be positive; positions must be inside the span. All inputs must be finite.

### BeamCheck

**In plain words:** Answers: what do the supports carry, how large is the shear, where and how large are the moment and the deflection, and how large is the bending stress? One call gives one record, so you do not select and join small functions.

Call `beams.BeamCheck[float64](length, caseKind, a, load, e, i, extremeFibre)`.
The result has `Reactions`, `LargestShear`, `Extremes`, `Stress`, `SpanRatio` and
`HasSpanRatio`. When deflection is zero, `HasSpanRatio` is false. Use `[float32]`
for single precision. Errors follow the other Go functions.

Case codes 0 through 7 are simple point, simple uniform, cantilever point,
cantilever uniform, fixed point, fixed uniform, propped point and propped uniform.
`a` is the point position (ignored for uniform cases); `load` is point force or
load per length. Length, `e`, `i` and fibre distance must be positive and finite.
Use one consistent unit system.

## Release notes

Newest first. Only changes that a Go user can see are listed. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-beams/blob/main/CHANGELOG.md).

- **Released:** the Go module `ricemath.com/beams` v0.1.2 has the same beam functions as the Rust crate, in `float32` and `float64`. Install it with `go get ricemath.com/beams@v0.1.2`, or build it from a checkout, as the Install section shows.
- The functions follow the Rust crate release 0.1.0 (2026-12-07) and release 0.1.1 (2026-12-08). Release 0.1.1 changed no function and no result.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-beams/issues).

See [Numbers with an uncertainty](https://github.com/ricemath/ricemath-beams/blob/main/docs/guide/numbers-with-an-uncertainty.md) for plain and uncertain calls,
`near_limit` warnings, unavailable outputs and correlated inputs.

## Technical notes

- The tag of a release is `go/vX.Y.Z`, for example `go/v0.1.1`. A v0 version makes no promise of stability. The changelog of the module is [go/CHANGELOG.md](https://github.com/ricemath/ricemath-beams/blob/main/go/CHANGELOG.md).
- The package follows the steps of the Rust functions. The test files replay the fixture rows of the repository. Each row must meet its tolerance `abs(result - oracle) <= k * eps * scale`.
- The full table of Rust and Go names, the sign rules and the cgo package are in [docs/go.md](https://github.com/ricemath/ricemath-beams/blob/main/docs/go.md).
- Install notes for the module are in [go/INSTALL.md](https://github.com/ricemath/ricemath-beams/blob/main/go/INSTALL.md). Rules for changes are in [go/CONTRIBUTING.md](https://github.com/ricemath/ricemath-beams/blob/main/go/CONTRIBUTING.md).
- Reference: https://pkg.go.dev/ricemath.com/beams
- The module is licensed MIT OR Apache-2.0. See [LICENSE-MIT](https://github.com/ricemath/ricemath-beams/blob/main/go/LICENSE-MIT) and [LICENSE-APACHE](https://github.com/ricemath/ricemath-beams/blob/main/go/LICENSE-APACHE).


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-beams/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-beams/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
