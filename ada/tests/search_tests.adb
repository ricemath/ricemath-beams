with AUnit.Test_Cases;
with AUnit.Assertions;
with GNAT.Source_Info;
with Interfaces;
use type Interfaces.Unsigned_64;
with Fixture_Replay; use Fixture_Replay;
with Ricemath_Beams; use Ricemath_Beams;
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
      L, A, P    : Real := 0.0;
      Uniform    : Boolean := False;
      Mode       : Natural := 0;
      Calls      : Natural := 0;
      Fail_At    : Natural := 1;
      Failure    : aliased constant String := "at failed";
      C2         : constant Long_Float := 2.0;
      C3         : constant Long_Float := 3.0;
      C6         : constant Long_Float := 6.0;
      C24        : constant Long_Float := 24.0;
      Root       : Real := 0.0;
      Slope_Only : Boolean := False;
      Inf        : constant Real := F.From_Bits (F.To_Bits (F.Max_Value) + 1);
      procedure Check
        (Ok : Boolean; Where : String := GNAT.Source_Info.Source_Location) is
      begin
         AUnit.Assertions.Assert (Ok, Where);
      end Check;
      --  Test beams use the checked response forms from src/simple.rs.
      function Simple_Response (X, E, I : Real) return Response_Result is
         Xi               : constant Real := X / L;
         XR               : constant Real := (L - X) / L;
         Q                : constant Real := Xi * XR;
         Alpha            : constant Real := A / L;
         Beta             : constant Real := (L - A) / L;
         AB2              : constant Real := Real (C2) * Alpha * Beta;
         Load             : constant Real := (if Uniform then P * L else P);
         FM               : constant Real := Load * L;
         FT               : constant Real := (FM / E) * (L / I);
         FD               : constant Real := FT * L;
         U                : constant Real := (if X < A then Beta else Alpha);
         V                : constant Real := (if X < A then Alpha else Beta);
         Z                : constant Real := (if X < A then Xi else XR);
         D_X              : constant Real :=
           (if X < A then (A - X) / L else (X - A) / L);
         V_S, M, Theta, D : Real;
      begin
         if Uniform then
            V_S := (XR - Xi) / Real (C2);
            M := Q / Real (C2);
            Theta := -(XR - Xi) * (1.0 + Real (C2) * Q) / Real (C24);
            D := -Q * (1.0 + Q) / Real (C24);
         else
            V_S := (if X < A then U else -U);
            M := U * Z;
            Theta :=
              (if X < A then -U else U)
              * (V * (1.0 + U) - Real (C3) * Z * Z)
              / Real (C6);
            D := -U * Z * (D_X * (V + Z) + AB2) / Real (C6);
         end if;
         return (True, (Load * V_S, FM * M, FT * Theta, FD * D));
      end Simple_Response;
      function At_Position (X, E, I : Real) return Response_Result is
      begin
         Calls := Calls + 1;
         if Mode = 2 and then Calls = Fail_At then
            return (False, No_Value_Error (Failure'Unrestricted_Access));
         elsif Mode = 0 then
            return Simple_Response (X, E, I);
         elsif Mode = 4 then
            if Calls = Fail_At then
               return (False, No_Value_Error (Failure'Unrestricted_Access));
            end if;
            return
              (True,
               ((if Slope_Only then 1.0 else Root - X),
                -(X - Root)**2,
                X - Root,
                (X - Root)**2 - 1.0));
         elsif Mode = 5 then
            return (True, (0.0, Inf, 0.0, 0.0));
         elsif Mode = 6 then
            return (True, ((if X <= Root then -1.0 else 1.0), 0.0, 0.0, 0.0));
         elsif Mode = 7 then
            return (True, (0.0, 0.0, 0.0, Inf));
         end if;
         return
           (True,
            (case Mode is
               when 1      =>
                 (1.0, (if X < 2.5 then X else X - 2.0), 0.0, 0.0),
               when 3      =>
                 (0.0, (if Calls = 1 then 2.0 else -2.0), 0.0, 0.0),
               when others => (0.0, 0.0, 0.0, 0.0)));
      end At_Position;
      function Run
        (E, I : Real := 1.0; Couples : Real_Array := []) return Result
      is (Search_Extremes (L, E, I, Couples, At_Position'Access));
      --  Given Rust search fixture rows, when replayed, then values and error names agree.
      procedure Fixtures is
         Suffix : constant String :=
           (if Real'Machine_Mantissa = 24 then "_f32.tsv" else ".tsv");
         Counts : array (Boolean) of Natural := [others => 0];
         Errors : Natural := 0;
         B      : Result;
         Y      : Values.Vector;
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
                     (if B.Success
                      then ""
                      elsif B.Fault.Kind = Invalid_Input
                      then "InvalidInput:" & B.Fault.Name.all
                      else "NoValue"),
                     F.To_F64 (F.Epsilon)),
                  Image (R.Function_Name) & R.Case_Number'Image & Suffix);
               Counts (Uniform) := Counts (Uniform) + 1;
            end if;
         end loop;
         Check (Counts = [25, 14] and Errors = 4);
      end Fixtures;
      --  Given mirrored point loads, when searched, then deflection extrema mirror.
      procedure Mirrors is
         Left, Right : S.T.Extremes;
         Tol         : constant Real :=
           Real'Max (Real (1.0E-12), 32.0 * F.Epsilon);
      begin
         L := 10.0;
         P := 3.0;
         Uniform := False;
         for Pos of Real_Array'[1.0, 2.5, 4.0] loop
            A := Pos;
            Left := Run.Value;
            A := L - Pos;
            Right := Run.Value;
            Check
              (abs (Left.Deflection.X + Right.Deflection.X - L) <= Tol * L);
            Check
              (abs (Left.Deflection.Value - Right.Deflection.Value)
               <= Tol * abs Left.Deflection.Value);
         end loop;
      end Mirrors;
      --  Given invalid inputs, when searched, then checks precede all callback calls.
      procedure Invalid_Inputs is
         NaN : constant Real := F.From_Bits (F.To_Bits (F.Max_Value) + 2);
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
         for Value of Real_Array'[NaN, Inf, -Inf, -1.0, -0.0] loop
            Bad (Value, 0.0, -1.0, "e");
            Bad (1.0, Value, -1.0, "i");
         end loop;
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
         --  Given callback errors, when searched, then their text survives.
         Mode := 2;
         for N of Real_Array'[1.0, 2.0, 3.0, 66.0, 67.0, 68.0] loop
            Fail_At := Natural (N);
            Calls := 0;
            B := Run (Couples => [0.0, 2.5]);
            Check (not B.Success and then B.Fault.Kind = No_Value);
            Check (B.Fault.No_Value_Reason.all = "at failed");
         end loop;
      end Jumps_And_Ties;
      --  Given roots on and inside panels, when bisected, then slope roots win.
      procedure Roots_And_Errors is
         B : Result;
      begin
         L := 1.0;
         Mode := 4;
         Fail_At := Natural'Last;
         for Pos of Real_Array'[0.0, 0.3, 0.5, 1.0] loop
            Root := Pos;
            Calls := 0;
            B := Run;
            Check (B.Success);
            Check (B.Value.Deflection.Value = -1.0);
            --  Rounded equal values may select an earlier neighbouring position.
            Check (abs (B.Value.Deflection.X - Root) <= F.Sqrt (F.Epsilon));
            Check (Calls <= 65 + 64 * 2 * 200);
         end loop;
         --  Given a callback failure inside a bracket, preserve its error text.
         Root := 0.3;
         Fail_At := 22;
         for Only_Slope in Boolean loop
            Slope_Only := Only_Slope;
            Calls := 0;
            B := Run;
            Check (Calls = Fail_At);
            Check (not B.Success and then B.Fault.Kind = No_Value);
            Check (B.Fault.No_Value_Reason.all = "at failed");
         end loop;
      end Roots_And_Errors;
      --  Given adjacent panel floats, when searched, then no midpoint is evaluated.
      procedure Adjacent_Panels is
         B : Result;
      begin
         Mode := 6;
         L := F.From_Bits (64);
         for Bits in Interfaces.Unsigned_64 range 31 .. 32 loop
            Root := F.From_Bits (Bits);
            Calls := 0;
            B := Run;
            Check (B.Success and Calls = 65);
            Check (B.Value.Moment.X = 0.0 and B.Value.Deflection.X = 0.0);
         end loop;
      end Adjacent_Panels;
      --  Given nonfinite selected values, when checked, then No_Value is returned.
      procedure Nonfinite_Results is
         B : Result;
      begin
         L := 1.0;
         for M of Real_Array'[5.0, 7.0] loop
            Mode := Natural (M);
            B := Run;
            Check (not B.Success and then B.Fault.Kind = No_Value);
            Check
              (B.Fault.No_Value_Reason.all
               = "a result is not finite in the type");
         end loop;
      end Nonfinite_Results;
   begin
      Fixtures;
      Mirrors;
      Invalid_Inputs;
      Jumps_And_Ties;
      Roots_And_Errors;
      Adjacent_Panels;
      Nonfinite_Results;
   end Checks;
   procedure Single is new Checks (Float);
   procedure Double is new Checks (Long_Float);
begin
   Single;
   Double;
end Search_Tests;
