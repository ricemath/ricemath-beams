with Document_Tests;
with Search_Tests;
with Continuous_Tests;
with Stiffness_Tests;
with Superposition_Tests;
with Influence_Moving_Tests;
with Interfaces;
use type Interfaces.Unsigned_64;
with Ada.Containers;
use type Ada.Containers.Count_Type;
with Ada.Exceptions;
with Fixture_Replay;
with Ricemath_Beams.Floats;
with AUnit.Assertions; use AUnit.Assertions;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Suites;
with AUnit.Test_Cases;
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
        "0.1.2";  --  equals the version of Cargo.toml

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

      --  Given both precisions, when Go helper values run, Rust bits agree.
      generic
         type Real is digits <>;
      procedure Helpers (T : in out AUnit.Test_Cases.Test_Case'Class);
      procedure Helpers (T : in out AUnit.Test_Cases.Test_Case'Class) is
         pragma Unreferenced (T);
         package F is new Ricemath_Beams.Floats (Real);
         Inf : constant Interfaces.Unsigned_64 := F.To_Bits (F.Max_Value) + 1;
      begin
         Assert (F.To_Bits (F.Sqrt (4.0)) = F.To_Bits (2.0), "sqrt 4");
         Assert (F.To_Bits (F.Sqrt (9.0)) = F.To_Bits (3.0), "sqrt 9");
         Assert (F.To_Bits (F.Absolute (-0.0)) = 0, "absolute zero");
         Assert (F.Absolute (-2.5) = 2.5, "absolute value");
         Assert (F.To_F64 (F.From_F64 (0.5)) = 0.5, "conversion");
         Assert (F.Is_NaN (F.Sqrt (-1.0)), "negative root");
         Assert (not F.Is_Finite (F.From_Bits (Inf)), "infinity");
      end Helpers;
      procedure Test_Single is new Helpers (Float);
      procedure Test_Double is new Helpers (Long_Float);
      procedure Test_Types (T : in out AUnit.Test_Cases.Test_Case'Class) is
         S : constant Single.Extreme := (Value => 1.0, X => 2.0);
         D : constant Double.Extreme := (Value => 1.0, X => 2.0);
      begin
         Test_Single (T);
         Test_Double (T);
         Assert
           (S.X = 2.0 and then D.X = 2.0,
            "instances for Float and Long_Float");
         Assert
           (Single.Supports'Pos (Single.Fixed_Simple) = 3,
            "Supports has four values");
      end Test_Types;

      --  Given fixture files, when read and replayed, counts and bounds agree.
      procedure Fixtures (T : in out AUnit.Test_Cases.Test_Case'Class) is
         pragma Unreferenced (T);
         use Fixture_Replay;
         Data   : constant Rows.Vector := Read ("tests/fixtures/beams.tsv");
         Wanted : Row := Data.First_Element;
      begin
         Assert
           (Data.Length = Read ("go/testdata/fixtures/beams.tsv").Length,
            "f64 rows");
         Assert
           (Read ("tests/fixtures/beams_f32.tsv").Length
            = Read ("go/testdata/fixtures/beams_f32.tsv").Length,
            "f32 rows");
         Assert
           (Replay
              (Wanted, Wanted.Oracle, Image (Wanted.Error_Tag), 2.0**(-52)),
            "replay");
         Assert
           (Matches (1.0 + 2.0**(-52), 1.0, 1.0, 1.0, 2.0**(-52)), "bound");
         Assert
           (not Matches (1.5, 1.0, 1.0, 1.0, 2.0**(-52)), "outside bound");
         begin
            Wanted := Parse ("bad", 17);
            Assert (False, Image (Wanted.What));
         exception
            when E : Fixture_Error =>
               Assert
                 (Ada.Exceptions.Exception_Message (E) = "bad fixture line 17",
                  "line");
         end;
      end Fixtures;
      overriding
      procedure Register_Tests (T : in out Test_Case) is
         use AUnit.Test_Cases;
      begin
         Registration.Register_Routine
           (T, Document_Tests.Checks'Access, "Ada user page and example");
         Registration.Register_Routine
           (T, Search_Tests'Access, "Bounded search");
         Registration.Register_Routine
           (T, Continuous_Tests'Access, "Continuous beams");
         Registration.Register_Routine
           (T, Stiffness_Tests'Access, "General stiffness method");
         Registration.Register_Routine
           (T, Superposition_Tests'Access, "Loaded beams");
         Registration.Register_Routine
           (T, Influence_Moving_Tests'Access, "Influence and moving loads");
         Registration.Register_Routine
           (T, Fixtures'Unrestricted_Access, "Fixture reader and replay");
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
