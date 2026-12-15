with AUnit.Test_Cases;
with AUnit.Assertions;
with GNAT.Source_Info;
with Interfaces;
use type Interfaces.Unsigned_64;
with Fixture_Replay; use Fixture_Replay;
with Ricemath_Beams; use Ricemath_Beams;
with Ricemath_Beams.Floats;
with Ricemath_Beams.Continuous;

procedure Continuous_Tests (Test : in out AUnit.Test_Cases.Test_Case'Class) is
   pragma Unreferenced (Test);
   generic
      type Real is digits <>;
   procedure Checks;
   procedure Checks is
      package F is new Ricemath_Beams.Floats (Real);
      package C is new Ricemath_Beams.Continuous (Real);
      use C;
      use type Values.Vector;
      function D (X : Real) return Long_Float renames F.To_F64;
      procedure Check
        (Ok : Boolean; Where : String := GNAT.Source_Info.Source_Location) is
      begin
         AUnit.Assertions.Assert (Ok, Where);
      end Check;
      Suffix : constant String :=
        (if Real'Machine_Mantissa = 24 then "_f32.tsv" else ".tsv");
      NaN    : constant Real := F.From_Bits (F.To_Bits (F.Max_Value) + 2);
      Inf    : constant Real := F.From_Bits (F.To_Bits (F.Max_Value) + 1);
      function Spans_Of (V : Values.Vector) return Span_Array is
         Count  : constant Natural := Natural (V.Element (1));
         Result : Span_Array (1 .. Count);
      begin
         for Q in 1 .. Count loop
            Result (Q) :=
              (F.From_F64 (V (2 + 4 * (Q - 1))),
               F.From_F64 (V (3 + 4 * (Q - 1))),
               F.From_F64 (V (4 + 4 * (Q - 1))),
               F.From_F64 (V (5 + 4 * (Q - 1))));
         end loop;
         return Result;
      end Spans_Of;
      function Tag (E : Error) return String
      is ((case E.Kind is
             when Invalid_Input   => "InvalidInput:" & E.Name.all,
             when Length_Mismatch => "LengthMismatch:" & E.Slice_Name.all,
             when No_Value        => "NoValue"));
      function Img (R : C.T.Response) return Values.Vector
      is (Values.To_Vector (D (R.Shear), 1)
          & D (R.Moment)
          & D (R.Slope)
          & D (R.Deflection));
      --  Given fixture rows of the continuous functions, when replayed, then
      --  every value is within the tolerance of its row.
      procedure Fixtures is
         Ends_Rows, At_Rows : Natural := 0;
         Eps                : constant Long_Float := D (F.Epsilon);
      begin
         for R of Read ("tests/fixtures/beams" & Suffix) loop
            if Image (R.Function_Name) = "continuous_span_ends" then
               declare
                  Sp : constant Span_Array := Spans_Of (R.Ctor);
                  E  : constant Ends_Result := Continuous_Span_Ends (Sp);
                  Y  : Values.Vector;
               begin
                  if E.Success then
                     for X of E.Value loop
                        Y.Append (D (X.Moment_Left));
                        Y.Append (D (X.Moment_Right));
                        Y.Append (D (X.Shear_Left));
                        Y.Append (D (X.Shear_Right));
                     end loop;
                  end if;
                  Check
                    (Replay
                       (R, Y, (if E.Success then "" else Tag (E.Fault)), Eps),
                     "span_ends" & R.Case_Number'Image & Suffix);
                  Ends_Rows := Ends_Rows + 1;
               end;
            elsif Image (R.Function_Name) = "continuous_at" then
               declare
                  Count : constant Natural := Natural (R.Ctor.Element (1));
                  Base  : constant Positive := 2 + 4 * Count;
                  B     : constant S.Response_Result :=
                    Continuous_At
                      (Spans_Of (R.Ctor),
                       Natural (R.Ctor.Element (Base)),
                       F.From_F64 (R.Ctor.Element (Base + 1)),
                       F.From_F64 (R.Ctor.Element (Base + 2)),
                       F.From_F64 (R.Ctor.Element (Base + 3)));
               begin
                  Check
                    (Replay
                       (R,
                        (if B.Success
                         then Img (B.Value)
                         else Values.Empty_Vector),
                        (if B.Success then "" else Tag (B.Fault)),
                        Eps),
                     "at" & R.Case_Number'Image & Suffix);
                  At_Rows := At_Rows + 1;
               end;
            end if;
         end loop;
         Check (Ends_Rows = 12 and At_Rows = 115);
      end Fixtures;
      Two    : constant Span_Array (1 .. 2) :=
        [others => (4.0, 3.0, 0.0, 0.0)];
      procedure Expect (E : Error; Kind : Error_Kind; Name : String := "") is
      begin
         Check
           (E.Kind = Kind
            and then (Name = ""
                      or else (Kind = Invalid_Input
                               and then E.Name.all = Name)));
      end Expect;
      --  Given the doctest spans, when solved, then the results are exact.
      procedure Doctests is
         Ends : constant Ends_Result := Continuous_Span_Ends (Two);
         At_1 : constant S.Response_Result :=
           Continuous_At (Two, 0, 4.0, 1.0, 1.0);
         Ext  : constant Extremes_Result :=
           Continuous_Extremes (Two, 1.0, 1.0);
      begin
         Check (Ends.Success and then Ends.Value (1).Moment_Right = -6.0);
         Check (At_1.Success and then At_1.Value.Moment = -6.0);
         Check (Ext.Success and then Ext.Value (1).Moment.Value = -6.0);
         Check (Ext.Value'Length = 2);
      end Doctests;
      --  Given bad inputs, when solved, then the error and its order agree.
      procedure Errors is
         Empty : constant Span_Array (1 .. 0) := [];
         Good  : constant C.T.Span_Load := (4.0, 3.0, 0.0, 0.0);
         Bad   : constant array (1 .. 8) of C.T.Span_Load :=
           [(0.0, 0.0, 0.0, 0.0),
            (NaN, 0.0, 0.0, 0.0),
            (Inf, 0.0, 0.0, 0.0),
            (4.0, NaN, 0.0, 0.0),
            (4.0, 0.0, Inf, 0.0),
            (4.0, 0.0, 0.0, 5.0),
            (4.0, 0.0, 0.0, -1.0),
            (4.0, 0.0, 0.0, NaN)];
      begin
         Check (not Continuous_Span_Ends (Empty).Success);
         Expect (Continuous_Span_Ends (Empty).Fault, Invalid_Input, "spans");
         Check
           (Error_Text (Continuous_Span_Ends (Empty).Fault)
            = "invalid input spans: must contain at least one span");
         for B of Bad loop
            declare
               Sp : constant Span_Array := [Good, B];
            begin
               Check (not Continuous_Span_Ends (Sp).Success);
               Expect
                 (Continuous_Span_Ends (Sp).Fault, Invalid_Input, "spans");
               Expect
                 (Continuous_At (Sp, 9, 0.0, 0.0, 0.0).Fault,
                  Invalid_Input,
                  "spans");
               Expect
                 (Continuous_Extremes (Sp, 0.0, 0.0).Fault,
                  Invalid_Input,
                  "spans");
            end;
         end loop;
         Expect
           (Continuous_At (Two, 2, 9.0, 0.0, 0.0).Fault,
            Invalid_Input,
            "span");
         Expect
           (Continuous_At (Two, 1, 4.5, 0.0, 0.0).Fault, Invalid_Input, "x");
         Expect
           (Continuous_At (Two, 1, NaN, 1.0, 1.0).Fault, Invalid_Input, "x");
         Expect
           (Continuous_At (Two, 1, 1.0, 0.0, 0.0).Fault, Invalid_Input, "e");
         Expect
           (Continuous_At (Two, 1, 1.0, 1.0, -1.0).Fault, Invalid_Input, "i");
         Expect
           (Continuous_Extremes (Two, Inf, 0.0).Fault, Invalid_Input, "e");
         Expect
           (Continuous_Extremes (Two, 1.0, NaN).Fault, Invalid_Input, "i");
      end Errors;
      --  Given a span with all three load parts, when reactions are requested,
      --  then equilibrium gives exact dyadic values; zero moments stay +0.
      procedure Reactions is
         R : Reactions_Result :=
           Span_Reactions (C.T.Span_Load'(8.0, 2.0, 8.0, 2.0), -4.0, 12.0);
      begin
         Check
           (R.Success
            and then F.To_Bits (R.Value.Force_A) = F.To_Bits (16.0)
            and then F.To_Bits (R.Value.Force_B) = F.To_Bits (8.0)
            and then F.To_Bits (R.Value.Moment_A) = F.To_Bits (0.0)
            and then F.To_Bits (R.Value.Moment_B) = F.To_Bits (0.0));
         R := Span_Reactions (C.T.Span_Load'(8.0, 2.0, 8.0, 2.0), 12.0, -4.0);
         Check
           (R.Success
            and then F.To_Bits (R.Value.Moment_A) = F.To_Bits (0.0)
            and then F.To_Bits (R.Value.Moment_B) = F.To_Bits (0.0));
         Check
           (not Span_Reactions
                  (C.T.Span_Load'(F.Max_Value, F.Max_Value, 0.0, 0.0),
                   0.0,
                   0.0)
                  .Success);
      end Reactions;
      --  Given a long span, when the end moments overflow, then No_Value.
      procedure Overflow is
         Big : constant Span_Array (1 .. 2) :=
           [others => (F.Max_Value / 2.0, 1.0, 0.0, 0.0)];
      begin
         Expect (Continuous_Span_Ends (Big).Fault, No_Value);
         Expect (Continuous_At (Big, 0, 1.0, 1.0, 1.0).Fault, No_Value);
      end Overflow;
   begin
      Fixtures;
      Doctests;
      Errors;
      Reactions;
      Overflow;
   end Checks;
   procedure Single is new Checks (Float);
   procedure Double is new Checks (Long_Float);
begin
   Single;
   Double;
end Continuous_Tests;
