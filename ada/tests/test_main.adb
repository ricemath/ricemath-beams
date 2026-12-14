with Interfaces;
use type Interfaces.Unsigned_64;
with Ada.Containers;
use type Ada.Containers.Count_Type;
with Fixture_Replay;
with Ada.Exceptions;
with Ada.Strings.Fixed;
with AUnit.Assertions; use AUnit.Assertions;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Suites;
with AUnit.Test_Cases;
with Ricemath_Beams.Floats;
with Ricemath_Beams;   use Ricemath_Beams;

procedure Test_Main is
   package Ricemath_Beams_Tests is
      type Test_Case is new AUnit.Test_Cases.Test_Case with null record;
      overriding
      procedure Register_Tests (T : in out Test_Case);
      overriding
      function Name (T : Test_Case) return AUnit.Message_String;
   end Ricemath_Beams_Tests;

   package body Ricemath_Beams_Tests is
      Cargo_Version : constant String :=
        "0.1.1";  --  equals the version of Cargo.toml

      N_X : aliased constant String := "x";
      R_F : aliased constant String := "must be finite";
      R_P : aliased constant String := "must be finite and greater than 0";
      R_N : aliased constant String := "a result is not finite in the type";

      pragma
        Warnings
          (Off,
           "condition is always True",
           Reason => "both sides are constants");

      procedure Test_Version (T : in out AUnit.Test_Cases.Test_Case'Class) is
         pragma Unreferenced (T);
      begin
         Assert (Version = Cargo_Version, "Version differs from Cargo.toml");
      end Test_Version;

      procedure Test_Texts (T : in out AUnit.Test_Cases.Test_Case'Class) is
         pragma Unreferenced (T);
      begin
         Assert
           (Error_Text
              (Invalid (N_X'Unrestricted_Access, R_F'Unrestricted_Access))
            = "invalid input x: must be finite",
            "invalid input text");
         Assert
           (Error_Text
              (Invalid (N_X'Unrestricted_Access, R_P'Unrestricted_Access))
            = "invalid input x: must be finite and greater than 0",
            "positive text");
         Assert
           (Error_Text (Mismatch (N_X'Unrestricted_Access, 3, 2))
            = "slice x has length 2, needed is 3",
            "length mismatch text");
         Assert
           (Error_Text (No_Value_Error (R_N'Unrestricted_Access))
            = "no value: a result is not finite in the type",
            "no value text");
      end Test_Texts;

      procedure Test_Types (T : in out AUnit.Test_Cases.Test_Case'Class) is
         pragma Unreferenced (T);
         S : constant Single.Extreme := (Value => 1.0, X => 2.0);
         D : constant Double.Extreme := (Value => 1.0, X => 2.0);
      begin
         Assert
           (S.X = 2.0 and then D.X = 2.0,
            "instances for Float and Long_Float");
         Assert
           (Single.Supports'Pos (Single.Fixed_Simple) = 3,
            "Supports has four values");
      end Test_Types;

      --  Given both precisions, when helpers run, then Rust flags and bits agree.
      generic
         type Real is digits <>;
      procedure Check_Floats;
      procedure Check_Floats is
         package F is new Ricemath_Beams.Floats (Real);
         Single : constant Boolean := Real'Machine_Mantissa = 24;
         Inf    : constant Interfaces.Unsigned_64 :=
           (if Single then 16#7f80_0000# else 16#7ff0_0000_0000_0000#);
      begin
         Assert (F.To_Bits (F.Absolute (-0.0)) = 0, "abs negative zero");
         Assert (F.Absolute (-2.5) = 2.5, "abs");
         Assert (F.To_F64 (F.From_F64 (0.5)) = 0.5, "conversion");
         Assert (F.Epsilon = 2.0**(1 - F.Mantissa_Digits), "epsilon");
         Assert (F.To_Bits (F.Max_Value) = Inf - 1, "max");
         Assert (F.Is_NaN (F.From_Bits (Inf + 1)), "NaN");
         Assert (not F.Is_Finite (F.From_Bits (Inf)), "infinity");
         Assert (F.Is_Finite (F.Max_Value), "finite");
      end Check_Floats;
      procedure Test_Floats (T : in out AUnit.Test_Cases.Test_Case'Class) is
         pragma Unreferenced (T);
         procedure Single is new Check_Floats (Float);
         procedure Double is new Check_Floats (Long_Float);
         package F is new Ricemath_Beams.Floats (Float);
      begin
         Single;
         Double;
         Assert (F.To_Bits (F.From_F64 (0.1)) = 16#3dcc_cccd#, "rounding");
         Assert
           (F.To_Bits (F.From_F64 (Long_Float'Last)) = 16#7f80_0000#,
            "overflow");
         Assert
           (F.To_Bits (F.From_F64 (-Long_Float'Last)) = 16#ff80_0000#,
            "negative overflow");
      end Test_Floats;

      --  Given each fixture, when read, then its row count equals Go.
      procedure Test_Fixtures (T : in out AUnit.Test_Cases.Test_Case'Class) is
         pragma Unreferenced (T);
         use Fixture_Replay;
         A   : constant Rows.Vector := Read ("tests/fixtures/beams.tsv");
         B   : constant Rows.Vector := Read ("tests/fixtures/beams_f32.tsv");
         Eps : constant Long_Float := 2.0**(-52);
         Inf : constant Long_Float := Numbers ("inf") (1);
         function Evaluate (Ctor, Call : Values.Vector) return Outcome is
            pragma Unreferenced (Call);
         begin
            return (Ctor, Fixture_Replay.Text.Null_Unbounded_String);
         end Evaluate;
         function Run is new Replay (Evaluate);
         R   : Report;
      begin
         Assert (Natural (A.Length) = 5489, "f64 count differs from Go");
         Assert (Natural (B.Length) = 5374, "f32 count differs from Go");
         Assert (Matches (1.0, 1.0, 0.0, 0.0, Eps), "exact value");
         Assert (Matches (1.0 + Eps, 1.0, 1.0, 1.0, Eps), "inclusive bound");
         Assert
           (not Matches (1.0 + 2.0 * Eps, 1.0, 1.0, 1.0, Eps),
            "outside bound");
         Assert (not Matches (Numbers ("nan") (1), 1.0, 1.0, 1.0, Eps), "NaN");
         Assert (not Matches (Inf, 1.0, Inf, 0.0, Eps), "infinite output");
         Assert (Matches (1.0, 2.0, Inf, 0.0, Eps), "infinite scale");
         Assert
           (Matches (1.0, 2.0, -Inf, 0.0, Eps), "negative infinite scale");
         Assert (Numbers ("-").Is_Empty, "absent list");
         Assert (Numbers ("1.25;2.5", ';').Length = 2, "separator");
         for Item of A loop
            declare
               Data : Rows.Vector;
               Copy : Row := Item;
            begin
               Copy.Ctor := Copy.Oracle;
               Data.Append (Copy);
               begin
                  R :=
                    Run
                      (Data,
                       Image (Copy.Function_Name),
                       Image (Copy.What),
                       Eps);
                  Assert (R.Count = 1 and then R.Errors = 0, "value report");
                  Assert
                    (Fixture_Replay.Text.Length (Copy.Error_Tag) = 0,
                     "error not rejected");
               exception
                  when Fixture_Error =>
                     Assert
                       (Fixture_Replay.Text.Length (Copy.Error_Tag) > 0,
                        "unexpected rejection");
               end;
            end;
         end loop;
      end Test_Fixtures;

      --  Given a bad row, when parsed, then the error names its line.
      procedure Test_Bad_Row (T : in out AUnit.Test_Cases.Test_Case'Class) is
         pragma Unreferenced (T);
         use Fixture_Replay;
         R : Row;
      begin
         R := Parse ("bad", 17);
         Assert (False, "accepted: " & Image (R.Function_Name));
      exception
         when E : Fixture_Error =>
            Assert
              (Ada.Strings.Fixed.Index
                 (Ada.Exceptions.Exception_Message (E), "17")
               > 0,
               "missing line");
      end Test_Bad_Row;

      overriding
      procedure Register_Tests (T : in out Test_Case) is
         use AUnit.Test_Cases;

      begin
         Registration.Register_Routine
           (T, Test_Floats'Unrestricted_Access, "Floats");
         Registration.Register_Routine
           (T, Test_Fixtures'Unrestricted_Access, "Fixtures");
         Registration.Register_Routine
           (T, Test_Bad_Row'Unrestricted_Access, "Bad rows");
         Registration.Register_Routine
           (T, Test_Version'Unrestricted_Access, "Version equals Cargo.toml");
         Registration.Register_Routine
           (T,
            Test_Texts'Unrestricted_Access,
            "Error text equals the Rust Display text");
         Registration.Register_Routine
           (T,
            Test_Types'Unrestricted_Access,
            "Types for Float and Long_Float");
      end Register_Tests;

      overriding
      function Name (T : Test_Case) return AUnit.Message_String is
         pragma Unreferenced (T);
      begin
         return AUnit.Format ("Ricemath_Beams");
      end Name;
   end Ricemath_Beams_Tests;

   TC : aliased Ricemath_Beams_Tests.Test_Case;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test (TC'Unrestricted_Access);
      return Result;
   end Suite;

   procedure Run is new AUnit.Run.Test_Runner (Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
begin
   Run (Reporter);
end Test_Main;
