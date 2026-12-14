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

      overriding
      procedure Register_Tests (T : in out Test_Case) is
         use AUnit.Test_Cases;
      begin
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
