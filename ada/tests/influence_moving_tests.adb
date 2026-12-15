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
      use I, M;
      use type Rows.Vector;
      use type Values.Vector;
      use type M.T.Moving_Moment;
      Eps          : constant Long_Float := F.To_F64 (F.Epsilon);
      Suffix       : constant String :=
        (if Real'Machine_Mantissa = 24 then "_f32.tsv" else ".tsv");
      Loads        : constant Real_Array := [8.0, 32.0, 32.0];
      Gaps         : constant Real_Array := [14.0, 14.0];
      Empty        : constant Real_Array := [];
      function V (S : I.Result) return Long_Float
      is (F.To_F64 (S.Value));
      function Tag (E : Error) return String
      is (case E.Kind is
            when Invalid_Input   => "InvalidInput:" & E.Name.all,
            when Length_Mismatch => "LengthMismatch:" & E.Slice_Name.all,
            when No_Value        => "NoValue");
      procedure Replay_Row (R : Row) is
         function C (J : Positive) return Real
         is (F.From_F64 (R.Ctor (J)));
         function Slice (Start, Count : Natural) return Real_Array
         is ([for J in 1 .. Count => C (Start + J - 1)]);
         Name    : constant String := Image (R.Function_Name);
         Y       : Values.Vector;
         S       : I.Result;
         B       : M.Result;
         P, N, G : Natural;
      begin
         if Name = "influence_reaction_a" then
            S := Influence_Reaction_A (C (1), C (2));
         elsif Name = "influence_reaction_b" then
            S := Influence_Reaction_B (C (1), C (2));
         elsif Name = "influence_shear" then
            S := Influence_Shear (C (1), C (2), C (3));
         elsif Name = "influence_moment" then
            S := Influence_Moment (C (1), C (2), C (3));
         elsif Name = "influence_deflection" then
            S := Influence_Deflection (C (1), C (2), C (3), C (4), C (5));
         elsif Name = "influence_slope" then
            S := Influence_Slope (C (1), C (2), C (3), C (4), C (5));
         else
            P := (if Name = "moving_max_moment_at" then 3 else 2);
            N := Natural (C (P));
            G := Natural (C (P + 1));
            B :=
              (if P = 3
               then
                 Moving_Max_Moment_At
                   (C (1), C (2), Slice (P + 2, N), Slice (P + 2 + N, G))
               else
                 Moving_Max_Moment
                   (C (1), Slice (P + 2, N), Slice (P + 2 + N, G)));
            if B.Success then
               Y :=
                 Values.To_Vector (F.To_F64 (B.Value.Value), 1)
                 & F.To_F64 (B.Value.Section)
                 & F.To_F64 (B.Value.Front);
            end if;
            S := (if B.Success then (True, 0.0) else (False, B.Fault));
         end if;
         if S.Success and then Y.Is_Empty then
            Y.Append (V (S));
         end if;
         Assert
           (Replay (R, Y, (if S.Success then "" else Tag (S.Fault)), Eps),
            Name & R.Case_Number'Image);
      end Replay_Row;
      --  Given unit-force rows, when evaluated, then responses and reciprocity agree.
      procedure Unit_Row (R : Row) is
         C : constant Values.Vector := R.Ctor & R.Call;
         function A (J : Positive) return Real
         is (F.From_F64 (C (J)));
         L : constant Real := A (1);
         X : constant Real := A (4);
         P : constant Real := A (2);
         Y : constant Values.Vector :=
           Values.To_Vector (V (Influence_Shear (L, X, P)), 1)
           & V (Influence_Moment (L, X, P))
           & V (Influence_Slope (L, X, P, A (5), A (6)))
           & V (Influence_Deflection (L, X, P, A (5), A (6)));
      begin
         pragma
           Assert
             (abs (Influence_Reaction_A (L, P).Value
                   + Influence_Reaction_B (L, P).Value
                   - 1.0)
                <= 2.0 * F.Epsilon);
         pragma Assert (Replay (R, Y, "", Eps));
         pragma
           Assert
             (abs (Y (2) - V (Influence_Moment (L, P, X)))
                <= F.To_F64 (4.0 * F.Epsilon * L));
         pragma
           Assert
             (Matches
                (V (Influence_Deflection (L, P, X, A (5), A (6))),
                 R.Oracle (4),
                 R.Scale (4),
                 R.K,
                 Eps));
      end Unit_Row;
      function Moment (L, X, Front : Real) return Real is
         Sum : Real := 0.0;
         A   : Real;
      begin
         for K in 0 .. 2 loop
            A := Front - Real (K) * 14.0;
            if A >= 0.0 and then A <= L then
               Sum :=
                 Sum
                 + Loads (Loads'First + K) * Influence_Moment (L, X, A).Value;
            end if;
         end loop;
         return Sum;
      end Moment;
      --  Given a train, when maximized, then grids are bounded and maxima attained.
      procedure Properties is
         B   : M.T.Moving_Moment;
         Tol : Real;
      begin
         for X of Real_Array'[15.0, 30.0, 36.0] loop
            B := Moving_Max_Moment_At (60.0, X, Loads, Gaps).Value;
            Tol := Real'Max (Real (1.0E-12), 32.0 * F.Epsilon) * B.Value;
            pragma Assert (abs (B.Value - Moment (60.0, X, B.Front)) <= Tol);
            pragma
              Assert
                (for all J in 0 .. 2000 =>
                   Moment (60.0, X, Real (J) * 88.0 / 2000.0)
                   <= B.Value + Tol);
         end loop;
         for L of Real_Array'[30.0, 60.0] loop
            B := Moving_Max_Moment (L, Loads, Gaps).Value;
            Tol := Real'Max (Real (1.0E-12), 32.0 * F.Epsilon) * B.Value;
            pragma
              Assert
                (for all J in 0 .. 200 =>
                   Moving_Max_Moment_At (L, Real (J) * L / 200.0, Loads, Gaps)
                     .Value
                     .Value
                   <= B.Value + Tol);
            pragma
              Assert
                (abs (Moving_Max_Moment_At (L, B.Section, Loads, Gaps)
                        .Value
                        .Value
                      - B.Value)
                   <= Tol);
         end loop;
      end Properties;
      --  Given edge inputs, when evaluated, then ties, zeros and error order agree.
      procedure Edges is
         Z   : constant Real_Array := [0.0, 0.0, 0.0];
         One : constant Real_Array (-2 .. -2) := [10.0];
      begin
         pragma
           Assert
             (Moving_Max_Moment (30.0, One, Empty).Value
                = M.T.Moving_Moment'(75.0, 15.0, 15.0));
         pragma
           Assert
             (Moving_Max_Moment (60.0, Z, Gaps).Value
                = M.T.Moving_Moment'(0.0, 0.0, 0.0));
         for X of Real_Array'[0.0, 15.0, 30.0, 60.0] loop
            pragma
              Assert
                (Moving_Max_Moment_At (60.0, X, Z, Gaps).Value
                   = M.T.Moving_Moment'(0.0, X, X));
         end loop;
         pragma
           Assert
             (Moving_Max_Moment (10.0, [5.0, 5.0], [20.0]).Value.Front = 5.0);
         pragma
           Assert
             (Tag (Moving_Max_Moment_At (0.0, -1.0, Empty, Gaps).Fault)
                = "InvalidInput:span");
         pragma
           Assert
             (Tag (Moving_Max_Moment_At (10.0, -1.0, Empty, Gaps).Fault)
                = "InvalidInput:section");
         pragma
           Assert
             (Tag (Moving_Max_Moment (10.0, [-1.0], Gaps).Fault)
                = "InvalidInput:axles");
         pragma
           Assert
             (Error_Text (Moving_Max_Moment (10.0, One, [-1.0]).Fault)
                = "slice spacings has length 1, needed is 0");
         pragma
           Assert
             (Tag (Influence_Deflection (1.0, 0.5, 0.5, 0.0, 0.0).Fault)
                = "InvalidInput:e");
         pragma Assert (Influence_Shear (4.0, 2.0, 2.0).Value = -0.5);
         pragma Assert (Influence_Slope (4.0, 2.0, 2.0, 1.0, 1.0).Value = 0.0);
         pragma
           Assert
             (Tag
                (Influence_Deflection
                   (F.Max_Value,
                    F.Max_Value / 2.0,
                    F.Max_Value / 2.0,
                    1.0,
                    1.0)
                   .Fault)
                = "NoValue");
         pragma
           Assert
             (Tag (Moving_Max_Moment (F.Max_Value, [F.Max_Value], Empty).Fault)
                = "NoValue");
      end Edges;
      Count, Units : Natural := 0;
      Data         : constant Rows.Vector :=
        Read ("tests/fixtures/beams" & Suffix)
        & Read ("tests/data/influence_deflection" & Suffix);
   begin
      --  Given generated rows, when replayed, then values and error tags agree.
      for R of Data loop
         declare
            Name : constant String := Image (R.Function_Name);
         begin
            if Name (1 .. 7) in "influen" | "moving_" then
               Replay_Row (R);
               Count := Count + 1;
            elsif Name = "simple_point"
              and then Image (R.What) = "at"
              and then Image (R.Error_Tag) = ""
              and then R.Ctor (3) = 1.0
            then
               Unit_Row (R);
               Units := Units + 1;
            end if;
         end;
      end loop;
      pragma Assert (Count = 296 and Units > 0);
      Properties;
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
