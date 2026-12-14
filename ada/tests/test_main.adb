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
      procedure Test_Floats (T : in out AUnit.Test_Cases.Test_Case'Class) is
         pragma Unreferenced (T);
         package F is new Ricemath_Beams.Floats (Float);
         package D is new Ricemath_Beams.Floats (Long_Float);
      begin
         Assert (F.To_Bits (F.Absolute (-0.0)) = 0, "f32 abs negative zero");
         Assert (D.To_Bits (D.Absolute (-0.0)) = 0, "f64 abs negative zero");
         Assert (F.Absolute (-2.5) = 2.5, "f32 abs");
         Assert (D.From_F64 (0.5) = 0.5, "f64 conversion");
         Assert
           (F.To_Bits (F.From_F64 (0.1)) = 16#3dcc_cccd#, "f32 conversion");
         Assert (F.To_F64 (0.5) = 0.5, "exact widening");
         Assert
           (F.To_Bits (F.From_F64 (Long_Float'Last)) = 16#7f80_0000#,
            "f32 conversion overflow");
         Assert
           (F.To_Bits (F.From_F64 (-Long_Float'Last)) = 16#ff80_0000#,
            "negative f32 conversion overflow");
         Assert (F.Epsilon = 2.0**(-23), "f32 epsilon");
         Assert (D.Epsilon = 2.0**(-52), "f64 epsilon");
         Assert (F.To_Bits (F.Max_Value) = 16#7f7f_ffff#, "f32 max");
         Assert (D.To_Bits (D.Max_Value) = 16#7fef_ffff_ffff_ffff#, "f64 max");
         Assert (F.Is_NaN (F.From_Bits (16#7fc0_0000#)), "f32 NaN");
         Assert (D.Is_NaN (D.From_Bits (16#7ff8_0000_0000_0000#)), "f64 NaN");
         Assert
           (not F.Is_Finite (F.From_Bits (16#7f80_0000#)), "f32 infinity");
         Assert
           (not D.Is_Finite (D.From_Bits (16#fff0_0000_0000_0000#)),
            "f64 negative infinity");
         Assert
           (F.Is_Finite (0.0) and then D.Is_Finite (D.Max_Value), "finite");
      end Test_Floats;

      function Fixture_Row (Error_Row : Boolean) return Fixture_Replay.Row is
         use Fixture_Replay;
         Data : constant Rows.Vector := Read ("tests/fixtures/beams.tsv");
      begin
         for Item of Data loop
            if (if Error_Row
                then Fixture_Replay.Text.Length (Item.Error_Tag) > 0
                else not Item.Oracle.Is_Empty and then Item.Scale (1) > 0.0)
            then
               return Item;
            end if;
         end loop;
         raise Fixture_Error with "no suitable row";
      end Fixture_Row;

      --  Given generated rows, when replayed, then values and errors are checked.
      procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
         pragma Unreferenced (T);
         use Fixture_Replay;

         Selected : Rows.Vector;
         Current  : Row := Fixture_Row (False);
         Wrong    : Boolean := False;
         Calls    : Natural := 0;
         function Evaluate (Ctor, Call : Values.Vector) return Outcome is
            use type Values.Vector;
         begin
            Calls := Calls + 1;
            Assert
              (Ctor = Current.Ctor and then Call = Current.Call,
               "callback inputs");
            if Wrong then
               return
                 (Value     => Values.Empty_Vector,
                  Error_Tag =>
                    Fixture_Replay.Text.To_Unbounded_String ("wrong"));
            end if;
            return (Value => Current.Oracle, Error_Tag => Current.Error_Tag);
         end Evaluate;
         function Run is new Replay (Evaluate);
         R        : Report;
         procedure Reject is
         begin
            R :=
              Run
                (Selected,
                 Image (Current.Function_Name),
                 Image (Current.What),
                 2.0**(-52));
            Assert (False, "bad replay accepted");
         exception
            when Fixture_Error =>
               null;
         end Reject;
      begin
         Selected.Append (Current);
         R :=
           Run
             (Selected,
              Image (Current.Function_Name),
              Image (Current.What),
              2.0**(-52));
         Assert
           (R.Count = 1 and then R.Errors = 0 and then R.Worst = 0.0,
            "value report");
         Wrong := True;
         Reject;
         Wrong := False;
         Current := Fixture_Row (True);
         Selected.Clear;
         Selected.Append (Current);
         R :=
           Run
             (Selected,
              Image (Current.Function_Name),
              Image (Current.What),
              2.0**(-52));
         Assert (R.Count = 1 and then R.Errors = 1, "error report");
         Wrong := True;
         Reject;
         Selected.Clear;
         Reject;
         Assert (Calls = 4, "callback count and empty selection");
      end Test_Replay;

      --  Given each fixture, when read, then its row count equals Go.
      procedure Test_Fixtures (T : in out AUnit.Test_Cases.Test_Case'Class) is
         pragma Unreferenced (T);
         use Fixture_Replay;
         A : constant Rows.Vector := Read ("tests/fixtures/beams.tsv");
         B : constant Rows.Vector := Read ("tests/fixtures/beams_f32.tsv");
      begin
         Assert (Natural (A.Length) = 5489, "f64 row count differs from Go");
         Assert (Natural (B.Length) = 5374, "f32 row count differs from Go");
      end Test_Fixtures;

      --  Given bad input, when parsed, then the error names its line.
      procedure Test_Bad_Row (T : in out AUnit.Test_Cases.Test_Case'Class) is
         pragma Unreferenced (T);
         use Fixture_Replay;
         procedure Reject (Line : String) is
            R : Row;
         begin
            R := Parse (Line, 17);
            Assert (False, "bad row accepted: " & Image (R.Function_Name));
         exception
            when E : Fixture_Error =>
               Assert
                 (Ada.Strings.Fixed.Index
                    (Ada.Exceptions.Exception_Message (E), "17")
                  > 0,
                  "error does not name line 17");
         end Reject;
      begin
         Reject ("bad");
         Reject
           ("f"
            & ASCII.HT
            & "at"
            & ASCII.HT
            & "1"
            & ASCII.HT
            & "1;"
            & ASCII.HT
            & "1"
            & ASCII.HT
            & "1"
            & ASCII.HT
            & "1");
         Reject
           ("f"
            & ASCII.HT
            & "at"
            & ASCII.HT
            & "x"
            & ASCII.HT
            & "-;-"
            & ASCII.HT
            & "-"
            & ASCII.HT
            & "-"
            & ASCII.HT
            & "-");
      end Test_Bad_Row;

      --  Given replay values, when checked, then Rust tolerance rules apply.
      procedure Test_Comparison (T : in out AUnit.Test_Cases.Test_Case'Class)
      is
         pragma Unreferenced (T);
         use Fixture_Replay;
         Eps : constant Long_Float := 2.0**(-52);
      begin
         Assert (Matches (1.0, 1.0, 0.0, 0.0, Eps), "exact value");
         Assert (Matches (1.0 + Eps, 1.0, 1.0, 1.0, Eps), "bound inclusive");
         Assert
           (not Matches (1.0 + 2.0 * Eps, 1.0, 1.0, 1.0, Eps),
            "outside bound");
         Assert
           (not Matches (Numbers ("nan") (1), 1.0, 1.0, 1.0, Eps),
            "NaN output rejected");
         Assert
           (not Matches (Numbers ("inf") (1), 1.0, 1.0, 1.0, Eps),
            "infinite output rejected");
         Assert
           (Matches (1.0, 2.0, Numbers ("inf") (1), 0.0, Eps),
            "infinite scale skips comparison");
         Assert
           (Matches (1.0, 2.0, Numbers ("-inf") (1), 0.0, Eps),
            "negative infinite scale skips comparison");
         Assert
           (not Matches
                  (Numbers ("inf") (1), 1.0, Numbers ("inf") (1), 0.0, Eps),
            "finite check before infinite scale");
         Assert (Numbers ("-").Is_Empty, "absent list");
         Assert (Numbers ("1.25;2.5", ';').Length = 2, "list separator");
      end Test_Comparison;

      overriding
      procedure Register_Tests (T : in out Test_Case) is
         use AUnit.Test_Cases;

      begin
         Registration.Register_Routine
           (T,
            Test_Replay'Unrestricted_Access,
            "Replay callbacks and reports");
         Registration.Register_Routine
           (T,
            Test_Floats'Unrestricted_Access,
            "Float helpers for both precisions");
         Registration.Register_Routine
           (T,
            Test_Fixtures'Unrestricted_Access,
            "Fixture row counts equal Go");
         Registration.Register_Routine
           (T, Test_Bad_Row'Unrestricted_Access, "Bad rows name the line");
         Registration.Register_Routine
           (T, Test_Comparison'Unrestricted_Access, "Rust replay tolerance");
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
