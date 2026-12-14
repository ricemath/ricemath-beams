with AUnit.Assertions; use AUnit.Assertions;
with Ricemath_Beams;   use Ricemath_Beams;
with Ricemath_Beams.Float_Types;

package body Ricemath_Beams_Tests is
   Cargo_Version : constant String :=
     "0.1.1";  --  equals the version of Cargo.toml

   N_X : aliased constant String := "x";
   R_F : aliased constant String := "must be finite";
   R_P : aliased constant String := "must be finite and greater than 0";
   R_N : aliased constant String := "a result is not finite in the type";

   pragma
     Warnings
       (Off, "condition is always True", Reason => "both sides are constants");

   procedure Test_Version (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (Version = Cargo_Version, "Version differs from Cargo.toml");
   end Test_Version;

   procedure Test_Texts (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert
        (Error_Text (Invalid (N_X'Access, R_F'Access))
         = "invalid input x: must be finite",
         "invalid input text");
      Assert
        (Error_Text (Invalid (N_X'Access, R_P'Access))
         = "invalid input x: must be finite and greater than 0",
         "positive text");
      Assert
        (Error_Text (Mismatch (N_X'Access, 3, 2))
         = "slice x has length 2, needed is 3",
         "length mismatch text");
      Assert
        (Error_Text (No_Value_Error (R_N'Access))
         = "no value: a result is not finite in the type",
         "no value text");
   end Test_Texts;

   procedure Test_Types (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      use Ricemath_Beams.Float_Types;
      S : constant Single.Extreme := (Value => 1.0, X => 2.0);
      D : constant Double.Extreme := (Value => 1.0, X => 2.0);
   begin
      Assert
        (S.X = 2.0 and then D.X = 2.0, "instances for Float and Long_Float");
      Assert
        (Single.Supports'Pos (Single.Fixed_Simple) = 3,
         "Supports has four values");
   end Test_Types;

   overriding
   procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases;
   begin
      Registration.Register_Routine
        (T, Test_Version'Access, "Version equals Cargo.toml");
      Registration.Register_Routine
        (T, Test_Texts'Access, "Error text equals the Rust Display text");
      Registration.Register_Routine
        (T, Test_Types'Access, "Types for Float and Long_Float");
   end Register_Tests;

   overriding
   function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Ricemath_Beams");
   end Name;
end Ricemath_Beams_Tests;
