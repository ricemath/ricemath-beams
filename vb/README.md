# ricemath-beams for Visual Basic

**Languages:** [Rust](https://github.com/ricemath/ricemath-beams/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-beams/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-beams/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-beams/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-beams/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-beams/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-beams/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-beams/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-beams/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-beams/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-beams/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-beams/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-beams/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-beams/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-beams/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-beams/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-beams/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-beams/blob/main/cobol/README.md)

A beam is a long, stiff bar that carries weight, like a joist under a floor or a shelf on a wall. When a weight sits on a beam, the beam bends a little. This library tells you how much it bends and how hard the beam and its supports work. You give it the length of the beam, how it is held and what weight it carries. It gives back numbers that you can check against a limit. Engineers, builders, students and design programs use it. For example, give it a 4 metre beam on two supports with a weight of 10 kilonewtons in the middle (a kilonewton is a force of about 100 kilograms of weight). It answers that each support carries 5 kilonewtons.

This page is for VB.NET with .NET 10 or newer. Visual Basic calls the .NET assembly `RiceMath.Beams` of the C# package; there is no second package. VBA in Office is not covered here: for Excel, use [the Excel page](https://github.com/ricemath/ricemath-beams/blob/main/docs/excel.md).

## What it does

Each function calls the C function of the same name through the assembly `RiceMath.Beams`. The functions are shared (static) functions of the class `BeamMath` in the namespace `RiceMath.Beams`. Each function has a form with `Single` values and a form with `Measured` values (a value and a standard deviation) that share the name of the plain form. A function that the library rejects throws a `BeamsException`.

## Install

The package is not on NuGet. Build the C library from this repository, and add a project reference to the C# project. Run these commands from the root of a copy of this repository:

```sh
cargo build --release -p ricemath-beams-capi
dotnet add reference /path/to/ricemath-beams/csharp/src/RiceMath.Beams.csproj
```

Run `dotnet add reference` in the folder of your own VB.NET project. The reference is a project reference to `csharp/src/RiceMath.Beams.csproj`. Set the environment variable `RICEMATH_BEAMS_LIB` to the full path of the C library, for example `$PWD/target/release/libricemath_beams_capi.so` (the file is `.dylib` on macOS and `ricemath_beams_capi.dll` on Windows).

## Complete example

Save this as `Program.vb` of a console project with the project reference, and run it.

```vb
{EXAMPLE}```

Output:

```text
{OUTPUT}```

## How to read an error

A call that the library rejects throws a `BeamsException`. The program goes on when you catch it. `Kind` is a value of the enum `ErrorKind`: `InvalidInput`, `LengthMismatch`, `NoValue`, `NullPointer`, `Panic`, `UnknownError`, `Unavailable` or `NonFinite`. `Field` is the name of the input that was rejected, and `Reason` tells why. The other properties are `ArgumentPosition`, `Set`, `Expected`, `Found`, `Index`, `ExpectedValue` and `FoundValue`. The number `Set` tells which numeric properties are valid: expected=1, found=2, index=4, expected value=8 and found value=16. The complete example shows a handled error.

## How to read a result with a standard deviation

Give each input as `New Measured(value, stdDev)`. The standard deviation has the unit of its input. `Measured.Exact(x)` is an exact input. The result is an `Uncertain`: `Value` is the best number, `StdDev` is its standard deviation (the same unit as the value), `Gradient` holds the partial derivatives of the result for each input, and `Warnings` is the note. A warning `near_limit` means that the result is valid, but an input is close to the edge of its range. When `IsAvailable` is `False`, a jump is near the input values: `Value` and `StdDev` throw a `BeamsException` of kind `Unavailable`, and `Reason` tells why. Always read the note: a call with a warning still gives a result. The `Propagate` functions take lists of values and standard deviations, and a row-major correlation matrix or nothing.

## Visual Basic functions

Each function name below is a shared function of `BeamMath`. The `Single` form and the `Measured` form share the line of the plain form. The table gives the inputs with their units and the result with its unit. For the details of each function, see [the C# page](https://github.com/ricemath/ricemath-beams/blob/main/csharp/README.md).

| Function | Inputs with units | Result with unit |
|---|---|---|
| `Reactions()`, `ReactionsPropagate()` | beam (lengths in length units, forces in force units, moments in force times length) | `ForceA`, `ForceB` support forces (force units), `MomentA`, `MomentB` support moments (force times length) |
| `At()`, `AtPropagate()` | beam; place `x` (length); `e` (force per area); `i` (length to the fourth power) | `Shear` (force), `Moment` (force times length), `Slope` (radians), `Deflection` (length) |
| `Extremes()`, `ExtremesPropagate()` | beam; `e`; `i` | `MomentValue` (force times length), `MomentX` (length), `DeflectionValue` (length), `DeflectionX` (length) |
| `SearchExtremes()` | beam; `e`; `i`; `couples` end moments (force times length) | same fields as `Extremes` |
| `LoadedReactions()` | loaded beam: length, support code, list of loads | same fields as `Reactions` |
| `LoadedAt()` | loaded beam; place `x`; `e`; `i` | same fields as `At` |
| `LoadedExtremes()` | loaded beam; `e`; `i` | same fields as `Extremes` |
| `InfluenceReactionA()`, `InfluenceReactionAPropagate()` | `span` (length); `loadX` place of the moving weight (length) | left support force for a weight of 1 (no unit; multiply by the weight) |
| `InfluenceReactionB()`, `InfluenceReactionBPropagate()` | `span`; `loadX` (length) | right support force for a weight of 1 (no unit) |
| `InfluenceShear()`, `InfluenceShearPropagate()` | `span`; `Section` (length); `loadX` (length) | shear at the section for a weight of 1 (no unit) |
| `InfluenceMoment()`, `InfluenceMomentPropagate()` | `span`; `Section`; `loadX` (lengths) | bending moment at the section for a weight of 1 (length) |
| `InfluenceDeflection()`, `InfluenceDeflectionPropagate()` | `span`; `Section`; `loadX` (lengths); `e` (force per area); `i` (length to the fourth power) | deflection at the section for a weight of 1 (length per force) |
| `InfluenceSlope()`, `InfluenceSlopePropagate()` | `span`; `Section`; `loadX` (lengths); `e`; `i` | slope at the section for a weight of 1 (radians per force) |
| `StiffnessSolve()` | list of 1 to 16 `StiffnessSpan` (length, `e`, `i`, loads); list of n+1 node codes (0 free, 1 pinned, 2 fixed) | one `SpanSolution` for each span: `ForceA`, `ForceB` (force), `MomentA`, `MomentB` (force times length), `DeflectionA`, `DeflectionB` (length), `SlopeA`, `SlopeB` (radians) |
| `StiffnessAt()` | spans; node codes; span index (from 0); place `x` in that span (length) | same fields as `At` |
| `MovingMaxMomentAt()` | `span`; `Section` (lengths); `axles` weights (force); `spacings` between axles (length) | `Value` (force times length), `Section` (length), `Front` place of the front axle (length) |
| `MovingMaxMoment()` | `span`; `axles` (force); `spacings` (length) | same fields as `MovingMaxMomentAt` |
| `ContinuousSpanEnds()` | list of 1 to 16 `SpanLoad` (length, even load `w` as force per length, point force `p`, its place `a`) | one `SpanEnds` for each span: `MomentLeft`, `MomentRight` (force times length), `ShearLeft`, `ShearRight` (force) |
| `ContinuousAt()` | spans; span index; place `x`; `e`; `i` | same fields as `At` |
| `ContinuousExtremes()` | spans; `e`; `i` | one `BeamExtremes` for each span |
| `KindName()`, `Version()` | a beam kind; none for `Version()` | the name of the kind as text; the version of the C library as text |

## Release notes

This is the first release of the Visual Basic page. It adds the example and the test program in the `vb/` folder. They call the C# assembly, so the functions of the C# package are the functions of this page.

## Source

The source is in the folder [vb](https://github.com/ricemath/ricemath-beams/tree/main/vb) of the repository.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-beams/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-beams/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
