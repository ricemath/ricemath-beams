# ricemath-beams for C# and .NET

**Languages:** [Rust](https://github.com/ricemath/ricemath-beams/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-beams/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-beams/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-beams/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-beams/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-beams/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-beams/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-beams/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-beams/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-beams/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-beams/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-beams/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-beams/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-beams/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-beams/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-beams/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-beams/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-beams/blob/main/cobol/README.md)

A beam is a long, stiff bar that carries weight, like a joist under a floor or a shelf on a wall. When a weight sits on a beam, the beam bends a little. This library tells you how much it bends and how hard the beam and its supports work. You give it the length of the beam, how it is held and what weight it carries. It gives back numbers that you can check against a limit.

Use .NET 10 or later on a 64-bit Linux, macOS or Windows system. The assembly is `RiceMath.Beams`. It calls the C library `ricemath_beams_capi` and needs no other package.

Source and issues: https://github.com/ricemath/ricemath-beams/tree/main/csharp

## Install

```sh
dotnet add package RiceMath.Beams --version 0.2.0
```

If the registry does not have this version, build it from the source. Run these commands from the root of a copy of this repository:

```sh
cargo build --release -p ricemath-beams-capi
dotnet build csharp/src/RiceMath.Beams.csproj
dotnet add reference /path/to/ricemath-beams/csharp/src/RiceMath.Beams.csproj
export RICEMATH_BEAMS_LIB="$PWD/target/release/libricemath_beams_capi.so"
```

Run `dotnet add reference` in the folder of your own project. The environment variable `RICEMATH_BEAMS_LIB` names the full path of the C library (`libricemath_beams_capi.dylib` on macOS, `ricemath_beams_capi.dll` on Windows).

The package holds the C library, so with the package you install nothing else.

The package has the C library in `runtimes/<rid>/native/` for these platforms: `linux-x64`, `linux-arm64`, `osx-x64`, `osx-arm64` and `win-x64`. No other platform has a file in the package.

Without the package: add `RiceMath.Beams.dll` to your project. Put the C library next to it in `runtimes/<rid>/native/`, for example `runtimes/linux-x64/native/libricemath_beams_capi.so`. Or set the environment variable `RICEMATH_BEAMS_LIB` to the full path of the file. The library looks first at that variable, then at the `runtimes` folder, then in the system search path. If it finds nothing, it throws a `DllNotFoundException` that names `RICEMATH_BEAMS_LIB` and the file name it expects: `libricemath_beams_capi.so` (Linux), `libricemath_beams_capi.dylib` (macOS) or `ricemath_beams_capi.dll` (Windows).

## Complete example

```csharp
using RiceMath.Beams;

var beam = new Beam(BeamKind.SimplePoint, 4.0, 2.0, 10.0, 0.0);
var reactions = BeamMath.Reactions(beam);
Console.WriteLine($"left {reactions.ForceA} kN, right {reactions.ForceB} kN");
try
{
    BeamMath.InfluenceReactionA(4.0, -1.0);
}
catch (BeamsException ex)
{
    Console.WriteLine($"{ex.Kind}: {ex.Field}: {ex.Reason}");
}
```

Output:

```text
left 5 kN, right 5 kN
InvalidInput: load_x: must be finite and inside the beam
```

The same assembly works from F#:

```fsharp
open RiceMath.Beams

let beam = Beam(BeamKind.SimplePoint, 4.0, 2.0, 10.0, 0.0)
let r = BeamMath.Reactions(beam)
printfn "left %g kN, right %g kN" r.ForceA r.ForceB
```

And from Visual Basic:

```vb
Imports RiceMath.Beams

Module Example
    Sub Main()
        Dim beam As New Beam(BeamKind.SimplePoint, 4.0, 2.0, 10.0, 0.0)
        Dim r = BeamMath.Reactions(beam)
        Console.WriteLine("left " & r.ForceA & " kN, right " & r.ForceB & " kN")
    End Sub
End Module
```

## Inputs and results

Use one set of units. Lengths, positions and deflections have length units; forces and shear have force units; moments have force times length units. `w` has force per length units, `e` has force per area units, and `i` has length to the fourth power units. Slope is in radians. A positive load is down, a positive support force is up, a positive moment sags, and a positive deflection is up.

All functions are static methods of `BeamMath`. Where the library has a `float` form, the method has an overload with `float` numbers and the types that end in `F32`, such as `BeamF32` and `BeamReactionsF32`. A slice is a `ReadOnlySpan<double>` or `ReadOnlySpan<float>`; a list of loads is a `ReadOnlySpan<Load>`. `Beam(kind, Arg0, Arg1, Arg2, Arg3)` and `Load(kind, Arg0, Arg1, Arg2, Arg3)` hold the numbers in the order of the table below. Fill unused numbers with zero. The results are `readonly record struct` values: `BeamReactions` (`ForceA`, `ForceB`, `MomentA`, `MomentB`), `BeamResponse` (`Shear`, `Moment`, `Slope`, `Deflection`), `BeamExtremes` (`MomentValue`, `MomentX`, `DeflectionValue`, `DeflectionX`), `MovingMoment` (`Value`, `Section`, `Front`), `SpanEnds` (`MomentLeft`, `MomentRight`, `ShearLeft`, `ShearRight`) and `SpanSolution` (`ForceA`, `ForceB`, `MomentA`, `MomentB`, `DeflectionA`, `SlopeA`, `DeflectionB`, `SlopeB`).

| BeamKind | Arg0, Arg1, Arg2, Arg3 (unused trailing values are zero) |
|---|---|
| SimplePoint | span, a, p |
| SimpleUniform | span, w |
| SimplePartialUniform | span, a1, a2, w |
| SimpleTriangular | span, w |
| SimpleCouple | span, a, m |
| SimpleEndMoments | span, ma, mb |
| CantileverPoint | length, a, p |
| CantileverUniform | length, w |
| CantileverEndCouple | length, m |
| CantileverPartialUniform | length, a1, a2, w |
| CantileverTriangular | length, w |
| FixedPoint | span, a, p |
| FixedUniform | span, w |
| ProppedPoint | span, a, p |
| ProppedUniform | span, w |
| OverhangPoint | span, overhang, p |
| OverhangUniform | span, overhang, w |

A `Load` has the kind `LoadKind.Point` (`a, p`), `LoadKind.Couple` (`a, m`) or `LoadKind.Distributed` (`a1, a2, w1, w2`). `SupportCode` is `SimpleSimple`, `FixedFree`, `FixedFixed` or `FixedSimple`. `NodeSupport` is `Free`, `Pinned` or `Fixed`; a beam of n spans needs n+1 node supports. Continuous and stiffness methods accept 1 to 16 spans. Span indices start at zero. Calls may run in several threads.

## Errors

A call that the library rejects throws `BeamsException`. Its `Kind` is an `ErrorKind`: `InvalidInput`, `LengthMismatch`, `NoValue`, `NullPointer`, `Panic` or `UnknownError`. `Field` names the input and `Reason` says why. `Set` is a mask that tells which numeric fields are valid: `Expected` is 1, `Found` is 2, `Index` is 4, `ExpectedValue` is 8 and `FoundValue` is 16. `ArgumentPosition` is the zero-based place of the argument in the C function, or -1. The message holds the kind, the field and the reason. The process goes on after the exception. The complete example shows a handled error. The library has no callback, so no exception crosses a C call.

## Functions that are not methods

These functions of the C header are not methods, because the exception carries their information:

- `rm_beams_error_kind` is not a method: `BeamsException.Kind` gives the error kind.
- `rm_beams_error_kind_name` is not a method: `ErrorKind` has the name of each kind.
- `rm_beams_status_name` is not a method: `ErrorKind` has the name of each kind.

Every other function of the header has a method of the same name in PascalCase, for example `rm_beams_loaded_at` is `BeamMath.LoadedAt`. `rm_beams_version` is `BeamMath.Version` and `rm_beams_kind_name` is `BeamMath.KindName`.

## Function guide

The beam names below select the kind in `Beam`. Methods use PascalCase
in C#, for example `moving_max_moment` is `BeamMath.MovingMaxMoment`.

### SimplePoint

**In plain words:** Answers: what happens in a beam that rests on two supports, with one heavy weight on it? Use it for a plank on two blocks with one load.

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `a`: where the force acts. Measured from the left end. From 0 up to the span (or length), finite.
- `p`: the force, in force units. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value. Use `Reactions`, `At` and `Extremes` on it.

**It fails when:** It gives an error when an input is not a finite number, `span` is 0 or less, or `a` is outside the beam. The error names the input. Inputs are checked in the order of the argument list.

**Method:** Uses the standard textbook equations for a simply supported beam with one point force.

### SimpleUniform

**In plain words:** Answers: what happens in a beam on two supports when a load is spread evenly along its whole length? Use it for a floor joist that carries a floor.

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `w`: the load for each unit of length, in force per length. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value. Use `Reactions`, `At` and `Extremes` on it.

**It fails when:** It gives an error when an input is not a finite number, or `span` is 0 or less. The error names the input. Inputs are checked in the order of the argument list.

**Method:** Uses the standard textbook equations for a simply supported beam with an even load.

### SimplePartialUniform

**In plain words:** Answers: what happens in a beam on two supports when an even load covers only a part of it? Use it for a pile of bricks that lies on a part of a plank.

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `a1` and `a2`: where the load starts and ends, measured from the left end. They must satisfy 0 <= a1 < a2 <= span. Finite.
- `w`: the load for each unit of length, in force per length. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value. Use `Reactions`, `At` and `Extremes` on it.

**It fails when:** It gives an error when an input is not a finite number, `span` is 0 or less, a position is outside the beam, or `a2` is not greater than `a1`. The error names the input. Inputs are checked in the order of the argument list.

**Method:** Uses the standard textbook equations for a simply supported beam with an even load on a part of the span.

### SimpleTriangular

**In plain words:** Answers: what happens in a beam on two supports when the load grows in a straight line from zero at the left support to a peak at the right support? Use it for water that pushes on a sloping beam.

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `w`: the load at the right support, in force per length. Positive means down. It is the peak, not the average and not the total. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value. Use `Reactions`, `At` and `Extremes` on it.

**It fails when:** It gives an error when an input is not a finite number, or `span` is 0 or less. The error names the input. Inputs are checked in the order of the argument list.

**Method:** Uses the standard textbook equations for a simply supported beam with a triangular load.

### SimpleCouple

**In plain words:** Answers: what happens in a beam on two supports when a pure twist (a couple) acts at one point? Use it for a bracket that twists the beam.

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `a`: where the couple acts. Measured from the left end. From 0 up to the span (or length), finite.
- `m`: the couple, in force times length. Positive means clockwise. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value. Use `Reactions`, `At` and `Extremes` on it.

**It fails when:** It gives an error when an input is not a finite number, `span` is 0 or less, or `a` is outside the beam. The error names the input. Inputs are checked in the order of the argument list.

**Method:** Uses the standard textbook equations for a simply supported beam with one couple.

### SimpleEndMoments

**In plain words:** Answers: what happens in a beam on two supports when the two ends are pushed by given bending moments and nothing else loads the beam? Use it when a joint at each end holds a known bending moment.

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `ma` and `mb`: the bending moments at the left and right end, in force times length. Positive means the beam sags. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value. Use `Reactions`, `At` and `Extremes` on it.

**It fails when:** It gives an error when an input is not a finite number, or `span` is 0 or less. The error names the input. Inputs are checked in the order of the argument list.

**Method:** Uses the standard textbook equations for a simply supported beam with end moments.

### CantileverPoint

**In plain words:** Answers: what happens in a beam that is built into a wall at one end, with one weight on it? Use it for a shelf bracket with one load.

**Inputs:**
- `length`: length of the beam from the wall to the free end. Above 0, finite.
- `a`: where the force acts, measured from the wall (the fixed end). From 0 up to the length, finite.
- `p`: the force, in force units. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value. Use `Reactions`, `At` and `Extremes` on it.

**It fails when:** It gives an error when an input is not a finite number, `length` is 0 or less, or `a` is outside the beam. The error names the input. Inputs are checked in the order of the argument list.

**Method:** Uses the standard textbook equations for a cantilever with one point force.

### CantileverUniform

**In plain words:** Answers: what happens in a beam built into a wall when an even load covers its whole length? Use it for a balcony slab that carries its own weight.

**Inputs:**
- `length`: length of the beam. Above 0, finite.
- `w`: the load for each unit of length, in force per length. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value. Use `Reactions`, `At` and `Extremes` on it.

**It fails when:** It gives an error when an input is not a finite number, or `length` is 0 or less. The error names the input. Inputs are checked in the order of the argument list.

**Method:** Uses the standard textbook equations for a cantilever with an even load.

### CantileverEndCouple

**In plain words:** Answers: what happens in a beam built into a wall when a twist (a couple) acts at the free end? Use it for a lever that you turn at its tip.

**Inputs:**
- `length`: length of the beam. Above 0, finite.
- `m`: the couple at the free end, in force times length. Positive means clockwise. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value. Use `Reactions`, `At` and `Extremes` on it.

**It fails when:** It gives an error when an input is not a finite number, or `length` is 0 or less. The error names the input. Inputs are checked in the order of the argument list.

**Method:** Uses the standard textbook equations for a cantilever with an end couple.

### CantileverPartialUniform

**In plain words:** Answers: what happens in a beam built into a wall when an even load covers only a part of it? Use it for a shelf with books on the middle part.

**Inputs:**
- `length`: length of the beam. Above 0, finite.
- `a1` and `a2`: where the load starts and ends, measured from the wall. They must satisfy 0 <= a1 < a2 <= length. `a2` is a position, not a width. Finite.
- `w`: the load for each unit of length, in force per length. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value. Use `Reactions`, `At` and `Extremes` on it.

**It fails when:** It gives an error when an input is not a finite number, `length` is 0 or less, a position is outside the beam, or `a2` is not greater than `a1`. The error names the input. Inputs are checked in the order of the argument list.

**Method:** Uses the standard textbook equations for a cantilever with an even load on a part of it.

### CantileverTriangular

**In plain words:** Answers: what happens in a beam built into a wall when the load is largest at the wall and falls in a straight line to zero at the free end? Use it for loose soil that leans on a short wall.

**Inputs:**
- `length`: length of the beam. Above 0, finite.
- `w`: the load at the wall, in force per length. Positive means down. It is the peak, not the total. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value. Use `Reactions`, `At` and `Extremes` on it.

**It fails when:** It gives an error when an input is not a finite number, or `length` is 0 or less. The error names the input. Inputs are checked in the order of the argument list.

**Method:** Uses the standard textbook equations for a cantilever with a triangular load.

### FixedPoint

**In plain words:** Answers: what happens in a beam that is held firmly at both ends, with one weight on it? Use it for a beam that is cast into two walls.

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `a`: where the force acts. Measured from the left end. From 0 up to the span (or length), finite.
- `p`: the force, in force units. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value. Use `Reactions`, `At` and `Extremes` on it.

**It fails when:** It gives an error when an input is not a finite number, `span` is 0 or less, or `a` is outside the beam. The error names the input. Inputs are checked in the order of the argument list.

**Method:** Uses the standard textbook equations for a beam fixed at both ends with one point force.

### FixedUniform

**In plain words:** Answers: what happens in a beam that is held firmly at both ends when an even load covers it? Use it for a slab that is cast into two walls.

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `w`: the load for each unit of length, in force per length. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value. Use `Reactions`, `At` and `Extremes` on it.

**It fails when:** It gives an error when an input is not a finite number, or `span` is 0 or less. The error names the input. Inputs are checked in the order of the argument list.

**Method:** Uses the standard textbook equations for a beam fixed at both ends with an even load.

### ProppedPoint

**In plain words:** Answers: what happens in a beam that is built into a wall at the left and rests on a support at the right, with one weight on it? Use it for a beam with a post under its far end.

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `a`: where the force acts. Measured from the left end. From 0 up to the span (or length), finite.
- `p`: the force, in force units. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value. Use `Reactions`, `At` and `Extremes` on it.

**It fails when:** It gives an error when an input is not a finite number, `span` is 0 or less, or `a` is outside the beam. The error names the input. Inputs are checked in the order of the argument list.

**Method:** Uses the standard textbook equations for a propped cantilever with one point force.

### ProppedUniform

**In plain words:** Answers: what happens in a beam that is built into a wall at the left and rests on a support at the right when an even load covers it? Use it for a floor beam with a post at one end.

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `w`: the load for each unit of length, in force per length. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value. Use `Reactions`, `At` and `Extremes` on it.

**It fails when:** It gives an error when an input is not a finite number, or `span` is 0 or less. The error names the input. Inputs are checked in the order of the argument list.

**Method:** Uses the standard textbook equations for a propped cantilever with an even load.

### OverhangPoint

**In plain words:** Answers: what happens in a beam that rests on two supports and reaches past the right one, with one weight at the tip? Use it for a diving board with a person at the end.

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `overhang`: how far the beam reaches past the right support. Above 0, finite. It is not the total length.
- `p`: the force at the tip, in force units. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value. Use `Reactions`, `At` and `Extremes` on it.

**It fails when:** It gives an error when an input is not a finite number, `span` or `overhang` is 0 or less. The error names the input. Inputs are checked in the order of the argument list.

**Method:** Uses the standard textbook equations for a beam with one overhang and a force at its tip.

### OverhangUniform

**In plain words:** Answers: what happens in a beam that rests on two supports and reaches past the right one, when an even load covers the whole beam? Use it for a roof beam that sticks out over a porch.

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `overhang`: how far the beam reaches past the right support. Above 0, finite.
- `w`: the load for each unit of length, in force per length. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value. Use `Reactions`, `At` and `Extremes` on it.

**It fails when:** It gives an error when an input is not a finite number, `span` or `overhang` is 0 or less. The error names the input. Inputs are checked in the order of the argument list.

**Method:** Uses the standard textbook equations for a beam with one overhang and an even load. This type has no exact extremes, so use `SearchExtremes`.

### LoadedBeam

**In plain words:** Answers: what happens in a beam that carries many loads at the same time? Use it when one load type is not enough. It adds the effect of each load.

**Inputs:**
- `length`: length of the beam. Above 0, finite.
- `supports` (only for `LoadedBeam::new`): how the beam is held. One of `SimpleSimple` (two simple supports), `FixedFree` (a cantilever), `FixedFixed` (fixed at both ends) or `FixedSimple` (a propped cantilever).
- `loads`: a list of loads. Each one is a `Point` (force and position), a `Couple` (twist and position) or a `Distributed` load (start, end and the load at each of them). All positions are from 0 up to the length. For a `Distributed` load the end must be above the start. All numbers are finite. The list may be empty.
- Use one set of units for all inputs, for example metres and kilonewtons. `LoadedBeam::simple(length, loads)` makes a beam on two simple supports.

**Result:** Call `LoadedReactions`, `LoadedAt` or `LoadedExtremes` with the length, the support code and a span of loads. Use `SearchExtremes` for its largest values.

**It fails when:** It gives an error when `length` is not finite or is 0 or less; or a load number is not finite, a position is outside the beam, or a distributed load ends before it starts.

**Method:** Adds the effect of each load with the superposition rule: the effects of single loads add up.

### InfluenceReactionA

**In plain words:** Answers: how much of a moving weight does the left support carry? You get a number for each place of the weight. Multiply it by the weight.

**Inputs:**
- `span`: length of the simple span. Above 0, finite.
- `load_x`: where the unit force is, measured from the left support. From 0 up to the span.

**Result:** A number for one unit force. 1 means the left support carries all of it.

**It fails when:** It gives an error when `span` is 0 or less or not finite; `load_x` is outside the span or not finite.

**Method:** Uses the statics of a simple span: the two supports share the force by the distance to the force.

### InfluenceReactionB

**In plain words:** Answers: how much of a moving weight does the right support carry? You get a number for each place of the weight. Multiply it by the weight.

**Inputs:**
- `span`: length of the simple span. Above 0, finite.
- `load_x`: where the unit force is, measured from the left support (not from the right one). From 0 up to the span.

**Result:** A number for one unit force.

**It fails when:** It gives an error when `span` is 0 or less or not finite; `load_x` is outside the span or not finite.

**Method:** Uses the statics of a simple span: the two supports share the force by the distance to the force.

### InfluenceShear

**In plain words:** Answers: how much shear (the sideways cutting force) does a moving weight cause at one chosen section of the beam? Multiply the result by the weight.

**Inputs:**
- `span`: length of the simple span. Above 0, finite.
- `section`: the place that you look at, measured from the left support. From 0 up to the span.
- `load_x`: where the unit force is, measured from the left support. From 0 up to the span. Give `section` first, then `load_x`.

**Result:** The shear at the section for one unit force.

**It fails when:** It gives an error when `span` is 0 or less or not finite; `section` or `load_x` is outside the span or not finite.

**Method:** Uses the statics of a simple span: the shear is the left support force, less the unit force when it is left of the section.

### InfluenceMoment

**In plain words:** Answers: how much bending moment does a moving weight cause at one chosen section of the beam? Multiply the result by the weight.

**Inputs:**
- `span`: length of the simple span. Above 0, finite.
- `section`: the place that you look at, measured from the left support. From 0 up to the span.
- `load_x`: where the unit force is, measured from the left support. From 0 up to the span. Give `section` first, then `load_x`.

**Result:** The bending moment at the section for one unit force, in length units.

**It fails when:** It gives an error when `span` is 0 or less or not finite; `section` or `load_x` is outside the span or not finite.

**Method:** Uses the statics of a simple span: the moment is the moment of the forces on one side of the section.

### MovingMaxMomentAt

**In plain words:** Answers: what is the largest bending moment at one chosen section when a train of wheel loads drives over a beam? Use it to check one place of a bridge.

**Inputs:**
- `span`: length of the simple span. Above 0, finite.
- `section`: the place that you look at, measured from the left support. From 0 up to the span.
- `axles`: the forces of the axles, front axle first. At least one axle. Each is 0 or more, finite.
- `spacings`: the distances between neighbouring axles. One fewer than the axles. Each is above 0, finite. They are not positions.

**Result:** A `MovingMoment` with the largest `value`, the `section` and the position of the first axle (`front`).

**It fails when:** It gives an error when an input is not valid or the train is empty; the number of spacings is not one fewer than the axles (a length mismatch error); or the result is not finite.

**Method:** Tries the train at the places where an axle is at the section or at a support, and keeps the largest moment.

### MovingMaxMoment

**In plain words:** Answers: what is the largest bending moment anywhere in the beam when a train of wheel loads drives over it, and where is it? The answer is not always at the middle.

**Inputs:**
- `span`: length of the simple span. Above 0, finite.
- `axles`: the forces of the axles, front axle first. At least one axle. Each is 0 or more, finite.
- `spacings`: the distances between neighbouring axles. One fewer than the axles. Each is above 0, finite. They are not positions.

**Result:** A `MovingMoment` with the largest `value`, its `section` and the position of the first axle (`front`).

**It fails when:** It gives an error when an input is not valid or the train is empty; the number of spacings is not one fewer than the axles (a length mismatch error); or the result is not finite.

**Method:** Searches the places of the train that can give the largest moment and keeps the largest one.

### ContinuousSpanEnds

**In plain words:** Answers: what bending moments and shear forces act at the supports of a beam that lies over three or more supports? Use it for a floor beam that rests on several walls.

**Inputs:**
- `spans`: a fixed-size list with one `SpanLoad` for each span. A `SpanLoad` has `length` (above 0), `w` (even load for each unit of length, positive down), `p` (one point force, positive down, 0 for none) and `a` (where `p` acts, from the left support of that span, from 0 up to `length`). All finite. The outer two supports are simple. There must be at least one span.
- Prefer `f64`: long spans can overflow `f32`.

**Result:** One `SpanEnds` for each span: bending moments and shear forces at its left and right ends.

**It fails when:** It gives an error when the list is empty; a length is 0 or less; a number is not finite; `a` is outside its span; or a result is not finite.

**Method:** Uses the three-moment equation: a set of equations that links the moments at neighbouring supports.

### ContinuousAt

**In plain words:** Answers: what are shear, moment, slope and deflection at one place of a beam over several supports?

**Inputs:**
- `spans`: a fixed-size list with one `SpanLoad` for each span. A `SpanLoad` has `length` (above 0), `w` (even load for each unit of length, positive down), `p` (one point force, positive down, 0 for none) and `a` (where `p` acts, from the left support of that span, from 0 up to `length`). All finite. The outer two supports are simple. There must be at least one span.
- `span`: the number of the span, counted from 0.
- `x`: the place, measured from the left support of that span. From 0 up to its length.
- `e`: modulus of elasticity of the material (its stiffness). Above 0, finite.
- `i`: second moment of area of the cross section (how stiff its shape is). Above 0, finite. Use units that match the loads and lengths.

**Result:** A `Response` with `shear`, `moment`, `slope` and `deflection`.

**It fails when:** It gives an error when the spans are not valid (as for `continuous_span_ends`); `span` is not below the number of spans; `x` is outside the span; or `e` or `i` is not above 0 or not finite.

**Method:** Solves the three-moment equation for all spans, then adds the effect of the loads on the chosen span.

### SearchExtremes

**In plain words:** Answers: where is the bending moment largest, and where does the beam bend most? Use it for a beam type that has no exact answer.

**Inputs:**
- `beam`: any beam value of this library.
- `e`: modulus of elasticity (stiffness of the material). Above 0, finite.
- `i`: second moment of area (stiffness of the cross-section shape). Above 0, finite.
- `couples`: the positions of all couples on the beam, each from 0 up to the length of the beam. Use an empty list when there are none. If you leave one out, the search can miss a peak.

**Result:** An `Extremes` value: the largest moment and the largest deflection, each with its position.

**It fails when:** It gives an error when `e` or `i` is not above 0 or not finite; a couple position is outside the beam; the beam gives an error; or a result is not finite.

**Method:** Looks at many points of the beam and refines the best ones. It can miss two peaks very close together.

### Reactions

**In plain words:** Answers: how hard does each support push or hold the beam? Use it to size a post or a bolt.

**Inputs:**
- No inputs besides the beam.

**Result:** A `Reactions` value: `force_a` and `force_b` (positive means up) and `moment_a` and `moment_b` (the holding moments of fixed ends; 0 for simple supports).

**It fails when:** It gives an error when a result is not finite in the number type (a no-value error).

**Method:** Uses the statics of the beam and the textbook equations of its type.

### At

**In plain words:** Answers: what are shear, bending moment, slope and deflection at one place of the beam? Use it to draw a diagram.

**Inputs:**
- `x`: the place, from 0 up to the length of the beam, finite.
- `e`: modulus of elasticity (stiffness of the material). Above 0, finite.
- `i`: second moment of area (stiffness of the cross-section shape). Above 0, finite.

**Result:** A `Response` with `shear`, `moment`, `slope` (in radians) and `deflection`. A downward load gives a negative deflection.

**It fails when:** It gives an error when `x` is outside the beam or not finite; `e` or `i` is not above 0 or not finite; or a result is not finite.

**Method:** Evaluates the textbook equations of the beam type at `x`.

### Extremes

**In plain words:** Answers: what is the largest bending moment, and the largest bend, of this beam, and where are they? Types that have an exact form give it directly.

**Inputs:**
- `e`: modulus of elasticity. Above 0, finite.
- `i`: second moment of area. Above 0, finite.

**Result:** An `Extremes` value: the largest moment and the largest deflection, each with its position `x`.

**It fails when:** It gives an error when `e` or `i` is not above 0 or not finite; or a result is not finite.

**Method:** Uses the exact textbook equations for the peak of that beam type. Types without this method use `SearchExtremes`.

Not in this language: ExactNumber, Fraction, BatchError, batch_kernel, influence_moment_batch, influence_reaction_a_batch, influence_reaction_b_batch, influence_shear_batch, length

These Rust-only items have no function in the C header. For batch work, call
an influence method for each item. The total beam length is supplied by the caller.

### BeamCheck

**In plain words:** Answers: what do the supports carry, how large is the shear, where and how large are the moment and the deflection, and how large is the bending stress? One call gives one record, so you do not select and join small functions.

**Inputs:**
- `length`: length of the beam. Above 0, finite.
- `kind`: a `BeamCase`: `SimplePoint`, `SimpleUniform`, `CantileverPoint`, `CantileverUniform`, `FixedPoint`, `FixedUniform`, `ProppedPoint` or `ProppedUniform`.
- `a`: where the force acts, from 0 up to `length`. Ignored for a uniform case.
- `load`: the force `p` of a point case or the load `w` of a uniform case. Positive means down.
- `e`: modulus of elasticity. Above 0, finite.
- `i`: second moment of area. Above 0, finite.
- `extremeFibre`: distance from the neutral axis to the outer edge. Above 0, finite.

**Result:** A `BeamCheckResult` (`BeamCheckResultF32` for `float`): `ForceA`, `ForceB`, `MomentA`, `MomentB`, `LargestShear`, `MomentValue`, `MomentX`, `DeflectionValue`, `DeflectionX`, `Stress` and `SpanRatio`, which is `null` when the deflection is 0.

**It fails when:** It throws `BeamsException` when an input is not finite or is outside its limits (the error names the argument in `Field`), or a result is not finite.

**Method:** Joins the single functions of this library; no formula is written twice. Plain numbers only. A caller with measured inputs uses the measured beam types (`new_u`, `reactions_u`, `extremes_u`) where the language has them.

### InfluenceDeflection

**In plain words:** Answers: how far does the beam bend at one chosen section when a moving weight stands at a given place? Multiply the result by the weight.

Give span, section, load position, E and I in that order. Span, E and I must be positive; positions must be inside the span. All inputs must be finite.

### InfluenceSlope

**In plain words:** Answers: how much is the beam tilted at one chosen section when a moving weight stands at a given place? Multiply the result by the weight.

Give span, section, load position, E and I in that order. Span, E and I must be positive; positions must be inside the span. All inputs must be finite.

## Numbers with an uncertainty

Plain calls do not change: the same signatures, the same results to the last bit, no new argument and no new dependency. A method of the same name also accepts a `Measured` (a value and its standard deviation) for each input, in the order of the plain method. `Measured.Exact(x)` is an exact input. The value of an uncertain result has the same bits as the plain result.

For single precision, use `MeasuredF32`, `MeasuredBeamF32` and the `UncertainF32` result in the same way. The lower-level `Propagate` methods also take `ReadOnlySpan<float>`.

```csharp
// plain call
var plain = BeamMath.Reactions(new Beam(BeamKind.SimpleUniform, 6.0, 3.0, 0.0, 0.0));
// uncertain call: span 6.0 +/- 0.02, w 3.0 +/- 0.1
var measured = BeamMath.Reactions(new MeasuredBeam(BeamKind.SimpleUniform, new Measured(6.0, 0.02), new Measured(3.0, 0.1)));
Console.WriteLine(measured.ForceA);
```

The output is:

```text
9 +/- 0.3014962686336267
```

A result is an `Uncertain` with `Value`, `StdDev`, `Gradient` (the partial derivatives, in the order of the inputs), `Warnings` and `IsAvailable`. An output with a jump near the nominal point is not available: `IsAvailable` is false, `Reason` says why, and `Value` and `StdDev` throw `BeamsException` of the kind `Unavailable`. A standard deviation that is negative, infinite or NaN throws `BeamsException` with `Field` equal to `std_dev`.

A warning near_limit means that the nominal value plus or minus 2 standard deviations of an input leaves its range. The result is complete and `Warnings` names the input; `ToString` shows it:

```text
0.09999999999999964 +/- 0.14054581103682884 (near_limit: a)
```

This output comes from a point load at 3.95 +/- 0.05 on a span of 4.0 +/- 0.05.

The lower-level methods with the ending `Propagate` (for example `BeamMath.ReactionsPropagate`) take spans of values and standard deviations, and an optional row-major correlation matrix; an empty matrix is the identity. They call the `_propagate` functions of the C library.

## Release notes

Version 0.1.2: C# and .NET bindings for every function of the C library, with both precisions, general stiffness, continuous beams, moving loads and influence lines.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-beams/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-beams/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

C number forms use their own language task:

- `rm_beams_influence_deflection_i64` is not a method: the forms of this language come with its own task.
- `rm_beams_influence_deflection_ratio` is not a method: the forms of this language come with its own task.
- `rm_beams_influence_moment_i64` is not a method: the forms of this language come with its own task.
- `rm_beams_influence_moment_ratio` is not a method: the forms of this language come with its own task.
- `rm_beams_influence_reaction_a_i64` is not a method: the forms of this language come with its own task.
- `rm_beams_influence_reaction_a_ratio` is not a method: the forms of this language come with its own task.
- `rm_beams_influence_reaction_b_i64` is not a method: the forms of this language come with its own task.
- `rm_beams_influence_reaction_b_ratio` is not a method: the forms of this language come with its own task.
- `rm_beams_influence_shear_i64` is not a method: the forms of this language come with its own task.
- `rm_beams_influence_shear_ratio` is not a method: the forms of this language come with its own task.
- `rm_beams_influence_slope_i64` is not a method: the forms of this language come with its own task.
- `rm_beams_influence_slope_ratio` is not a method: the forms of this language come with its own task.
