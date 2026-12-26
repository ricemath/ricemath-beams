# ricemath-beams for Java

**Languages:** [Rust](https://github.com/ricemath/ricemath-beams/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-beams/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-beams/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-beams/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-beams/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-beams/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-beams/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-beams/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-beams/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-beams/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-beams/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-beams/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-beams/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-beams/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-beams/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-beams/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-beams/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-beams/blob/main/cobol/README.md)

A beam is a long, stiff bar that carries weight, like a joist under a floor or a shelf on a wall. When a weight sits on a beam, the beam bends a little. This library tells you how much it bends and how hard the beam and its supports work. You give it the length of the beam, how it is held and what weight it carries. It gives back numbers that you can check against a limit. Engineers, builders, students and design programs use it. For example, give it a 4 metre beam on two supports with a weight of 10 kilonewtons in the middle (a kilonewton is a force of about 100 kilograms of weight). It answers that each support carries 5 kilonewtons.

Use Java 22 or later on a 64-bit Linux, macOS or Windows system. The package is
`com.ricemath.beams`. It uses the Java Foreign Function and Memory API. It needs
no JNI code and no other Java package.

## Install

The package is not on Maven Central yet. Until then, build it from the source. Run these commands from the root of a copy of this repository:

```sh
cargo build --release -p ricemath-beams-capi
mkdir -p target/java-main
javac --release 22 -d target/java-main java/src/main/java/com/ricemath/beams/*.java
jar --create --file target/ricemath-beams.jar -C target/java-main .
```

The jar from these steps has no C library inside. Start Java with the system property `ricemath.beams.lib` set to the full path of the C library, for example `-Dricemath.beams.lib=$PWD/target/release/libricemath_beams_capi.so` (the file is `.dylib` on macOS and `ricemath_beams_capi.dll` on Windows). The steps for the example below use this property.

When the package is on Maven Central, this command installs it:

Maven:

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-beams</artifactId>
  <version>0.1.2</version>
</dependency>
```

Gradle:

```gradle
implementation("com.ricemath:ricemath-beams:0.1.2")
```

The jar from Maven Central includes the C library; there is no native library to install.

A jar from Maven Central supports these platforms:

| System | CPU | Jar directory |
|---|---|---|
| Linux (glibc) | x86-64 | `native/linux-x86_64/` |
| Linux (glibc) | ARM64 | `native/linux-aarch64/` |
| macOS | Intel x86-64 | `native/macos-x86_64/` |
| macOS | Apple Silicon ARM64 | `native/macos-aarch64/` |
| Windows | x86-64 | `native/windows-x86_64/` |

Always start Java with `--enable-native-access=ALL-UNNAMED`. The loader copies
its platform's library to a private temporary folder. It unloads and removes
that copy and the folder when the process exits normally. Forced termination
can leave the folder behind.

To use a separate C library, set `-Dricemath.beams.lib` to its full path, or set
`RICEMATH_BEAMS_LIB`. The property takes precedence over the environment,
then the loader checks the jar. A failed explicit path gives an error. A missing
jar platform gives an error that names the platform and `ricemath.beams.lib`.
Windows ARM64 and Linux musl need a matching separate C library.

To build a jar for this machine from the sources, run the project gate. It writes
`target/ricemath-beams.jar`. A Maven build uses any platform libraries staged
under `java/src/main/resources/native/`.

## Complete example

Save this as `Example.java`:

```java
import com.ricemath.beams.Beams;
import com.ricemath.beams.BeamsException;

public class Example {
    public static void main(String[] args) {
        var beam = new Beams.Beam(0, 4.0, 2.0, 10.0, 0.0);
        var result = Beams.reactions(beam);
        System.out.println("left " + result.forceA() + " kN, right " + result.forceB() + " kN");
        try {
            Beams.influenceReactionA(4.0, -1.0);
        } catch (BeamsException ex) {
            System.out.println(ex.kind() + ": " + ex.detail().field() + ": " + ex.detail().reason());
        }
    }
}
```

Compile and run it on Linux:

```sh
javac --release 22 -cp target/ricemath-beams.jar Example.java
java --enable-native-access=ALL-UNNAMED -Dricemath.beams.lib=$PWD/target/release/libricemath_beams_capi.so -cp target/ricemath-beams.jar:. Example
```

Output:

```text
left 5.0 kN, right 5.0 kN
INVALID_INPUT: load_x: must be finite and inside the beam
```

## Inputs and results

Use one set of units. Lengths, positions and deflections have length units;
forces and shear have force units; moments have force times length units.
`w` has force per length units, `e` has force per area units, and `i` has
length to the fourth power units. Slope is in radians. A positive load is down,
a positive support force is up, a positive moment sags, and a positive deflection is up.

`Beam(kind, a0, a1, a2, a3)` and `Load(kind, a0, a1, a2, a3)` hold constructor
arguments in the order listed below. Fill unused arguments with zero. Construction
stores values; the computing method checks them. `BeamF32`, `LoadF32`,
`LoadedBeamF32`, `SpanLoadF32` and `StiffnessSpanF32` use `float`.
The corresponding method overload takes `float` arguments and `float[]` slices.
Result records with `F32` in their names contain `float` fields; other records contain `double`.
Arrays of loads are copied when stored and returned. No native memory survives a computing call.
Calls may run in several threads. Do not change an input slice while a call copies it.

Beam kinds and constructor order:

| kind | name | a0, a1, a2, a3 (unused trailing values are zero) |
|---|---|---|
| 0 | SimplePoint | span, a, p |
| 1 | SimpleUniform | span, w |
| 2 | SimplePartialUniform | span, a1, a2, w |
| 3 | SimpleTriangular | span, w |
| 4 | SimpleCouple | span, a, m |
| 5 | SimpleEndMoments | span, ma, mb |
| 6 | CantileverPoint | length, a, p |
| 7 | CantileverUniform | length, w |
| 8 | CantileverEndCouple | length, m |
| 9 | CantileverPartialUniform | length, a1, a2, w |
| 10 | CantileverTriangular | length, w |
| 11 | FixedPoint | span, a, p |
| 12 | FixedUniform | span, w |
| 13 | ProppedPoint | span, a, p |
| 14 | ProppedUniform | span, w |
| 15 | OverhangPoint | span, overhang, p |
| 16 | OverhangUniform | span, overhang, w |

A `Load` kind is 0 for a point force (`a, p`), 1 for a couple (`a, m`),
or 2 for a straight distributed load (`a1, a2, w1, w2`).
`LoadedBeam(length, supports, loads)` uses support codes 0 for simple-simple,
1 for fixed-free, 2 for fixed-fixed, and 3 for fixed-simple.
`SpanLoad(length, w, p, a)` holds an even load and one point force.
`StiffnessSpan(length, e, i, loads)` holds one span for the general stiffness method.
Its node supports are 0 free, 1 pinned and 2 fixed. A list of n spans needs n+1 nodes.
Continuous and stiffness methods accept 1 to 16 spans. Span indices start at zero.

A `Reactions` has `forceA`, `forceB`, `momentA`, `momentB`.
A `Response` has `shear`, `moment`, `slope`, `deflection`.
An `Extremes` has `momentValue`, `momentX`, `deflectionValue`, `deflectionX`.
A `MovingMoment` has `value`, `section`, `front`.
A `SpanEnds` has `momentLeft`, `momentRight`, `shearLeft`, `shearRight`.
A `SpanSolution` has `forceA`, `forceB`, `momentA`, `momentB`,
`deflectionA`, `slopeA`, `deflectionB`, `slopeB`.

## Errors

All computing methods throw `BeamsException`, an unchecked exception.
`kind()` returns `INVALID_INPUT`, `LENGTH_MISMATCH`, `NO_VALUE`,
`NULL_POINTER`, `PANIC` or `UNKNOWN_ERROR`. The message includes the kind,
the core field name and the reason. The complete example shows a handled error.
`detail()` has `code`, `set`, `expected`, `found`, `index`, `expectedValue`,
`foundValue`, `field` and `reason`. The `set` mask tells which numeric fields
are valid: expected=1, found=2, index=4, expectedValue=8 and foundValue=16.
Count and index fields preserve the C uint64 bits in a Java long; use
`Long.toUnsignedString` when needed. A zero mask means no numeric fields apply.
A missing Java object gives `NullPointerException` before C is called.

## Java methods

Each C function is available. There are no excluded C functions.
The C header defines no callback function. Each computing method returns a
number or a result record, or an array of records for per-span output.
It never returns a numeric status code. The two precisions share a method name.

- `Reactions reactions(Beam beam)`
- `Response at(Beam beam, double x, double e, double i)`
- `Extremes extremes(Beam beam, double e, double i)`
- `Extremes searchExtremes(Beam beam, double e, double i, double[] couples)`
- `ReactionsF32 reactions(BeamF32 beam)`
- `ResponseF32 at(BeamF32 beam, float x, float e, float i)`
- `ExtremesF32 extremes(BeamF32 beam, float e, float i)`
- `ExtremesF32 searchExtremes(BeamF32 beam, float e, float i, float[] couples)`
- `Reactions loadedReactions(LoadedBeam beam)`
- `Response loadedAt(LoadedBeam beam, double x, double e, double i)`
- `Extremes loadedExtremes(LoadedBeam beam, double e, double i)`
- `ReactionsF32 loadedReactions(LoadedBeamF32 beam)`
- `ResponseF32 loadedAt(LoadedBeamF32 beam, float x, float e, float i)`
- `ExtremesF32 loadedExtremes(LoadedBeamF32 beam, float e, float i)`
- `double influenceReactionA(double span, double loadX)`
- `double influenceReactionB(double span, double loadX)`
- `double influenceShear(double span, double section, double loadX)`
- `double influenceMoment(double span, double section, double loadX)`
- `float influenceReactionA(float span, float loadX)`
- `float influenceReactionB(float span, float loadX)`
- `float influenceShear(float span, float section, float loadX)`
- `float influenceMoment(float span, float section, float loadX)`
- `SpanSolution[] stiffnessSolve(StiffnessSpan[] spans, int[] supports)`
- `Response stiffnessAt(StiffnessSpan[] spans, int[] supports, long span, double x)`
- `SpanSolutionF32[] stiffnessSolve(StiffnessSpanF32[] spans, int[] supports)`
- `ResponseF32 stiffnessAt(StiffnessSpanF32[] spans, int[] supports, long span, float x)`
- `BeamCheck beamCheck(double length, int caseKind, double a, double load, double e, double i, double extremeFibre)`
- `BeamCheckF32 beamCheck(float length, int caseKind, float a, float load, float e, float i, float extremeFibre)`
- `MovingMoment movingMaxMomentAt(double span, double section, double[] axles, double[] spacings)`
- `MovingMoment movingMaxMoment(double span, double[] axles, double[] spacings)`
- `MovingMomentF32 movingMaxMomentAt(float span, float section, float[] axles, float[] spacings)`
- `MovingMomentF32 movingMaxMoment(float span, float[] axles, float[] spacings)`
- `SpanEnds[] continuousSpanEnds(SpanLoad[] spans)`
- `Response continuousAt(SpanLoad[] spans, long span, double x, double e, double i)`
- `SpanEndsF32[] continuousSpanEnds(SpanLoadF32[] spans)`
- `ResponseF32 continuousAt(SpanLoadF32[] spans, long span, float x, float e, float i)`
- `double influenceDeflection(double span, double section, double loadX, double e, double i)`
- `double influenceSlope(double span, double section, double loadX, double e, double i)`
- `Extremes[] continuousExtremes(SpanLoad[] spans, double e, double i)`
- `float influenceDeflection(float span, float section, float loadX, float e, float i)`
- `float influenceSlope(float span, float section, float loadX, float e, float i)`
- `ExtremesF32[] continuousExtremes(SpanLoadF32[] spans, float e, float i)`
- `BeamsException.Kind errorKind(int code)`
- `String errorKindName(int code)`
- `String statusName(int status)`
- `String kindName(int kind)`
- `String version()`

`errorKind(code)` returns an enum. `errorKindName(code)` decodes a C status code
as text. `statusName(status)` takes a kind number, `kindName(kind)` takes a beam
kind, and `version()` returns the C library version. These name methods help
read C data; computing methods already throw an exception on failure.

`loadedReactions`, `loadedAt` and `loadedExtremes` operate on `LoadedBeam`.
`influenceDeflection(span, section, loadX, e, i)` returns the upward deflection
at a section due to one downward unit force; `influenceSlope` returns its slope.
`continuousExtremes(spans, e, i)` returns the largest moment and deflection in
each span, with positions measured from that span's left end.
`stiffnessSolve(spans, supports)` returns a `SpanSolution` for each span;
`stiffnessAt(spans, supports, span, x)` returns a `Response` at local position `x`.
The stiffness span supplies its own `e` and `i`. End forces use force units,
end moments use force times length, deflections use length and slopes use radians.

## Function guide

The beam names below select the kind in `Beam`. Functions use lowerCamelCase
in Java, for example `moving_max_moment` is `movingMaxMoment`.

### SimplePoint

**In plain words:** Answers: what happens in a beam that rests on two supports, with one heavy weight on it? Use it for a plank on two blocks with one load.

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `a`: where the force acts. Measured from the left end. From 0 up to the span (or length), finite.
- `p`: the force, in force units. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value. Use `reactions`, `at` and `extremes` on it.

**It fails when:** It gives an error when an input is not a finite number, `span` is 0 or less, or `a` is outside the beam. The error names the input. Inputs are checked in the order of the argument list.

**Method:** Uses the standard textbook equations for a simply supported beam with one point force.

### SimpleUniform

**In plain words:** Answers: what happens in a beam on two supports when a load is spread evenly along its whole length? Use it for a floor joist that carries a floor.

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `w`: the load for each unit of length, in force per length. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value. Use `reactions`, `at` and `extremes` on it.

**It fails when:** It gives an error when an input is not a finite number, or `span` is 0 or less. The error names the input. Inputs are checked in the order of the argument list.

**Method:** Uses the standard textbook equations for a simply supported beam with an even load.

### SimplePartialUniform

**In plain words:** Answers: what happens in a beam on two supports when an even load covers only a part of it? Use it for a pile of bricks that lies on a part of a plank.

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `a1` and `a2`: where the load starts and ends, measured from the left end. They must satisfy 0 <= a1 < a2 <= span. Finite.
- `w`: the load for each unit of length, in force per length. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value. Use `reactions`, `at` and `extremes` on it.

**It fails when:** It gives an error when an input is not a finite number, `span` is 0 or less, a position is outside the beam, or `a2` is not greater than `a1`. The error names the input. Inputs are checked in the order of the argument list.

**Method:** Uses the standard textbook equations for a simply supported beam with an even load on a part of the span.

### SimpleTriangular

**In plain words:** Answers: what happens in a beam on two supports when the load grows in a straight line from zero at the left support to a peak at the right support? Use it for water that pushes on a sloping beam.

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `w`: the load at the right support, in force per length. Positive means down. It is the peak, not the average and not the total. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value. Use `reactions`, `at` and `extremes` on it.

**It fails when:** It gives an error when an input is not a finite number, or `span` is 0 or less. The error names the input. Inputs are checked in the order of the argument list.

**Method:** Uses the standard textbook equations for a simply supported beam with a triangular load.

### SimpleCouple

**In plain words:** Answers: what happens in a beam on two supports when a pure twist (a couple) acts at one point? Use it for a bracket that twists the beam.

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `a`: where the couple acts. Measured from the left end. From 0 up to the span (or length), finite.
- `m`: the couple, in force times length. Positive means clockwise. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value. Use `reactions`, `at` and `extremes` on it.

**It fails when:** It gives an error when an input is not a finite number, `span` is 0 or less, or `a` is outside the beam. The error names the input. Inputs are checked in the order of the argument list.

**Method:** Uses the standard textbook equations for a simply supported beam with one couple.

### SimpleEndMoments

**In plain words:** Answers: what happens in a beam on two supports when the two ends are pushed by given bending moments and nothing else loads the beam? Use it when a joint at each end holds a known bending moment.

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `ma` and `mb`: the bending moments at the left and right end, in force times length. Positive means the beam sags. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value. Use `reactions`, `at` and `extremes` on it.

**It fails when:** It gives an error when an input is not a finite number, or `span` is 0 or less. The error names the input. Inputs are checked in the order of the argument list.

**Method:** Uses the standard textbook equations for a simply supported beam with end moments.

### CantileverPoint

**In plain words:** Answers: what happens in a beam that is built into a wall at one end, with one weight on it? Use it for a shelf bracket with one load.

**Inputs:**
- `length`: length of the beam from the wall to the free end. Above 0, finite.
- `a`: where the force acts, measured from the wall (the fixed end). From 0 up to the length, finite.
- `p`: the force, in force units. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value. Use `reactions`, `at` and `extremes` on it.

**It fails when:** It gives an error when an input is not a finite number, `length` is 0 or less, or `a` is outside the beam. The error names the input. Inputs are checked in the order of the argument list.

**Method:** Uses the standard textbook equations for a cantilever with one point force.

### CantileverUniform

**In plain words:** Answers: what happens in a beam built into a wall when an even load covers its whole length? Use it for a balcony slab that carries its own weight.

**Inputs:**
- `length`: length of the beam. Above 0, finite.
- `w`: the load for each unit of length, in force per length. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value. Use `reactions`, `at` and `extremes` on it.

**It fails when:** It gives an error when an input is not a finite number, or `length` is 0 or less. The error names the input. Inputs are checked in the order of the argument list.

**Method:** Uses the standard textbook equations for a cantilever with an even load.

### CantileverEndCouple

**In plain words:** Answers: what happens in a beam built into a wall when a twist (a couple) acts at the free end? Use it for a lever that you turn at its tip.

**Inputs:**
- `length`: length of the beam. Above 0, finite.
- `m`: the couple at the free end, in force times length. Positive means clockwise. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value. Use `reactions`, `at` and `extremes` on it.

**It fails when:** It gives an error when an input is not a finite number, or `length` is 0 or less. The error names the input. Inputs are checked in the order of the argument list.

**Method:** Uses the standard textbook equations for a cantilever with an end couple.

### CantileverPartialUniform

**In plain words:** Answers: what happens in a beam built into a wall when an even load covers only a part of it? Use it for a shelf with books on the middle part.

**Inputs:**
- `length`: length of the beam. Above 0, finite.
- `a1` and `a2`: where the load starts and ends, measured from the wall. They must satisfy 0 <= a1 < a2 <= length. `a2` is a position, not a width. Finite.
- `w`: the load for each unit of length, in force per length. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value. Use `reactions`, `at` and `extremes` on it.

**It fails when:** It gives an error when an input is not a finite number, `length` is 0 or less, a position is outside the beam, or `a2` is not greater than `a1`. The error names the input. Inputs are checked in the order of the argument list.

**Method:** Uses the standard textbook equations for a cantilever with an even load on a part of it.

### CantileverTriangular

**In plain words:** Answers: what happens in a beam built into a wall when the load is largest at the wall and falls in a straight line to zero at the free end? Use it for loose soil that leans on a short wall.

**Inputs:**
- `length`: length of the beam. Above 0, finite.
- `w`: the load at the wall, in force per length. Positive means down. It is the peak, not the total. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value. Use `reactions`, `at` and `extremes` on it.

**It fails when:** It gives an error when an input is not a finite number, or `length` is 0 or less. The error names the input. Inputs are checked in the order of the argument list.

**Method:** Uses the standard textbook equations for a cantilever with a triangular load.

### FixedPoint

**In plain words:** Answers: what happens in a beam that is held firmly at both ends, with one weight on it? Use it for a beam that is cast into two walls.

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `a`: where the force acts. Measured from the left end. From 0 up to the span (or length), finite.
- `p`: the force, in force units. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value. Use `reactions`, `at` and `extremes` on it.

**It fails when:** It gives an error when an input is not a finite number, `span` is 0 or less, or `a` is outside the beam. The error names the input. Inputs are checked in the order of the argument list.

**Method:** Uses the standard textbook equations for a beam fixed at both ends with one point force.

### FixedUniform

**In plain words:** Answers: what happens in a beam that is held firmly at both ends when an even load covers it? Use it for a slab that is cast into two walls.

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `w`: the load for each unit of length, in force per length. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value. Use `reactions`, `at` and `extremes` on it.

**It fails when:** It gives an error when an input is not a finite number, or `span` is 0 or less. The error names the input. Inputs are checked in the order of the argument list.

**Method:** Uses the standard textbook equations for a beam fixed at both ends with an even load.

### ProppedPoint

**In plain words:** Answers: what happens in a beam that is built into a wall at the left and rests on a support at the right, with one weight on it? Use it for a beam with a post under its far end.

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `a`: where the force acts. Measured from the left end. From 0 up to the span (or length), finite.
- `p`: the force, in force units. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value. Use `reactions`, `at` and `extremes` on it.

**It fails when:** It gives an error when an input is not a finite number, `span` is 0 or less, or `a` is outside the beam. The error names the input. Inputs are checked in the order of the argument list.

**Method:** Uses the standard textbook equations for a propped cantilever with one point force.

### ProppedUniform

**In plain words:** Answers: what happens in a beam that is built into a wall at the left and rests on a support at the right when an even load covers it? Use it for a floor beam with a post at one end.

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `w`: the load for each unit of length, in force per length. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value. Use `reactions`, `at` and `extremes` on it.

**It fails when:** It gives an error when an input is not a finite number, or `span` is 0 or less. The error names the input. Inputs are checked in the order of the argument list.

**Method:** Uses the standard textbook equations for a propped cantilever with an even load.

### OverhangPoint

**In plain words:** Answers: what happens in a beam that rests on two supports and reaches past the right one, with one weight at the tip? Use it for a diving board with a person at the end.

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `overhang`: how far the beam reaches past the right support. Above 0, finite. It is not the total length.
- `p`: the force at the tip, in force units. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value. Use `reactions`, `at` and `extremes` on it.

**It fails when:** It gives an error when an input is not a finite number, `span` or `overhang` is 0 or less. The error names the input. Inputs are checked in the order of the argument list.

**Method:** Uses the standard textbook equations for a beam with one overhang and a force at its tip.

### OverhangUniform

**In plain words:** Answers: what happens in a beam that rests on two supports and reaches past the right one, when an even load covers the whole beam? Use it for a roof beam that sticks out over a porch.

**Inputs:**
- `span`: length of the beam between its supports. Above 0, finite.
- `overhang`: how far the beam reaches past the right support. Above 0, finite.
- `w`: the load for each unit of length, in force per length. Positive means down. Any finite number.
- Use one set of units for all inputs, for example metres and kilonewtons.

**Result:** A beam value. Use `reactions`, `at` and `extremes` on it.

**It fails when:** It gives an error when an input is not a finite number, `span` or `overhang` is 0 or less. The error names the input. Inputs are checked in the order of the argument list.

**Method:** Uses the standard textbook equations for a beam with one overhang and an even load. This type has no exact extremes, so use `search_extremes`.

### LoadedBeam

**In plain words:** Answers: what happens in a beam that carries many loads at the same time? Use it when one load type is not enough. It adds the effect of each load.

**Inputs:**
- `length`: length of the beam. Above 0, finite.
- `supports` (only for `LoadedBeam::new`): how the beam is held. One of `SimpleSimple` (two simple supports), `FixedFree` (a cantilever), `FixedFixed` (fixed at both ends) or `FixedSimple` (a propped cantilever).
- `loads`: a list of loads. Each one is a `Point` (force and position), a `Couple` (twist and position) or a `Distributed` load (start, end and the load at each of them). All positions are from 0 up to the length. For a `Distributed` load the end must be above the start. All numbers are finite. The list may be empty.
- Use one set of units for all inputs, for example metres and kilonewtons. `LoadedBeam::simple(length, loads)` makes a beam on two simple supports.

**Result:** A beam value. Use `reactions` and `at` on it. Use `search_extremes` for its largest values.

**It fails when:** It gives an error when `length` is not finite or is 0 or less; or a load number is not finite, a position is outside the beam, or a distributed load ends before it starts.

**Method:** Adds the effect of each load with the superposition rule: the effects of single loads add up.

### influence_reaction_a

**In plain words:** Answers: how much of a moving weight does the left support carry? You get a number for each place of the weight. Multiply it by the weight.

**Inputs:**
- `span`: length of the simple span. Above 0, finite.
- `load_x`: where the unit force is, measured from the left support. From 0 up to the span.

**Result:** A number for one unit force. 1 means the left support carries all of it.

**It fails when:** It gives an error when `span` is 0 or less or not finite; `load_x` is outside the span or not finite.

**Method:** Uses the statics of a simple span: the two supports share the force by the distance to the force.

### influence_reaction_b

**In plain words:** Answers: how much of a moving weight does the right support carry? You get a number for each place of the weight. Multiply it by the weight.

**Inputs:**
- `span`: length of the simple span. Above 0, finite.
- `load_x`: where the unit force is, measured from the left support (not from the right one). From 0 up to the span.

**Result:** A number for one unit force.

**It fails when:** It gives an error when `span` is 0 or less or not finite; `load_x` is outside the span or not finite.

**Method:** Uses the statics of a simple span: the two supports share the force by the distance to the force.

### influence_shear

**In plain words:** Answers: how much shear (the sideways cutting force) does a moving weight cause at one chosen section of the beam? Multiply the result by the weight.

**Inputs:**
- `span`: length of the simple span. Above 0, finite.
- `section`: the place that you look at, measured from the left support. From 0 up to the span.
- `load_x`: where the unit force is, measured from the left support. From 0 up to the span. Give `section` first, then `load_x`.

**Result:** The shear at the section for one unit force.

**It fails when:** It gives an error when `span` is 0 or less or not finite; `section` or `load_x` is outside the span or not finite.

**Method:** Uses the statics of a simple span: the shear is the left support force, less the unit force when it is left of the section.

### influence_moment

**In plain words:** Answers: how much bending moment does a moving weight cause at one chosen section of the beam? Multiply the result by the weight.

**Inputs:**
- `span`: length of the simple span. Above 0, finite.
- `section`: the place that you look at, measured from the left support. From 0 up to the span.
- `load_x`: where the unit force is, measured from the left support. From 0 up to the span. Give `section` first, then `load_x`.

**Result:** The bending moment at the section for one unit force, in length units.

**It fails when:** It gives an error when `span` is 0 or less or not finite; `section` or `load_x` is outside the span or not finite.

**Method:** Uses the statics of a simple span: the moment is the moment of the forces on one side of the section.

### moving_max_moment_at

**In plain words:** Answers: what is the largest bending moment at one chosen section when a train of wheel loads drives over a beam? Use it to check one place of a bridge.

**Inputs:**
- `span`: length of the simple span. Above 0, finite.
- `section`: the place that you look at, measured from the left support. From 0 up to the span.
- `axles`: the forces of the axles, front axle first. At least one axle. Each is 0 or more, finite.
- `spacings`: the distances between neighbouring axles. One fewer than the axles. Each is above 0, finite. They are not positions.

**Result:** A `MovingMoment` with the largest `value`, the `section` and the position of the first axle (`front`).

**It fails when:** It gives an error when an input is not valid or the train is empty; the number of spacings is not one fewer than the axles (a length mismatch error); or the result is not finite.

**Method:** Tries the train at the places where an axle is at the section or at a support, and keeps the largest moment.

### moving_max_moment

**In plain words:** Answers: what is the largest bending moment anywhere in the beam when a train of wheel loads drives over it, and where is it? The answer is not always at the middle.

**Inputs:**
- `span`: length of the simple span. Above 0, finite.
- `axles`: the forces of the axles, front axle first. At least one axle. Each is 0 or more, finite.
- `spacings`: the distances between neighbouring axles. One fewer than the axles. Each is above 0, finite. They are not positions.

**Result:** A `MovingMoment` with the largest `value`, its `section` and the position of the first axle (`front`).

**It fails when:** It gives an error when an input is not valid or the train is empty; the number of spacings is not one fewer than the axles (a length mismatch error); or the result is not finite.

**Method:** Searches the places of the train that can give the largest moment and keeps the largest one.

### continuous_span_ends

**In plain words:** Answers: what bending moments and shear forces act at the supports of a beam that lies over three or more supports? Use it for a floor beam that rests on several walls.

**Inputs:**
- `spans`: a fixed-size list with one `SpanLoad` for each span. A `SpanLoad` has `length` (above 0), `w` (even load for each unit of length, positive down), `p` (one point force, positive down, 0 for none) and `a` (where `p` acts, from the left support of that span, from 0 up to `length`). All finite. The outer two supports are simple. There must be at least one span.
- Prefer `f64`: long spans can overflow `f32`.

**Result:** One `SpanEnds` for each span: bending moments and shear forces at its left and right ends.

**It fails when:** It gives an error when the list is empty; a length is 0 or less; a number is not finite; `a` is outside its span; or a result is not finite.

**Method:** Uses the three-moment equation: a set of equations that links the moments at neighbouring supports.

### continuous_at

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

### search_extremes

**In plain words:** Answers: where is the bending moment largest, and where does the beam bend most? Use it for a beam type that has no exact answer.

**Inputs:**
- `beam`: any beam value of this library.
- `e`: modulus of elasticity (stiffness of the material). Above 0, finite.
- `i`: second moment of area (stiffness of the cross-section shape). Above 0, finite.
- `couples`: the positions of all couples on the beam, each from 0 up to the length of the beam. Use an empty list when there are none. If you leave one out, the search can miss a peak.

**Result:** An `Extremes` value: the largest moment and the largest deflection, each with its position.

**It fails when:** It gives an error when `e` or `i` is not above 0 or not finite; a couple position is outside the beam; the beam gives an error; or a result is not finite.

**Method:** Looks at many points of the beam and refines the best ones. It can miss two peaks very close together.

### reactions

**In plain words:** Answers: how hard does each support push or hold the beam? Use it to size a post or a bolt.

**Inputs:**
- No inputs besides the beam.

**Result:** A `Reactions` value: `force_a` and `force_b` (positive means up) and `moment_a` and `moment_b` (the holding moments of fixed ends; 0 for simple supports).

**It fails when:** It gives an error when a result is not finite in the number type (a no-value error).

**Method:** Uses the statics of the beam and the textbook equations of its type.

### at

**In plain words:** Answers: what are shear, bending moment, slope and deflection at one place of the beam? Use it to draw a diagram.

**Inputs:**
- `x`: the place, from 0 up to the length of the beam, finite.
- `e`: modulus of elasticity (stiffness of the material). Above 0, finite.
- `i`: second moment of area (stiffness of the cross-section shape). Above 0, finite.

**Result:** A `Response` with `shear`, `moment`, `slope` (in radians) and `deflection`. A downward load gives a negative deflection.

**It fails when:** It gives an error when `x` is outside the beam or not finite; `e` or `i` is not above 0 or not finite; or a result is not finite.

**Method:** Evaluates the textbook equations of the beam type at `x`.

### extremes

**In plain words:** Answers: what is the largest bending moment, and the largest bend, of this beam, and where are they? Types that have an exact form give it directly.

**Inputs:**
- `e`: modulus of elasticity. Above 0, finite.
- `i`: second moment of area. Above 0, finite.

**Result:** An `Extremes` value: the largest moment and the largest deflection, each with its position `x`.

**It fails when:** It gives an error when `e` or `i` is not above 0 or not finite; or a result is not finite.

**Method:** Uses the exact textbook equations for the peak of that beam type. Types without this method use `search_extremes`.

Not in this language: BatchError, batch_kernel, influence_moment_batch, influence_reaction_a_batch, influence_reaction_b_batch, influence_shear_batch, length

These Rust-only items have no function in the C header. For batch work, call
an influence method for each item. The total beam length is supplied by the caller.

### beam_check

**In plain words:** Answers: what do the supports carry, how large is the shear, where and how large are the moment and the deflection, and how large is the bending stress? One call gives one record, so you do not select and join small functions.

**Inputs:**
- `length`: length of the beam. Above 0, finite.
- `caseKind`: one of `Beams.CASE_SIMPLE_POINT`, `CASE_SIMPLE_UNIFORM`, `CASE_CANTILEVER_POINT`, `CASE_CANTILEVER_UNIFORM`, `CASE_FIXED_POINT`, `CASE_FIXED_UNIFORM`, `CASE_PROPPED_POINT`, `CASE_PROPPED_UNIFORM`.
- `a`: where the force acts, from 0 up to `length`. Ignored for a uniform case.
- `load`: the force `p` of a point case or the load `w` of a uniform case. Positive means down. Finite.
- `e`: modulus of elasticity. Above 0, finite.
- `i`: second moment of area. Above 0, finite.
- `extremeFibre`: distance from the neutral axis to the outer edge. Above 0, finite.

**Result:** A `BeamCheck` (or `BeamCheckF32`): `forceA`, `forceB`, `momentA`, `momentB`, `largestShear`, `momentValue`, `momentX`, `deflectionValue`, `deflectionX`, `stress` and `spanRatio`, an `OptionalDouble` that is empty when the deflection is 0.

**It fails when:** It gives a `BeamsException` that names the argument when an input is not finite or is outside its limits (the error names the argument: `length`, `a`, `p` or `w`, `e`, `i`, `extreme_fibre`), or a result is not finite.

**Method:** Joins the single functions of this library; no formula is written twice. Plain numbers only. A caller with measured inputs uses the measured beam types (`new_u`, `reactions_u`, `extremes_u`) where the language has them.

### influenceDeflection

**In plain words:** Answers: how far does the beam bend at one chosen section when a moving weight stands at a given place? Multiply the result by the weight.

Give span, section, load position, E and I in that order. Span, E and I must be positive; positions must be inside the span. All inputs must be finite.

### influenceSlope

**In plain words:** Answers: how much is the beam tilted at one chosen section when a moving weight stands at a given place? Multiply the result by the weight.

Give span, section, load position, E and I in that order. Span, E and I must be positive; positions must be inside the span. All inputs must be finite.

## Numbers with an uncertainty

Plain calls do not change: same signatures, same results, same error messages.
If you have measured inputs, call the method with the same name and give each
input as a `Measured(value, stdDev)`, in the order of the plain method.
`Measured.exact(x)` is an exact input. The standard deviation has the unit of its input.

```java
var plain = Beams.influenceReactionA(4.0, 2.0);
var measured = Beams.influenceReactionA(new Measured(4.0, 0.001), new Measured(2.0, 0.002));
// plain is a double. measured.value() has the same bits as plain.
// measured.stdDev() is the standard deviation, measured.gradient() the partial derivatives.
```

For beams, use `Beams.MeasuredBeam(kind, a0, a1, a2, a3)` with `reactions`, `at` and `extremes`.
The results (`ReactionsU`, `ResponseU`, `ExtremesU`) hold one `MeasuredOut` for each output.
If an input plus or minus 2 standard deviations leaves its range, the result is complete,
`warnings()` names the input, `toString()` shows it, and the library writes one `System.Logger`
WARNING. If an output has a jump, `isAvailable()` is false and reading it throws a
`BeamsException` with the reason. A negative, infinite or NaN `stdDev` throws a `BeamsException`
that names `std_dev`. The methods `reactionsPropagate`, `atPropagate`, `extremesPropagate` and
`influencePropagate` take arrays and a row-major correlation matrix (`null` for none).
The uncertain overloads use `double`; the `float` overloads stay plain.

See [Numbers with an uncertainty](https://github.com/ricemath/ricemath-beams/blob/main/docs/guide/numbers-with-an-uncertainty.md) for plain and uncertain calls,
`near_limit` warnings, unavailable outputs and correlated inputs.

## Release notes

Version 0.1.2: Java 22 bindings for every C function, including both precisions,
general stiffness, continuous beams, moving loads and influence lines.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-beams/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-beams/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
