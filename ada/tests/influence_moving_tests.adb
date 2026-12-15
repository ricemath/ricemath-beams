with GNAT.Source_Info;
with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Replay;   use Fixture_Replay;
with Ricemath_Beams;   use Ricemath_Beams;
with Ricemath_Beams.Floats;
with Ricemath_Beams.Influence;
with Ricemath_Beams.Moving;

package body Influence_Moving_Tests is
   generic
      type Real is digits <>;
   procedure Checks;
   procedure Checks is
      package F is new Ricemath_Beams.Floats (Real);
      package I is new Ricemath_Beams.Influence (Real);
      package M is new Ricemath_Beams.Moving (Real);
      function RA (L, A : Real) return I.Result renames I.Influence_Reaction_A;
      function RB (L, A : Real) return I.Result renames I.Influence_Reaction_B;
      function Shear (L, X, A : Real) return I.Result
      renames I.Influence_Shear;
      function Bend (L, X, A : Real) return I.Result
      renames I.Influence_Moment;
      function Slope (L, X, A, E, J : Real) return I.Result
      renames I.Influence_Slope;
      function Deflect (L, X, A, E, J : Real) return I.Result
      renames I.Influence_Deflection;
      use type M.T.Moving_Moment;
      use type Rows.Vector;
      use type Values.Vector;
      Eps    : constant Long_Float := F.To_F64 (F.Epsilon);
      Suffix : constant String :=
        (if Real'Machine_Mantissa = 24 then "_f32.tsv" else ".tsv");
      Loads  : constant M.Real_Array := [8.0, 32.0, 32.0];
      Gaps   : constant M.Real_Array := [14.0, 14.0];
      function V (S : I.Result) return Long_Float
      is (F.To_F64 (S.Value));
      procedure Near (A, B, Scale : Real) is
      begin
         Check
           (abs (A - B)
            <= Real'Max (Real (1.0E-12), 32.0 * F.Epsilon) * Scale);
      end Near;
      function Arg (R : Row; J : Positive) return Real
      is (F.From_F64 (R.Ctor (J)));
      function Tag (E : Error) return String
      is (case E.Kind is
            when Invalid_Input   => "InvalidInput:" & E.Name.all,
            when Length_Mismatch => "LengthMismatch:" & E.Slice_Name.all,
            when No_Value        => "NoValue");
      procedure Replay_Row (R : Row) is
         function C (J : Positive) return Real
         is (Arg (R, J));
         Name : constant String := Image (R.Function_Name);
         Y    : Values.Vector;
         S    : I.Result;
         V    : M.Result;
      begin
         if Name = "influence_reaction_a" then
            S := RA (C (1), C (2));
         elsif Name = "influence_reaction_b" then
            S := RB (C (1), C (2));
         elsif Name = "influence_shear" then
            S := Shear (C (1), C (2), C (3));
         elsif Name = "influence_moment" then
            S := Bend (C (1), C (2), C (3));
         elsif Name = "influence_deflection" then
            S := Deflect (C (1), C (2), C (3), C (4), C (5));
         elsif Name = "influence_slope" then
            S := Slope (C (1), C (2), C (3), C (4), C (5));
         else
            declare
               Start : constant Positive :=
                 (if Name = "moving_max_moment_at" then 3 else 2);
               N     : constant Natural := Natural (R.Ctor.Element (Start));
               P     : constant Positive := Start + 1;
               Loads : M.Real_Array (1 .. N);
               Gaps  : M.Real_Array (1 .. Natural (R.Ctor.Element (P)));
            begin
               for J in Loads'Range loop
                  Loads (J) := C (P + J);
               end loop;
               for J in Gaps'Range loop
                  Gaps (J) := C (P + N + J);
               end loop;
               V :=
                 (if Start = 3
                  then M.Moving_Max_Moment_At (C (1), C (2), Loads, Gaps)
                  else M.Moving_Max_Moment (C (1), Loads, Gaps));
            end;
            if V.Success then
               Y.Append (F.To_F64 (V.Value.Value));
               Y.Append (F.To_F64 (V.Value.Section));
               Y.Append (F.To_F64 (V.Value.Front));
            end if;
            S := (if V.Success then (True, 0.0) else (False, V.Fault));
         end if;
         if S.Success and then Y.Is_Empty then
            Y.Append (F.To_F64 (S.Value));
         end if;
         Check (Replay (R, Y, (if S.Success then "" else Tag (S.Fault)), Eps));
      end Replay_Row;
      procedure Fixtures is
         Count : Natural := 0;
         Data  : constant Rows.Vector :=
           Read ("tests/fixtures/beams" & Suffix)
           & Read ("tests/data/influence_deflection" & Suffix);
      begin
         --  Given generated rows, when replayed, then values and error tags agree.
         for R of Data loop
            declare
               Name : constant String := Image (R.Function_Name);
            begin
               if Name (1 .. 7) = "influen" or else Name (1 .. 7) = "moving_"
               then
                  Replay_Row (R);
                  Count := Count + 1;
               end if;
            end;
         end loop;
         Check (Count = 296);
      end Fixtures;
      --  Given unit-force fixtures, when evaluated, then responses and reciprocity agree.
      procedure Unit_Rows is
         Count : Natural := 0;
      begin
         for R of Read ("tests/fixtures/beams" & Suffix) loop
            if Image (R.Function_Name) = "simple_point"
              and then Image (R.What) = "at"
              and then Image (R.Error_Tag) = ""
              and then Arg (R, 3) = 1.0
            then
               declare
                  L : constant Real := Arg (R, 1);
                  A : constant Real := Arg (R, 2);
                  X : constant Real := F.From_F64 (R.Call (1));
                  E : constant Real := F.From_F64 (R.Call (2));
                  J : constant Real := F.From_F64 (R.Call (3));
                  Y : Values.Vector;
               begin
                  Check
                    (abs (RA (L, A).Value + RB (L, A).Value - 1.0)
                     <= 2.0 * F.Epsilon);
                  Y :=
                    Values.To_Vector (V (Shear (L, X, A)), 1)
                    & V (Bend (L, X, A))
                    & V (Slope (L, X, A, E, J))
                    & V (Deflect (L, X, A, E, J));
                  Check (Replay (R, Y, "", Eps));
                  Check
                    (abs (Y (2) - V (Bend (L, A, X)))
                     <= F.To_F64 (4.0 * F.Epsilon * L));
                  Check
                    (Matches
                       (V (Deflect (L, A, X, E, J)),
                        R.Oracle (4),
                        R.Scale (4),
                        R.K,
                        Eps));
                  Count := Count + 1;
               end;
            end if;
         end loop;
         Check (Count > 0);
      end Unit_Rows;
      function Moment (Span, X, Front : Real) return Real is
         Sum : Real := 0.0;
         A   : Real;
      begin
         for K in 0 .. 2 loop
            A := Front - Real (K) * 14.0;
            if A >= 0.0 and then A <= Span then
               Sum := Sum + Loads (Loads'First + K) * Bend (Span, X, A).Value;
            end if;
         end loop;
         return Sum;
      end Moment;
      --  Given a train, when maximized, then grids are bounded and the maximum is attained.
      procedure Moving_Properties is

         V, At_X : M.Result;
      begin
         for X of M.Real_Array'[15.0, 30.0, 36.0] loop
            V := M.Moving_Max_Moment_At (60.0, X, Loads, Gaps);
            Near
              (V.Value.Value, Moment (60.0, X, V.Value.Front), V.Value.Value);
            for J in 0 .. 2000 loop
               Near
                 (Real'Max
                    (Moment (60.0, X, Real (J) * 88.0 / 2000.0),
                     V.Value.Value),
                  V.Value.Value,
                  V.Value.Value);
            end loop;
         end loop;
         for Span of M.Real_Array'[30.0, 60.0] loop
            V := M.Moving_Max_Moment (Span, Loads, Gaps);
            for J in 0 .. 200 loop
               At_X :=
                 M.Moving_Max_Moment_At
                   (Span, Real (J) * Span / 200.0, Loads, Gaps);
               Near
                 (Real'Max (At_X.Value.Value, V.Value.Value),
                  V.Value.Value,
                  V.Value.Value);
            end loop;
            At_X :=
              M.Moving_Max_Moment_At (Span, V.Value.Section, Loads, Gaps);
            Near (At_X.Value.Value, V.Value.Value, V.Value.Value);
         end loop;
      end Moving_Properties;
      --  Given edge inputs, when evaluated, then ties, zeros and first errors match Rust.
      procedure Edges is
         Empty : constant M.Real_Array (1 .. 0) := [];
         Zero  : constant M.Real_Array := [0.0, 0.0, 0.0];
         One   : constant M.Real_Array (-2 .. -2) := [10.0];
         V     : M.Result;
         S     : I.Result;
      begin
         V := M.Moving_Max_Moment (30.0, One, Empty);
         Check (V.Value = M.T.Moving_Moment'(75.0, 15.0, 15.0));
         V := M.Moving_Max_Moment (60.0, Zero, Gaps);
         Check (V.Value = M.T.Moving_Moment'(0.0, 0.0, 0.0));
         for X of M.Real_Array'[0.0, 15.0, 30.0, 60.0] loop
            V := M.Moving_Max_Moment_At (60.0, X, Zero, Gaps);
            Check (V.Value.Value = 0.0 and V.Value.Front = X);
         end loop;
         V :=
           M.Moving_Max_Moment
             (10.0, M.Real_Array'[5.0, 5.0], M.Real_Array'[20.0]);
         Check (V.Value.Front = 5.0);
         V := M.Moving_Max_Moment_At (0.0, -1.0, Empty, Gaps);
         Check (Tag (V.Fault) = "InvalidInput:span");
         V := M.Moving_Max_Moment_At (10.0, -1.0, Empty, Gaps);
         Check (Tag (V.Fault) = "InvalidInput:section");
         V := M.Moving_Max_Moment (10.0, M.Real_Array'[-1.0], Gaps);
         Check
           (Error_Text (V.Fault)
            = "invalid input axles: must be finite and at least 0");
         V := M.Moving_Max_Moment (10.0, One, M.Real_Array'[-1.0]);
         Check
           (Error_Text (V.Fault) = "slice spacings has length 1, needed is 0");
         S := Deflect (1.0, 0.5, 0.5, 0.0, 0.0);
         Check (Tag (S.Fault) = "InvalidInput:e");
         S := Shear (4.0, 2.0, 2.0);
         Check (S.Value = -0.5);
         S := Slope (4.0, 2.0, 2.0, 1.0, 1.0);
         Check (S.Value = 0.0);
         S :=
           Deflect
             (F.Max_Value, F.Max_Value / 2.0, F.Max_Value / 2.0, 1.0, 1.0);
         Check (Tag (S.Fault) = "NoValue");
         V :=
           M.Moving_Max_Moment
             (F.Max_Value, M.Real_Array'[F.Max_Value], Empty);
         Check (Tag (V.Fault) = "NoValue");
      end Edges;
   begin
      Fixtures;
      Unit_Rows;
      Moving_Properties;
      Edges;
   end Checks;
   procedure Single is new Checks (Float);
   procedure Double is new Checks (Long_Float);
   procedure Run (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Single;
      Double;
   end Run;
end Influence_Moving_Tests;
