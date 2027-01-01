# Ada library ricemath_beams

**Languages:** [Rust](https://github.com/ricemath/ricemath-beams/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-beams/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-beams/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-beams/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-beams/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-beams/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-beams/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-beams/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-beams/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-beams/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-beams/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-beams/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-beams/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-beams/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-beams/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-beams/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-beams/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-beams/blob/main/cobol/README.md)

This library tells you how a beam bends and how hard its supports work.
It uses Euler-Bernoulli theory with constant stiffness in each span.
The native Ada 2022 code provides influence lines, moving loads, continuous beams
and a search for the largest moment and deflection.

## Install

Use an Ada 2022 compiler and Alire. The crate is not in the Alire index yet, so use a copy of this repository. Make a copy first:

```sh
git clone https://github.com/ricemath/ricemath-beams
```

Then run this from your own Alire project. The crate name in `ada/alire.toml` is `ricemath_beams`:

```sh
alr with ricemath_beams --use=/path/to/ricemath-beams/ada
alr build
```

Add `with "ricemath_beams";` to your project file. You can also build the copy
with `gprbuild -p -j2 -P ada/ricemath_beams.gpr` from its root.
The plain calls are native Ada: the packages `Ricemath_Beams.Floats`, `Ricemath_Beams.Search`,
`Ricemath_Beams.Continuous`, `Ricemath_Beams.Stiffness`, `Ricemath_Beams.Superposition` and
`Ricemath_Beams.Moving`, and the plain calls of `Ricemath_Beams.Influence`, need no C library.
The measured (uncertainty) overloads of `Ricemath_Beams.Influence` call the C library through the
private package `Ricemath_Beams.Uncertain_C`, so a program that uses them needs the C library.
Link it with this line (the `_capi` library is built from `capi/`):

```sh
gprbuild -P your_project.gpr -largs -Wl,--no-as-needed -L/path/to/library -lricemath_beams_capi
```

A program that uses only plain calls needs no C library at all.

## Types, units and signs

Instantiate each child package with `Float` or `Long_Float`. Prefer Long_Float
for continuous beams. The examples use the package names below:

```ada
package IL is new Ricemath_Beams.Influence (Long_Float);
package Train is new Ricemath_Beams.Moving (Long_Float);
package CB is new Ricemath_Beams.Continuous (Long_Float);
package F is new Ricemath_Beams.Floats (Long_Float);
```

Use the matching `with` clause for each child package. Signatures below use Real
for the chosen floating point type. Each package has its own array and result types.
`Ricemath_Beams.Types` provides Response, Reactions, Extreme, Extremes, Supports,
Load, Moving_Moment, Span_Load and Span_Ends. Single and Double are ready instances.
Use a function package's T instance for records passed to that package.

Use one set of units: length L and force F. E is F/L²; I is L⁴.
W is F/L; P is F; A and X are L. Position starts at the left end.
Forces and loads are positive down; support forces are positive up.
Positive moments sag. A positive couple is clockwise.
Deflection is positive up. Slope is its derivative, positive counterclockwise.
At a force or couple, use the value on the right side.
Extreme values retain their sign; a tie uses the smaller position.

A result has a Success discriminant. Read Value only when Success is True.
Otherwise read Fault, an Error value. Invalid_Input names an invalid input.
Length_Mismatch gives expected and found counts. No_Value reports a nonfinite result.
Error_Text converts an error to text. Inputs are checked in argument order.
An Error is a value; it does not raise an exception.

## C header coverage

The native packages have no numbered closed-form beam kinds, so `kind_name` has no
corresponding Ada value to name. They also have no closed-form beam case type for
`beam_check`, which combines that case with reactions, extremes and stress.
Use the typed load and support APIs of the native packages for their supported calculations.

## Functions

### Influence_Reaction_A

**In plain words:** Answers: how much of a moving weight does the left support carry? You get a number for each place of the weight. Multiply it by the weight.

**Call:** `IL.Influence_Reaction_A (Span, Load_X : Real) return IL.Result`. **Units:** force / force.
**Result and limits:** Value is a Real coefficient. All inputs must be finite. Span, E and I must be above zero. Positions must be inside the span.
**Errors:** Invalid_Input names the first invalid argument. No_Value means that a result is not finite.
**Example:** `IL.Influence_Reaction_A (4.0, 2.0)`.

### Influence_Reaction_B

**In plain words:** Answers: how much of a moving weight does the right support carry? You get a number for each place of the weight. Multiply it by the weight.

**Call:** `IL.Influence_Reaction_B (Span, Load_X : Real) return IL.Result`. **Units:** force / force.
**Result and limits:** Value is a Real coefficient. All inputs must be finite. Span, E and I must be above zero. Positions must be inside the span.
**Errors:** Invalid_Input names the first invalid argument. No_Value means that a result is not finite.
**Example:** `IL.Influence_Reaction_B (4.0, 2.0)`.

### Influence_Shear

**In plain words:** Answers: how much shear (the sideways cutting force) does a moving weight cause at one chosen section of the beam? Multiply the result by the weight.

**Call:** `IL.Influence_Shear (Span, Section, Load_X : Real) return IL.Result`. **Units:** force / force.
**Result and limits:** Value is a Real coefficient. All inputs must be finite. Span, E and I must be above zero. Positions must be inside the span.
**Errors:** Invalid_Input names the first invalid argument. No_Value means that a result is not finite.
**Example:** `IL.Influence_Shear (4.0, 2.0, 1.0)`.

### Influence_Moment

**In plain words:** Answers: how much bending moment does a moving weight cause at one chosen section of the beam? Multiply the result by the weight.

**Call:** `IL.Influence_Moment (Span, Section, Load_X : Real) return IL.Result`. **Units:** length.
**Result and limits:** Value is a Real coefficient. All inputs must be finite. Span, E and I must be above zero. Positions must be inside the span.
**Errors:** Invalid_Input names the first invalid argument. No_Value means that a result is not finite.
**Example:** `IL.Influence_Moment (4.0, 2.0, 1.0)`.

### Influence_Deflection

**In plain words:** Answers: how far does the beam bend at one chosen section when a moving weight stands at a given place? Multiply the result by the weight.

**Call:** `IL.Influence_Deflection (Span, Section, Load_X, E, I : Real) return IL.Result`. **Units:** length / force.
**Result and limits:** Value is a Real coefficient. All inputs must be finite. Span, E and I must be above zero. Positions must be inside the span.
**Errors:** Invalid_Input names the first invalid argument. No_Value means that a result is not finite.
**Example:** `IL.Influence_Deflection (4.0, 2.0, 1.0, 200.0, 1.0)`.

### Influence_Slope

**In plain words:** Answers: how much is the beam tilted at one chosen section when a moving weight stands at a given place? Multiply the result by the weight.

**Call:** `IL.Influence_Slope (Span, Section, Load_X, E, I : Real) return IL.Result`. **Units:** radians / force.
**Result and limits:** Value is a Real coefficient. All inputs must be finite. Span, E and I must be above zero. Positions must be inside the span.
**Errors:** Invalid_Input names the first invalid argument. No_Value means that a result is not finite.
**Example:** `IL.Influence_Slope (4.0, 2.0, 1.0, 200.0, 1.0)`.

### Moving_Max_Moment_At

**In plain words:** Answers: what is the largest bending moment at one chosen section when a train of wheel loads drives over a beam? Use it to check one place of a bridge.

**Call:** `Train.Moving_Max_Moment_At (Span, Section : Real; Axles, Spacings : Train.Real_Array) return Train.Result`. **Units:** moment: force * length; Section and Front: length.
**Result and limits:** Value has Value, Section and Front. Span is positive. Axles are nonnegative, with at least one axle. Spacings are positive; use one fewer spacing than axles. Off-span axles do not act. Ties keep the earlier front.
**Errors:** Invalid_Input names the first invalid argument. No_Value means that a result is not finite. Length_Mismatch reports a wrong spacing count.
**Example:** `Train.Moving_Max_Moment_At (4.0, 2.0, [2.0], Empty)`.

### Moving_Max_Moment

**In plain words:** Answers: what is the largest bending moment anywhere in the beam when a train of wheel loads drives over it, and where is it? The answer is not always at the middle.

**Call:** `Train.Moving_Max_Moment (Span : Real; Axles, Spacings : Train.Real_Array) return Train.Result`. **Units:** moment: force * length; Section and Front: length.
**Result and limits:** Value has Value, Section and Front. Span is positive. Axles are nonnegative, with at least one axle. Spacings are positive; use one fewer spacing than axles. Off-span axles do not act. Ties keep the earlier front.
**Errors:** Invalid_Input names the first invalid argument. No_Value means that a result is not finite. Length_Mismatch reports a wrong spacing count.
**Example:** `Train.Moving_Max_Moment (4.0, [2.0], Empty)`.

### Continuous_Span_Ends

**In plain words:** Answers: what bending moments and shear forces act at the supports of a beam that lies over three or more supports? Use it for a floor beam that rests on several walls.

**Call:** `CB.Continuous_Span_Ends (Spans : CB.Span_Array) return CB.Ends_Result`. **Units:** moments: force * length; shears: force.
**Result and limits:** Value contains one Span_Ends per span, with Moment_Left, Moment_Right, Shear_Left and Shear_Right. Spans must be nonempty. Each Length is positive; W and P are finite; A is inside its span. Outer support moments are zero. Prefer Long_Float; large lengths can overflow.
**Errors:** Invalid_Input names the first invalid argument. No_Value means that a result is not finite. Invalid spans are named spans.
**Example:** `CB.Continuous_Span_Ends (Spans)`.

### Continuous_At

**In plain words:** Answers: what are shear, moment, slope and deflection at one place of a beam over several supports?

**Call:** `CB.Continuous_At (Spans : CB.Span_Array; Span : Natural; X, E, I : Real) return CB.S.Response_Result`. **Units:** shear: force; moment: force * length; slope: radians; deflection: length.
**Result and limits:** Value is a Response. Span is zero-based, independent of the array lower bound. X is local to that span. Spans follow Continuous_Span_Ends limits. E and I must be finite and positive.
**Errors:** Invalid_Input names the first invalid argument. No_Value means that a result is not finite. Checks run in order: spans, span, x, e, i.
**Example:** `CB.Continuous_At (Spans, 0, 2.0, 200.0, 1.0)`.

### Continuous_Extremes

**In plain words:** Gives the largest bending moment and deflection in each span of a continuous beam.

**Call:** `CB.Continuous_Extremes (Spans : CB.Span_Array; E, I : Real) return CB.Extremes_Result`. **Units:** moment: force * length; deflection and position: length.
**Result and limits:** Value contains one Extremes record per span. Positions are local. Spans follow Continuous_Span_Ends limits. E and I are finite and positive. Uses bounded search; close peaks can be missed.
**Errors:** Invalid_Input names the first invalid argument. No_Value means that a result is not finite. Checks run in order: spans, e, i.
**Example:** `CB.Continuous_Extremes (Spans, 200.0, 1.0)`.

### Stiffness_Solve

**In plain words:** Answers: what forces and moments act at the ends of each span of a continuous beam with free, pinned or fixed nodes?

**Call:** `ST.Stiffness_Solve (Spans : ST.Span_Array; Supports : ST.Support_Array) return ST.Solve_Result`. **Units:** any consistent set.
**Result and limits:** Value has one Span_Solution per span. ST is an instance of Ricemath_Beams.Stiffness. A Span has Length, E, I (above 0) and Loads (a Load_Ref, or null). Supports has one entry more than Spans.
**Errors:** Invalid_Input names spans or supports (mechanism); Length_Mismatch names supports; No_Value means that a result is not finite.
**Example:** `ST.Stiffness_Solve (Spans, [ST.Fixed, ST.Free])`.

### Stiffness_At

**In plain words:** Answers: what are shear, moment, slope and deflection at one place of such a beam?

**Call:** `ST.Stiffness_At (Spans : ST.Span_Array; Supports : ST.Support_Array; Index : Natural; X : Real) return ST.S.Response_Result`. **Units:** shear: force; moment: force * length; slope: radians; deflection: length.
**Result and limits:** Value is a Response. Index is the zero-based span; X is local to it.
**Errors:** As Stiffness_Solve, then Invalid_Input names span or x.
**Example:** `ST.Stiffness_At (Spans, [ST.Pinned, ST.Pinned], 0, 2.0)`.

### Loaded_Reactions

**In plain words:** Gives the support forces and end moments of one beam with several loads.

**Call:** `BM.Loaded_Reactions (Length : Real; Supports : BM.T.Supports; Loads : BM.Load_Array) return BM.Reactions_Result`. **Units:** forces: force; moments: force * length. BM is an instance of Ricemath_Beams.Superposition.
**Result and limits:** Value is Reactions. Length is above 0. Each load lies inside the beam. A fixed end is at the left.
**Errors:** Invalid_Input names length or loads; No_Value means that a result is not finite.
**Example:** `BM.Loaded_Reactions (6.0, BM.T.Simple_Simple, [(BM.T.Point, 2.0, 10.0)])`.

### Loaded_At

**In plain words:** Answers: what are shear, moment, slope and deflection at one place of a beam with several loads?

**Call:** `BM.Loaded_At (Length : Real; Supports : BM.T.Supports; Loads : BM.Load_Array; X, E, I : Real) return BM.S.Response_Result`. **Units:** shear: force; moment: force * length; slope: radians; deflection: length.
**Result and limits:** Value is a Response. X is from the left end.
**Errors:** As Loaded_Reactions, then Invalid_Input names x, e or i.
**Example:** `BM.Loaded_At (6.0, BM.T.Simple_Simple, Loads, 3.0, 2.1E8, 8.0E-5)`.

### Loaded_Extremes

**In plain words:** Finds the largest moment and the largest deflection of a beam with several loads.

**Call:** `BM.Loaded_Extremes (Length : Real; Supports : BM.T.Supports; Loads : BM.Load_Array; E, I : Real) return BM.S.Result`. **Units:** as Loaded_At.
**Result and limits:** The package Search finds the values, and each couple position is a search point.
**Errors:** As Loaded_Reactions, then Invalid_Input names e or i.
**Example:** `BM.Loaded_Extremes (6.0, BM.T.Simple_Simple, Loads, 2.1E8, 8.0E-5)`.

### Span_Reactions

**In plain words:** Gives the support forces for one span with an even load, one point force and known end moments.

**Call:** `CB.Span_Reactions (Span : CB.T.Span_Load; Moment_Left, Moment_Right : Real) return CB.Reactions_Result`. **Units:** forces: force; moments: force * length.
**Result and limits:** Value is Reactions. Use a valid Span_Load and finite end moments. This helper does not validate inputs.
**Errors:** No_Value means that a result is not finite.
**Example:** `CB.Span_Reactions (Spans (1), 0.0, 0.0)`.

### Search_Extremes

**In plain words:** Answers: where is the bending moment largest, and where does the beam bend most? Use it for a beam type that has no exact answer.

**Call:** `CB.S.Search_Extremes (Length, E, I : Real; Couples : CB.S.Real_Array; At_Position : not null access function (X, E, I : Real) return CB.S.Response_Result) return CB.S.Result`. **Units:** moment: force * length; deflection and position: length.
**Result and limits:** Value has Moment and Deflection, each with Value and X. Keep a valid positive Length. E and I must be finite and positive. Supply every couple position. The callback returns a response in the same units. Checks 65 panel ends and refines roots. Two roots in one panel can be missed. Keeps signs; ties use the smaller X.
**Errors:** Invalid_Input names the first invalid argument. No_Value means that a result is not finite. Callback errors pass through.
**Example:** `CB.S.Search_Extremes (4.0, 200.0, 1.0, [], At_X'Access)`.

### Invalid

**In plain words:** Makes an invalid-input error.

**Call:** `Invalid (Name, Reason : Text) return Error`. **Units:** none.
**Result and limits:** An Error with Kind = Invalid_Input.
**Errors:** No validation. Keep the referenced text alive.
**Example:** `Invalid (Name'Access, Reason'Access)`.

### Mismatch

**In plain words:** Makes a list-length error.

**Call:** `Mismatch (Name : Text; Expected, Found : Natural) return Error`. **Units:** none.
**Result and limits:** An Error with Kind = Length_Mismatch.
**Errors:** No validation. Keep the referenced name alive.
**Example:** `Mismatch (Name'Access, 2, 1)`.

### No_Value_Error

**In plain words:** Makes an error for a result that cannot be used.

**Call:** `No_Value_Error (Reason : Text) return Error`. **Units:** none.
**Result and limits:** An Error with Kind = No_Value.
**Errors:** No validation. Keep the referenced reason alive.
**Example:** `No_Value_Error (Reason'Access)`.

### Error_Text

**In plain words:** Gives the error as a sentence.

**Call:** `Error_Text (E : Error) return String`. **Units:** none.
**Result and limits:** A String with the error kind, name and reason, or list counts.
**Errors:** Text fields must be non-null and still alive.
**Example:** `Error_Text (Bad.Fault)`.

### From_F64

**In plain words:** Converts a double precision number to Real.

**Call:** `F.From_F64 (Value : Long_Float) return Real`. **Units:** none; numeric helpers do not assign physical units.
**Result and limits:** A Real value. The generic Real must be IEEE binary32 or binary64. For binary32, only the low 32 bits are used.
**Errors:** Normal Ada conversion checks apply if the value is outside Real.
**Example:** `F.From_F64 (1.0)`.

### To_F64

**In plain words:** Converts Real to double precision.

**Call:** `F.To_F64 (Value : Real) return Long_Float`. **Units:** none; numeric helpers do not assign physical units.
**Result and limits:** A Long_Float value. The generic Real must be IEEE binary32 or binary64. For binary32, only the low 32 bits are used.
**Errors:** No error value. Use Float or Long_Float instances.
**Example:** `F.To_F64 (1.0)`.

### Sqrt

**In plain words:** Gives the square root.

**Call:** `F.Sqrt (Value : Real) return Real`. **Units:** none; numeric helpers do not assign physical units.
**Result and limits:** A Real value. The generic Real must be IEEE binary32 or binary64. For binary32, only the low 32 bits are used.
**Errors:** Negative inputs give NaN. No Error record is returned.
**Example:** `F.Sqrt (4.0)`.

### Absolute

**In plain words:** Gives the magnitude without a sign.

**Call:** `F.Absolute (Value : Real) return Real`. **Units:** none; numeric helpers do not assign physical units.
**Result and limits:** A Real value. The generic Real must be IEEE binary32 or binary64. For binary32, only the low 32 bits are used.
**Errors:** NaN stays NaN. No Error record is returned.
**Example:** `F.Absolute (-2.0)`.

### Is_NaN

**In plain words:** Tests whether a value is not a number.

**Call:** `F.Is_NaN (Value : Real) return Boolean`. **Units:** none; numeric helpers do not assign physical units.
**Result and limits:** A Boolean value. The generic Real must be IEEE binary32 or binary64. For binary32, only the low 32 bits are used.
**Errors:** No error value.
**Example:** `F.Is_NaN (1.0)`.

### Is_Finite

**In plain words:** Tests whether a value is finite.

**Call:** `F.Is_Finite (Value : Real) return Boolean`. **Units:** none; numeric helpers do not assign physical units.
**Result and limits:** A Boolean value. The generic Real must be IEEE binary32 or binary64. For binary32, only the low 32 bits are used.
**Errors:** No error value.
**Example:** `F.Is_Finite (1.0)`.

### To_Bits

**In plain words:** Gives the IEEE bits of a number.

**Call:** `F.To_Bits (Value : Real) return Interfaces.Unsigned_64`. **Units:** none; numeric helpers do not assign physical units.
**Result and limits:** A Interfaces.Unsigned_64 value. The generic Real must be IEEE binary32 or binary64. For binary32, only the low 32 bits are used.
**Errors:** No error value. Use Float or Long_Float instances.
**Example:** `F.To_Bits (1.0)`.

### From_Bits

**In plain words:** Makes a number from IEEE bits.

**Call:** `F.From_Bits (Value : Interfaces.Unsigned_64) return Real`. **Units:** none; numeric helpers do not assign physical units.
**Result and limits:** A Real value. The generic Real must be IEEE binary32 or binary64. For binary32, only the low 32 bits are used.
**Errors:** No error value. Any bit pattern is accepted.
**Example:** `F.From_Bits (0)`.

Not in this language: ExactNumber, Fraction, SimplePoint, SimpleUniform, SimplePartialUniform, SimpleTriangular, SimpleCouple, SimpleEndMoments, CantileverPoint, CantileverUniform, CantileverEndCouple, CantileverPartialUniform, CantileverTriangular, FixedPoint, FixedUniform, ProppedPoint, ProppedUniform, OverhangPoint, OverhangUniform, LoadedBeam, influence_reaction_a_batch, influence_reaction_b_batch, influence_shear_batch, influence_moment_batch, BatchError, batch_kernel, length, reactions, at, extremes, beam_check

## Checked example

From the clone root, build and run this program:

```sh
gprbuild -p -j2 -P ada/examples/examples.gpr
ada/examples/obj/beam_example
```

The span is 4 m long. Its even load is 2 kN/m. E is 200 kN/m² and I is 1 m⁴.
The axle force is 2 kN. The last call shows an invalid span.
For the moving-load snippets above, declare an empty spacing array as
`Empty : constant Train.Real_Array (1 .. 0) := (others => 0.0);`.
For the error helpers, Name and Reason are aliased constant Strings.

```ada checked-example
with Ada.Text_IO;    use Ada.Text_IO;
with Ricemath_Beams; use Ricemath_Beams;
with Ricemath_Beams.Influence;
with Ricemath_Beams.Moving;
with Ricemath_Beams.Continuous;

procedure Beam_Example is
   package IL is new Ricemath_Beams.Influence (Long_Float);
   package Train is new Ricemath_Beams.Moving (Long_Float);
   package CB is new Ricemath_Beams.Continuous (Long_Float);
   package Numbers is new Ada.Text_IO.Float_IO (Long_Float);
   Spans    : constant CB.Span_Array :=
     [(Length => 4.0, W => 2.0, P => 0.0, A => 0.0)];
   function At_X (X, E, I : Long_Float) return CB.S.Response_Result is
   begin
      return CB.Continuous_At (Spans, 0, X, E, I);
   end At_X;
   procedure Show (Label : String; Value : Long_Float) is
   begin
      Put (Label & " = ");
      Numbers.Put (Value, Fore => 1, Aft => 3, Exp => 0);
      New_Line;
   end Show;
   Reaction : constant IL.Result := IL.Influence_Reaction_A (4.0, 2.0);
   Moving   : constant Train.Result :=
     Train.Moving_Max_Moment (4.0, [2.0], Train.Real_Array'(1 .. 0 => 0.0));
   Ends     : constant CB.Ends_Result := CB.Continuous_Span_Ends (Spans);
   Response : constant CB.S.Response_Result := At_X (2.0, 200.0, 1.0);
   Peak     : constant CB.S.Result :=
     CB.S.Search_Extremes (4.0, 200.0, 1.0, [], At_X'Access);
   Bad      : constant IL.Result := IL.Influence_Reaction_A (0.0, 2.0);
begin
   if not (Reaction.Success
           and Moving.Success
           and Ends.Success
           and Response.Success
           and Peak.Success)
     or else Bad.Success
   then
      raise Program_Error with "unexpected example result";
   end if;
   Show ("reaction per unit force", Reaction.Value);
   Show ("moving moment", Moving.Value.Value);
   Show ("left shear", Ends.Value (1).Shear_Left);
   Show ("midspan deflection", Response.Value.Deflection);
   Show ("peak moment", Peak.Value.Moment.Value);
   Put_Line (Error_Text (Bad.Fault));
end Beam_Example;
```

```text checked-output
reaction per unit force = 0.500
moving moment = 2.000
left shear = 4.000
midspan deflection = -0.033
peak moment = 4.000
invalid input span: must be finite and greater than 0
```

See [Numbers with an uncertainty](https://github.com/ricemath/ricemath-beams/blob/main/docs/guide/numbers-with-an-uncertainty.md) for plain and uncertain calls,
`near_limit` warnings, unavailable outputs and correlated inputs.

## Release notes

Version 0.1.1 provides native Ada influence lines, moving loads, bounded search,
continuous span responses, end forces and per-span extreme values.
This page lists the public Ada calls. The names above marked as unavailable
belong to the Rust API and have no Ada entry point in this checkout.

## Licence and help

Use this library under the MIT licence or Apache Licence 2.0, at your option.
See the licence links below and [the beam library page](https://ricemath.com/beams).
The square root code retains its notice in ada/LICENSE-libm.

## Numbers with uncertainty

Plain calls do not change. The optional overloads of the six influence functions
accept `Measured` records in the same input order. Instantiate `Ricemath_Beams.Influence`
as `B` for `Float` or `Long_Float`:

```ada
Plain := B.Influence_Moment (4.0, 1.0, 2.0);
Measured_Result := B.Influence_Moment ((4.0, 0.001), (1.0, 0.002), (2.0, 0.003));
```

Declare `Plain` as `B.Result` and `Measured_Result` as `B.Uncertain_Result`.
Test `Success` first. Read the measured value with `B.Value (Measured_Result)`,
its `Std_Dev`, and its `Gradient` in input order (unused trailing entries are zero).
`B.Image (Measured_Result)` shows the note and input name; `Note` zero means no warning.
A `near_limit` note gives a valid result, including near a continuous corner.
A jump makes this single output fail; reading it through `Value` raises `B.Unavailable_Error`.
Errors retain the existing `Fault` record. Invalid deviations name `std_dev`.

A zero deviation marks an exact input. An optional `Correlation` matrix follows
the measured inputs; without it, inputs are independent. Matrix dimensions must
match the number of inputs. Standard deviations use each input's unit.
The overloads call the C `_propagate` functions for correlation and seam decisions,
with native Ada derivatives away from seams. To use these overloads, build the
C library and link with `-Wl,--no-as-needed -L/path/to/library -lricemath_beams_capi`.
The original plain calls still build and run without C. See `ada/tests/uncertain_edges.adb`.


### Value

**Call:** `B.Value (Item)` reads the nominal value of a measured influence result.

**Units:** The units of the influence function's plain result.

**Errors:** Raises `B.Unavailable_Error` when `Item.Success` is false or the output
is unavailable. Read `B.Image (Item)` for the reason before handling that output.

**Example:** `Nominal := B.Value (Measured_Result);` after checking `Success`.

### Image

**Call:** `B.Image (Item)` returns the note text, or the error text of a failed result.

**Units:** Text has no units.

**Errors:** None. A `near_limit` note names the input and retains a valid result.

**Example:** `Ada.Text_IO.Put_Line (B.Image (Measured_Result));`


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-beams/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-beams/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
