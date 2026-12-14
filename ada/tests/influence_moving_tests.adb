with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Replay;   use Fixture_Replay;
with Ricemath_Beams;   use Ricemath_Beams;
with Ricemath_Beams.Floats;
with Ricemath_Beams.Influence;
with Ricemath_Beams.Moving;

package body Influence_Moving_Tests is
   package Text renames Fixture_Replay.Text;
   package F is new Ricemath_Beams.Floats (Real);
   package I is new Ricemath_Beams.Influence (Real);
   package M is new Ricemath_Beams.Moving (Real);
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
      is (F.From_F64 (Args (J)));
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
               V.Append (F.To_F64 (Y.Value));
               if Op = 1 then
                  Check
                    (abs (Y.Value + Scalar (2, R.Ctor).Value - 1.0)
                     <= 2.0 * F.Epsilon);
               elsif Op = 4 or else Op = 5 then
                  Swap.Replace_Element (2, R.Ctor (3));
                  Swap.Replace_Element (3, R.Ctor (2));
                  Check
                    (abs (Y.Value - Scalar (Op, Swap).Value)
                     <= Real (2.0 * R.K * F.To_F64 (F.Epsilon) * R.Scale (1)));
               end if;
            else
               Fault := Text.To_Unbounded_String (Tag (Y.Fault));
            end if;
         end;
      else
         declare
            Start : constant Positive := (if Op = 7 then 3 else 2);
            N     : constant Natural := Natural (R.Ctor.Element (Start));
            NS    : constant Natural := Natural (R.Ctor.Element (Start + 1));
            A     : M.Real_Array (1 .. N);
            S     : M.Real_Array (1 .. NS);
            Y     : M.Moving_Result;
         begin
            Check (Natural (R.Ctor.Length) = Start + 1 + N + NS);
            for J in A'Range loop
               A (J) := F.From_F64 (R.Ctor (Start + 1 + J));
            end loop;
            for J in S'Range loop
               S (J) := F.From_F64 (R.Ctor (Start + 1 + N + J));
            end loop;
            Y :=
              (if Op = 7
               then
                 M.Moving_Max_Moment_At
                   (F.From_F64 (R.Ctor (1)), F.From_F64 (R.Ctor (2)), A, S)
               else M.Moving_Max_Moment (F.From_F64 (R.Ctor (1)), A, S));
            if Y.Success then
               V := Values.To_Vector (F.To_F64 (Y.Value.Value), 1);
               V.Append (F.To_F64 (Y.Value.Section));
               V.Append (F.To_F64 (Y.Value.Front));
            else
               Fault := Text.To_Unbounded_String (Tag (Y.Fault));
            end if;
         end;
      end if;
      Seen (Op) := Seen (Op) + 1;
      Errors (Op) := Errors (Op) + Boolean'Pos (Image (Fault) /= "");
      Assert
        (Replay (R, V, Image (Fault), F.To_F64 (F.Epsilon)), R.Line'Image);
   end Replay_Row;
   procedure File (Path : String) is
      Names : constant array (1 .. 8) of Text.Unbounded_String :=
        [Text.To_Unbounded_String ("influence_reaction_a"),
         Text.To_Unbounded_String ("influence_reaction_b"),
         Text.To_Unbounded_String ("influence_shear"),
         Text.To_Unbounded_String ("influence_moment"),
         Text.To_Unbounded_String ("influence_deflection"),
         Text.To_Unbounded_String ("influence_slope"),
         Text.To_Unbounded_String ("moving_max_moment_at"),
         Text.To_Unbounded_String ("moving_max_moment")];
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
               Args : Values.Vector := Values.To_Vector (R.Ctor (1), 1);
            begin
               Args.Append (R.Call (1));
               Args.Append (R.Ctor (2));
               Args.Append (R.Call (2));
               Args.Append (R.Call (3));
               for J in Ops'Range loop
                  Check
                    (Matches
                       (F.To_F64 (Scalar (Ops (J), Args).Value),
                        R.Oracle (J),
                        R.Scale (J),
                        R.K,
                        F.To_F64 (F.Epsilon)));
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
         Y := M.Moving_Max_Moment_At (60.0, X, A, S);
         Tol := 8192.0 * F.Epsilon * Y.Value.Value;
         Check (abs (Y.Value.Value - Train (60.0, X, Y.Value.Front)) <= Tol);
         for J in 0 .. 2000 loop
            Check
              (Train (60.0, X, Real (J) * 88.0 / 2000.0)
               <= Y.Value.Value + Tol);
         end loop;
         Y := M.Moving_Max_Moment_At (60.0, X, [0.0, 0.0, 0.0], S);
         Check (Y.Value.Value = 0.0 and then Y.Value.Front = X);
      end loop;
      for L of Spans loop
         Y := M.Moving_Max_Moment (L, A, S);
         Tol := 8192.0 * F.Epsilon * Y.Value.Value;
         for J in 0 .. 200 loop
            Check
              (M.Moving_Max_Moment_At (L, Real (J) * L / 200.0, A, S)
                 .Value
                 .Value
               <= Y.Value.Value + Tol);
         end loop;
         Check
           (abs (M.Moving_Max_Moment_At (L, Y.Value.Section, A, S).Value.Value
                 - Y.Value.Value)
            <= Tol);
      end loop;
      Check
        (M.Moving_Max_Moment (30.0, [10.0], []).Value
         = M.Model.Moving_Moment'(75.0, 15.0, 15.0));
      Check
        (M.Moving_Max_Moment (60.0, [0.0, 0.0, 0.0], S).Value
         = M.Model.Moving_Moment'(0.0, 0.0, 0.0));
   end Properties;
   --  Given invalid or extreme inputs, when called, then errors stay values.
   procedure Edges is
      use type M.Model.Moving_Moment;
      A : constant M.Real_Array (5 .. 6) := [10.0, 10.0];
      S : constant M.Real_Array (9 .. 9) := [2.0];
      Y : constant M.Moving_Result := M.Moving_Max_Moment (4.0, A, S);
   begin
      Check (I.Influence_Shear (4.0, 2.0, 2.0).Value = -0.5);
      Check
        (I.Influence_Deflection (0.0, -1.0, -1.0, 0.0, 0.0).Fault.Name.all
         = "span");
      Check (I.Influence_Slope (4.0, 2.0, 2.0, 0.0, 0.0).Fault.Name.all = "e");
      Check
        (Error_Text (M.Moving_Max_Moment (4.0, [], []).Fault)
         = "invalid input axles: must contain at least one axle");
      Check
        (Error_Text (M.Moving_Max_Moment (4.0, [-1.0], [0.0]).Fault)
         = "invalid input axles: must be finite and at least 0");
      Check (M.Moving_Max_Moment (4.0, [1.0, 1.0], []).Fault.Expected = 1);
      Check (M.Moving_Max_Moment (4.0, [1.0, 1.0], []).Fault.Found = 0);
      Check (Y.Value = M.Moving_Max_Moment (4.0, [10.0, 10.0], [2.0]).Value);
      Check (Y.Value = M.Model.Moving_Moment'(11.25, 2.5, 2.5));
      Check
        (M.Moving_Max_Moment_At
           (F.Max_Value, F.Max_Value / 2.0, [F.Max_Value], [])
           .Fault
           .Kind
         = No_Value);
      Check
        (I.Influence_Deflection (F.Max_Value, 0.0, 0.0, 1.0, 1.0).Fault.Kind
         = No_Value);
   end Edges;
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
      Edges;
   end Run;
end Influence_Moving_Tests;
