with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Replay;   use Fixture_Replay;
with Ricemath_Beams;   use Ricemath_Beams;
with Ricemath_Beams.Floats;
with Ricemath_Beams.Influence;
with Ricemath_Beams.Moving;

package body Influence_Moving_Tests is
   package Text renames Fixture_Replay.Text;
   use type Values.Vector;
   use type Text.Unbounded_String;
   function "+" (S : String) return Text.Unbounded_String
   renames Text.To_Unbounded_String;
   package F is new Ricemath_Beams.Floats (Real);
   package I is new Ricemath_Beams.Influence (Real);
   package M is new Ricemath_Beams.Moving (Real);
   function Max_At (L, X : Real; A, S : M.Real_Array) return M.Moving_Result
   renames M.Moving_Max_Moment_At;
   function Max_All (L : Real; A, S : M.Real_Array) return M.Moving_Result
   renames M.Moving_Max_Moment;
   function Wide (X : Real) return Long_Float renames F.To_F64;
   function Narrow (X : Long_Float) return Real renames F.From_F64;
   Eps          : constant Long_Float := Wide (F.Epsilon);
   type Counts is array (1 .. 8) of Natural;
   Seen, Errors : Counts := [others => 0];
   procedure Check (OK : Boolean) is
   begin
      Assert (OK, "influence/moving property");
   end Check;
   function Tag (E : Error) return String
   is (case E.Kind is
         when Invalid_Input   => "InvalidInput:" & E.Name.all,
         when Length_Mismatch => "LengthMismatch:" & E.Slice_Name.all,
         when No_Value        => "NoValue");
   function Scalar (Op : Positive; Args : Values.Vector) return I.Scalar_Result
   is
      function C (J : Positive) return Real
      is (Narrow (Args (J)));
   begin
      return
        (case Op is
           when 1      => I.Influence_Reaction_A (C (1), C (2)),
           when 2      => I.Influence_Reaction_B (C (1), C (2)),
           when 3      => I.Influence_Shear (C (1), C (2), C (3)),
           when 4      => I.Influence_Moment (C (1), C (2), C (3)),
           when 5      =>
             I.Influence_Deflection (C (1), C (2), C (3), C (4), C (5)),
           when others =>
             I.Influence_Slope (C (1), C (2), C (3), C (4), C (5)));
   end Scalar;
   procedure Replay_Row (R : Row; Op : Positive) is
      V     : Values.Vector;
      Fault : Text.Unbounded_String;
   begin
      if Op <= 6 then
         declare
            Y    : constant I.Scalar_Result := Scalar (Op, R.Ctor);
            Swap : Values.Vector := R.Ctor;
         begin
            if Y.Success then
               V.Append (Wide (Y.Value));
               if Op = 1 then
                  Check
                    (abs (Y.Value + Scalar (2, R.Ctor).Value - 1.0)
                     <= 2.0 * F.Epsilon);
               elsif Op = 4 or else Op = 5 then
                  Swap.Replace_Element (2, R.Ctor (3));
                  Swap.Replace_Element (3, R.Ctor (2));
                  Check
                    (abs (Y.Value - Scalar (Op, Swap).Value)
                     <= Real (2.0 * R.K * Eps * R.Scale (1)));
               end if;
            else
               Fault := +Tag (Y.Fault);
            end if;
         end;
      else
         declare
            Start : constant Positive := (if Op = 7 then 3 else 2);
            N     : constant Natural := Natural (R.Ctor.Element (Start));
            NS    : constant Natural := Natural (R.Ctor.Element (Start + 1));
            A     : constant M.Real_Array :=
              [for J in 1 .. N => Narrow (R.Ctor (Start + 1 + J))];
            S     : constant M.Real_Array :=
              [for J in 1 .. NS => Narrow (R.Ctor (Start + 1 + N + J))];
            Y     : M.Moving_Result;
         begin
            Check (Natural (R.Ctor.Length) = Start + 1 + N + NS);
            Y :=
              (if Op = 7
               then
                 Max_At
                   (Narrow (R.Ctor (1)), Narrow (R.Ctor (2)), A, S)
               else Max_All (Narrow (R.Ctor (1)), A, S));
            if Y.Success then
               V :=
                 Wide (Y.Value.Value)
                 & Wide (Y.Value.Section)
                 & Wide (Y.Value.Front);
            else
               Fault := +Tag (Y.Fault);
            end if;
         end;
      end if;
      Seen (Op) := Seen (Op) + 1;
      Errors (Op) := Errors (Op) + Boolean'Pos (Image (Fault) /= "");
      Assert (Replay (R, V, Image (Fault), Eps), R.Line'Image);
   end Replay_Row;
   procedure File (Path : String) is
      Names : constant array (1 .. 8) of Text.Unbounded_String :=
        [+"influence_reaction_a",
         +"influence_reaction_b",
         +"influence_shear",
         +"influence_moment",
         +"influence_deflection",
         +"influence_slope",
         +"moving_max_moment_at",
         +"moving_max_moment"];
      Ops   : constant array (1 .. 4) of Positive := [3, 4, 6, 5];
   begin
      for R of Read (Path) loop
         for Op in Names'Range loop
            if R.Function_Name = Names (Op) then
               Replay_Row (R, Op);
            end if;
         end loop;
         if Image (R.Function_Name) = "simple_point"
           and then Image (R.What) = "at"
           and then R.Ctor (3) = 1.0
           and then Image (R.Error_Tag) = ""
         then
            declare
               Args : constant Values.Vector :=
                 R.Ctor.Element (1)
                 & R.Call.Element (1)
                 & R.Ctor.Element (2)
                 & R.Call.Element (2)
                 & R.Call.Element (3);
            begin
               for J in Ops'Range loop
                  Check (Matches (Wide (Scalar (Ops (J), Args).Value),
                                  R.Oracle (J), R.Scale (J), R.K, Eps));
               end loop;
            end;
         end if;
      end loop;
   end File;
   A            : constant M.Real_Array := [8.0, 32.0, 32.0];
   S            : constant M.Real_Array := [14.0, 14.0];
   function Train (Span, Section, Front : Real) return Real is
      Sum, X : Real := 0.0;
   begin
      for J in A'Range loop
         X := Front - Real (J - A'First) * 14.0;
         if X >= 0.0 and then X <= Span then
            Sum := Sum + A (J) * I.Influence_Moment (Span, Section, X).Value;
         end if;
      end loop;
      return Sum;
   end Train;
   --  Given a train, when maximized, then grids are bounded and maxima attained.
   procedure Properties is
      use type M.Model.Moving_Moment;
      Sections : constant M.Real_Array := [15.0, 30.0, 36.0];
      Spans    : constant M.Real_Array := [30.0, 60.0];
      Y        : M.Moving_Result;
      Tol      : Real;
   begin
      for X of Sections loop
         Y := Max_At (60.0, X, A, S);
         Tol := 8192.0 * F.Epsilon * Y.Value.Value;
         Check (abs (Y.Value.Value - Train (60.0, X, Y.Value.Front)) <= Tol);
         for J in 0 .. 2000 loop
            Check
              (Train (60.0, X, Real (J) * 88.0 / 2000.0)
               <= Y.Value.Value + Tol);
         end loop;
         Y := Max_At (60.0, X, [0.0, 0.0, 0.0], S);
         Check (Y.Value.Value = 0.0 and then Y.Value.Front = X);
      end loop;
      for L of Spans loop
         Y := Max_All (L, A, S);
         Tol := 8192.0 * F.Epsilon * Y.Value.Value;
         for J in 0 .. 200 loop
            Check
              (Max_At (L, Real (J) * L / 200.0, A, S).Value.Value
               <= Y.Value.Value + Tol);
         end loop;
         Check
           (abs (Max_At (L, Y.Value.Section, A, S).Value.Value - Y.Value.Value)
            <= Tol);
      end loop;
      Check
        (Max_All (30.0, [10.0], []).Value
         = M.Model.Moving_Moment'(75.0, 15.0, 15.0));
      Check
        (Max_All (60.0, [0.0, 0.0, 0.0], S).Value
         = M.Model.Moving_Moment'(0.0, 0.0, 0.0));
   end Properties;
   --  Given fixture rows, when replayed, then both values and error tags pass.
   procedure Run is
      Suffix : constant String :=
        (if Real'Machine_Mantissa = 24 then "_f32" else "");
   begin
      Seen := [others => 0];
      Errors := [others => 0];
      File ("tests/fixtures/beams" & Suffix & ".tsv");
      File ("tests/data/influence_deflection" & Suffix & ".tsv");
      Check (Seen = [23, 23, 72, 72, 14, 14, 53, 25]);
      Check (Errors = [5, 5, 6, 6, 6, 6, 8, 5]);
      Properties;
      Check (Max_All (4.0, M.Real_Array'(5 .. 6 => 10.0),
                             M.Real_Array'(9 .. 9 => 2.0)).Value
             = Max_All (4.0, [10.0, 10.0], [2.0]).Value);
   end Run;
end Influence_Moving_Tests;
