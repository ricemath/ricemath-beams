with AUnit.Test_Cases;
with AUnit.Assertions; use AUnit.Assertions;
with GNAT.Source_Info;
with Interfaces;
use type Interfaces.Unsigned_64;
with Fixture_Replay;   use Fixture_Replay;
with Ricemath_Beams;   use Ricemath_Beams;
with Ricemath_Beams.Floats;
with Ricemath_Beams.Search;

procedure Search_Tests (T : in out AUnit.Test_Cases.Test_Case'Class) is
   pragma Unreferenced (T);
   generic
      type Real is digits <>;
   procedure Checks;
   procedure Checks is
      package F is new Ricemath_Beams.Floats (Real);
      package S is new Ricemath_Beams.Search (Real);
      use S;
      use type Values.Vector;
      L        : Real := 10.0;
      A        : Real := 4.0;
      P        : Real := 3.0;
      Uniform  : Boolean := False;
      Mode     : Natural := 0;
      Calls    : Natural := 0;
      Fail_At  : Natural := 1;
      Failure  : aliased constant String := "at failed";
      C2       : constant Long_Float := 2.0;
      C3       : constant Long_Float := 3.0;
      C6       : constant Long_Float := 6.0;
      C24      : constant Long_Float := 24.0;
      procedure Check
        (Ok : Boolean; Where : String := GNAT.Source_Info.Source_Location) is
      begin
         Assert (Ok, Where);
      end Check;
      --  Test beams use the checked response forms from src/simple.rs.
      function Simple_Response (X, E, I : Real) return Response_Result is
         Xi                 : constant Real := X / L;
         XR                 : constant Real := (L - X) / L;
         Q                  : constant Real := Xi * XR;
         Force              : constant Real := (if Uniform then P * L else P);
         FM                 : constant Real := Force * L;
         FT                 : constant Real := (FM / E) * (L / I);
         FD                 : constant Real := FT * L;
         U                  : constant Real :=
           (if X < A then (L - A) / L else A / L);
         V                  : constant Real :=
           (if X < A then A / L else (L - A) / L);
         Z                  : constant Real := (if X < A then Xi else XR);
         Distance           : constant Real :=
           (if X < A then (A - X) / L else (X - A) / L);
         Shear, M, Slope, D : Real;
      begin
         if Uniform then
            Shear := (XR - Xi) / Real (C2);
            M := Q / Real (C2);
            Slope := -(XR - Xi) * (1.0 + Real (C2) * Q) / Real (C24);
            D := -Q * (1.0 + Q) / Real (C24);
         else
            Shear := (if X < A then U else -U);
            M := U * Z;
            Slope :=
              (if X < A then -U else U)
              * (V * (1.0 + U) - Real (C3) * Z * Z)
              / Real (C6);
            D :=
              -U
              * Z
              * (Distance * (V + Z) + Real (C2) * (A / L) * ((L - A) / L))
              / Real (C6);
         end if;
         return (True, (Force * Shear, FM * M, FT * Slope, FD * D));
      end Simple_Response;
      Infinity : constant Real := F.From_Bits (F.To_Bits (F.Max_Value) + 1);
      function At_Position (X, E, I : Real) return Response_Result is
         R : S.T.Response;
      begin
         Calls := Calls + 1;
         if (Mode = 2 and then Calls = Fail_At)
           or else (Mode = 6 and then Calls = 3)
         then
            return (False, No_Value_Error (Failure'Unrestricted_Access));
         end if;
         case Mode is
            when 1      =>
               R := (1.0, (if X < 2.5 then X else X - 2.0), 0.0, 0.0);

            when 2      =>
               R := (0.0, 0.0, 0.0, 0.0);

            when 3      =>
               R := (0.0, (if Calls = 1 then 2.0 else -2.0), 0.0, 0.0);

            when 4      =>
               R := (0.0, Infinity, 0.0, 0.0);

            when 5      =>
               R :=
                 (A - X,
                  -1.0 / (1.0 + (X - A) * (X - A)),
                  2.3456 - X,
                  1.0 / (1.0 + (X - 2.3456) * (X - 2.3456)));

            when 6      =>
               R := (1.0 / 128.0 - X, 0.0, 0.0, 0.0);

            when 7      =>
               R := ((if X = 0.0 then -1.0 else 1.0), 0.0, 0.0, 0.0);

            when others =>
               return Simple_Response (X, E, I);
         end case;
         return (True, R);
      end At_Position;
      function Run
        (E, I : Real := 1.0; Couples : Real_Array := []) return Result
      is (Search_Extremes (L, E, I, Couples, At_Position'Access));
      function Tag (Fault : Error) return String
      is (case Fault.Kind is
            when Invalid_Input   => "InvalidInput:" & Fault.Name.all,
            when Length_Mismatch => "LengthMismatch:" & Fault.Slice_Name.all,
            when No_Value        => "NoValue");
      --  Given Rust search fixture rows, when replayed, then values and error names agree.
      procedure Fixtures is
         Suffix                             : constant String :=
           (if Real'Machine_Mantissa = 24 then "_f32.tsv" else ".tsv");
         Point_Count, Uniform_Count, Errors : Natural := 0;
         B                                  : Result;
         Y                                  : Values.Vector;
      begin
         for R of Read ("tests/fixtures/beams" & Suffix) loop
            if Image (R.Function_Name) in "simple_point" | "simple_uniform"
              and then Image (R.What) = "extremes"
            then
               L := F.From_F64 (R.Ctor (1));
               Uniform := Image (R.Function_Name) = "simple_uniform";
               A := (if Uniform then 0.0 else F.From_F64 (R.Ctor (2)));
               P := F.From_F64 (R.Ctor ((if Uniform then 2 else 3)));
               B := Run (F.From_F64 (R.Call (1)), F.From_F64 (R.Call (2)));
               Y.Clear;
               if B.Success then
                  Y :=
                    Values.To_Vector (F.To_F64 (B.Value.Moment.Value), 1)
                    & F.To_F64 (B.Value.Moment.X)
                    & F.To_F64 (B.Value.Deflection.Value)
                    & F.To_F64 (B.Value.Deflection.X);
               else
                  Errors := Errors + 1;
               end if;
               Check
                 (Replay
                    (R,
                     Y,
                     (if B.Success then "" else Tag (B.Fault)),
                     F.To_F64 (F.Epsilon)),
                  Image (R.Function_Name) & R.Case_Number'Image & Suffix);
               if Uniform then
                  Uniform_Count := Uniform_Count + 1;
               else
                  Point_Count := Point_Count + 1;
               end if;
            end if;
         end loop;
         Check (Point_Count = 25 and Uniform_Count = 14 and Errors = 4);
      end Fixtures;
      --  Given mirrored point loads, when searched, then deflection extrema mirror.
      procedure Mirrors is
         Left, Right : Result;
         Tol         : constant Real :=
           Real'Max (Real (1.0E-12), 32.0 * F.Epsilon);
      begin
         L := 10.0;
         P := 3.0;
         Uniform := False;
         for Pos of Real_Array'[1.0, 2.5, 4.0] loop
            A := Pos;
            Left := Run;
            A := L - Pos;
            Right := Run;
            Check (Left.Success and Right.Success);
            Check
              (abs (Left.Value.Deflection.X + Right.Value.Deflection.X - L)
               <= Tol * L);
            Check
              (abs (Left.Value.Deflection.Value - Right.Value.Deflection.Value)
               <= Tol * abs Left.Value.Deflection.Value);
         end loop;
      end Mirrors;
      --  Given invalid inputs, when searched, then checks precede all callback calls.
      procedure Invalid_Inputs is
         NaN : constant Real := F.From_Bits (F.To_Bits (Infinity) + 1);
         B   : Result;
         procedure Bad (E, I, C : Real; Name : String) is
         begin
            Calls := 0;
            B := Run (E, I, [C]);
            Check (not B.Success and then B.Fault.Kind = Invalid_Input);
            Check (B.Fault.Name.all = Name and Calls = 0);
            Check
              (B.Fault.Reason.all
               = (if Name = "couples"
                  then "must be finite and inside the beam"
                  else "must be finite and greater than 0"));
         end Bad;
      begin
         Bad (0.0, 0.0, -1.0, "e");
         Bad (1.0, NaN, -1.0, "i");
         for C of Real_Array'[NaN, -0.5, 10.5] loop
            Bad (1.0, 1.0, C, "couples");
         end loop;
      end Invalid_Inputs;
      --  Given a couple jump, when both sides count, then its left limit wins.
      procedure Jumps_And_Ties is
         B : Result;
      begin
         L := 4.0;
         Mode := 1;
         B := Run (Couples => [2.5]);
         Check
           (B.Success
            and then abs (B.Value.Moment.Value - 2.5)
                     <= 4.0 * F.Epsilon * 2.5);
         Check (B.Value.Moment.X < 2.5);
         B := Run;
         Check (B.Value.Moment.Value = 4.0 * 39.0 / 64.0);
         Check (B.Value.Moment.X = B.Value.Moment.Value);
         Mode := 3;
         Calls := 0;
         B := Run (Couples => [4.0, 0.0, 2.0]);
         Check (B.Value.Moment.Value = 2.0 and B.Value.Moment.X = 0.0);
         Check (B.Value.Deflection.X = 0.0);
      end Jumps_And_Ties;
      --  Given callback errors at candidates, when searched, then their text survives.
      procedure Callback_Errors is
         B : Result;
      begin
         Mode := 2;
         for N of Real_Array'[1.0, 2.0, 3.0, 66.0, 67.0, 68.0] loop
            Fail_At := Natural (N);
            Calls := 0;
            B := Run (Couples => [0.0, 2.5]);
            Check (not B.Success and then B.Fault.Kind = No_Value);
            Check (B.Fault.No_Value_Reason.all = "at failed");
         end loop;
         Mode := 6;
         Calls := 0;
         B := Run;
         Check (not B.Success and then B.Fault.Kind = No_Value);
         Check (Calls = 3 and then B.Fault.No_Value_Reason.all = "at failed");
      end Callback_Errors;
      --  Given roots in panels, when bisected, then their signed maxima are found.
      procedure Roots_And_Limits is
         B : Result;
      begin
         Mode := 5;
         for Pos of Real_Array'[0.0, 1.25, 1.2345, 4.0] loop
            A := Pos;
            B := Run;
            Check (B.Success);
            Check (B.Value.Moment.Value = -1.0);
            Check (abs (B.Value.Moment.X - Pos) <= 4.0 * F.Epsilon);
            Check (B.Value.Deflection.Value = 1.0);
            Check (abs (B.Value.Deflection.X - 2.3456) <= 4.0 * F.Epsilon);
         end loop;
         Mode := 4;
         B := Run;
         Check (not B.Success and then B.Fault.Kind = No_Value);
         Check
           (B.Fault.No_Value_Reason.all
            = "a result is not finite in the type");
         Mode := 7;
         L := F.From_Bits (1);
         Calls := 0;
         B := Run;
         Check (B.Success and then Calls = 65);
         Check (B.Value.Moment.X = 0.0 and B.Value.Deflection.X = 0.0);
      end Roots_And_Limits;
   begin
      Fixtures;
      Mirrors;
      Invalid_Inputs;
      Jumps_And_Ties;
      Callback_Errors;
      Roots_And_Limits;
   end Checks;
   procedure Single is new Checks (Float);
   procedure Double is new Checks (Long_Float);
begin
   Single;
   Double;
end Search_Tests;
