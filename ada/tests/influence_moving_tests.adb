with AUnit.Assertions;
with Fixture_Replay; use Fixture_Replay;
with Ricemath_Beams; use Ricemath_Beams;
with Ricemath_Beams.Floats;
with Ricemath_Beams.Influence;
with Ricemath_Beams.Moving;

package body Influence_Moving_Tests is
   package Text renames Fixture_Replay.Text;
   package F is new Ricemath_Beams.Floats (Real);
   package I is new Ricemath_Beams.Influence (Real);
   package M is new Ricemath_Beams.Moving (Real);
   use type Values.Vector;
   use type M.Model.Moving_Moment;
   function W (X : Real) return Long_Float renames F.To_F64;
   function N (X : Long_Float) return Real renames F.From_F64;
   function At_X (L, X : Real; A, S : M.Real_Array) return M.Moving_Result
   renames M.Moving_Max_Moment_At;
   function All_X (L : Real; A, S : M.Real_Array) return M.Moving_Result
   renames M.Moving_Max_Moment;
   procedure Check (OK : Boolean) is
   begin
      AUnit.Assertions.Assert (OK, "influence/moving property");
   end Check;
   function Tag (E : Error) return String
   is (case E.Kind is
         when Invalid_Input   => "InvalidInput:" & E.Name.all,
         when Length_Mismatch => "LengthMismatch:" & E.Slice_Name.all,
         when No_Value        => "NoValue");
   type Counts is array (1 .. 8) of Natural;
   Seen, Errors : Counts := [others => 0];
   function Evaluate (Op : Positive; C : Values.Vector) return M.Moving_Result
   is
      function V (J : Positive) return Real
      is (N (C (J)));
   begin
      if Op <= 6 then
         declare
            Y : constant I.Scalar_Result :=
              (case Op is
                 when 1      => I.Influence_Reaction_A (V (1), V (2)),
                 when 2      => I.Influence_Reaction_B (V (1), V (2)),
                 when 3      => I.Influence_Shear (V (1), V (2), V (3)),
                 when 4      => I.Influence_Moment (V (1), V (2), V (3)),
                 when 5      =>
                   I.Influence_Deflection (V (1), V (2), V (3), V (4), V (5)),
                 when others =>
                   I.Influence_Slope (V (1), V (2), V (3), V (4), V (5)));
         begin
            return
              (if Y.Success
               then (True, (Y.Value, 0.0, 0.0))
               else (False, Y.Fault));
         end;
      else
         declare
            Start : constant Positive := (if Op = 7 then 3 else 2);
            NA    : constant Natural := Natural (C.Element (Start));
            NS    : constant Natural := Natural (C.Element (Start + 1));
            A     : constant M.Real_Array :=
              [for J in 1 .. NA => V (Start + 1 + J)];
            S     : constant M.Real_Array :=
              [for J in 1 .. NS => V (Start + 1 + NA + J)];
         begin
            return
              (if Op = 7
               then At_X (V (1), V (2), A, S)
               else All_X (V (1), A, S));
         end;
      end if;
   end Evaluate;
   procedure Replay_Row (R : Row; Op : Positive) is
      Y : constant M.Moving_Result := Evaluate (Op, R.Ctor);
      V : Values.Vector;
      C : Values.Vector := R.Ctor;
      E : Text.Unbounded_String;
   begin
      if Y.Success then
         V.Append (W (Y.Value.Value));
         if Op > 6 then
            V.Append (W (Y.Value.Section));
            V.Append (W (Y.Value.Front));
         elsif Op = 1 then
            Check
              (abs (Y.Value.Value + Evaluate (2, C).Value.Value - 1.0)
               <= 2.0 * F.Epsilon);
         elsif Op = 4 or else Op = 5 then
            C.Replace_Element (2, R.Ctor (3));
            C.Replace_Element (3, R.Ctor (2));
            Check
              (abs (Y.Value.Value - Evaluate (Op, C).Value.Value)
               <= N (2.0 * R.K * W (F.Epsilon) * R.Scale (1)));
         end if;
      else
         E := Text.To_Unbounded_String (Tag (Y.Fault));
      end if;
      Seen (Op) := Seen (Op) + 1;
      Errors (Op) := Errors (Op) + Boolean'Pos (not Y.Success);
      AUnit.Assertions.Assert
        (Replay (R, V, Image (E), W (F.Epsilon)), R.Line'Image);
   end Replay_Row;
   function "+" (S : String) return Text.Unbounded_String
   renames Text.To_Unbounded_String;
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
            if Image (R.Function_Name) = Image (Names (Op)) then
               Replay_Row (R, Op);
            end if;
         end loop;
         if Image (R.Function_Name) = "simple_point"
           and then Image (R.What) = "at"
           and then R.Ctor (3) = 1.0
           and then Image (R.Error_Tag) = ""
         then
            declare
               C : constant Values.Vector :=
                 R.Ctor.Element (1)
                 & R.Call.Element (1)
                 & R.Ctor.Element (2)
                 & R.Call.Element (2)
                 & R.Call.Element (3);
               V : Values.Vector;
            begin
               for Op of Ops loop
                  V.Append (W (Evaluate (Op, C).Value.Value));
               end loop;
               Check (Replay (R, V, "", W (F.Epsilon)));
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
      type Case_Input is record
         L, X : Real;
      end record;
      Cases  : constant array (1 .. 5) of Case_Input :=
        [(60.0, 15.0), (60.0, 30.0), (60.0, 36.0), (30.0, -1.0), (60.0, -1.0)];
      Y      : M.Model.Moving_Moment;
      V, Tol : Real;
   begin
      for C of Cases loop
         Y :=
           (if C.X < 0.0
            then All_X (C.L, A, S).Value
            else At_X (C.L, C.X, A, S).Value);
         Tol := 8192.0 * F.Epsilon * Y.Value;
         for J in 0 .. 2000 loop
            V :=
              (if C.X < 0.0
               then At_X (C.L, Real (J) * C.L / 2000.0, A, S).Value.Value
               else Train (C.L, C.X, Real (J) * 88.0 / 2000.0));
            Check (V <= Y.Value + Tol);
         end loop;
         V :=
           (if C.X < 0.0
            then At_X (C.L, Y.Section, A, S).Value.Value
            else Train (C.L, C.X, Y.Front));
         Check (abs (V - Y.Value) <= Tol);
      end loop;
      Check
        (All_X (30.0, [10.0], []).Value
         = M.Model.Moving_Moment'(75.0, 15.0, 15.0));
      Check
        (All_X (60.0, [0.0, 0.0, 0.0], S).Value
         = M.Model.Moving_Moment'(0.0, 0.0, 0.0));
      for X of M.Real_Array'[0.0, 15.0, 30.0, 60.0] loop
         Y := At_X (60.0, X, [0.0, 0.0, 0.0], S).Value;
         Check (Y.Value = 0.0 and then Y.Front = X);
      end loop;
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

   end Run;
end Influence_Moving_Tests;
