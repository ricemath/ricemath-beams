with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Replay;   use Fixture_Replay;
with Ricemath_Beams;   use Ricemath_Beams;
with Ricemath_Beams.Floats;
with Ricemath_Beams.Influence;
with Ricemath_Beams.Moving;

package body Influence_Moving_Tests is
   generic
      type Real is digits <>;
   package Checks is
      procedure Fixtures;
      procedure Unit_Rows;
      procedure Moving_Properties;
      procedure Edges;
   end Checks;
   package body Checks is
      package F is new Ricemath_Beams.Floats (Real);
      package I is new Ricemath_Beams.Influence (Real);
      package M is new Ricemath_Beams.Moving (Real);
      use type M.T.Moving_Moment;
      use type Rows.Vector;
      function Arg (R : Row; J : Positive) return Real
      is (F.From_F64 (R.Ctor (J)));
      function Tag (E : Error) return String is
      begin
         case E.Kind is
            when Invalid_Input   =>
               return "InvalidInput:" & E.Name.all;

            when Length_Mismatch =>
               return "LengthMismatch:" & E.Slice_Name.all;

            when No_Value        =>
               return "NoValue";
         end case;
      end Tag;
      procedure Replay_Row (R : Row) is
         Name : constant String := Image (R.Function_Name);
         Y    : Values.Vector;
         S    : I.Result;
         V    : M.Result;
      begin
         if Name = "influence_reaction_a" then
            S := I.Influence_Reaction_A (Arg (R, 1), Arg (R, 2));
         elsif Name = "influence_reaction_b" then
            S := I.Influence_Reaction_B (Arg (R, 1), Arg (R, 2));
         elsif Name = "influence_shear" then
            S := I.Influence_Shear (Arg (R, 1), Arg (R, 2), Arg (R, 3));
         elsif Name = "influence_moment" then
            S := I.Influence_Moment (Arg (R, 1), Arg (R, 2), Arg (R, 3));
         elsif Name = "influence_deflection" then
            S :=
              I.Influence_Deflection
                (Arg (R, 1), Arg (R, 2), Arg (R, 3), Arg (R, 4), Arg (R, 5));
         elsif Name = "influence_slope" then
            S :=
              I.Influence_Slope
                (Arg (R, 1), Arg (R, 2), Arg (R, 3), Arg (R, 4), Arg (R, 5));
         else
            declare
               Start    : constant Positive :=
                 (if Name = "moving_max_moment_at" then 3 else 2);
               N        : constant Natural := Natural (R.Ctor.Element (Start));
               P        : constant Positive := Start + 1;
               Axles    : M.Real_Array (1 .. N);
               Spacings : M.Real_Array (1 .. Natural (R.Ctor.Element (P)));
            begin
               for J in Axles'Range loop
                  Axles (J) := Arg (R, P + J);
               end loop;
               for J in Spacings'Range loop
                  Spacings (J) := Arg (R, P + N + J);
               end loop;
               V :=
                 (if Start = 3
                  then
                    M.Moving_Max_Moment_At
                      (Arg (R, 1), Arg (R, 2), Axles, Spacings)
                  else M.Moving_Max_Moment (Arg (R, 1), Axles, Spacings));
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
         Assert
           (Replay
              (R,
               Y,
               (if S.Success then "" else Tag (S.Fault)),
               F.To_F64 (F.Epsilon)),
            Name & R.Case_Number'Image);
      end Replay_Row;
      procedure Fixtures is
         Count : Natural := 0;
         Suffix : constant String :=
           (if Real'Machine_Mantissa = 24 then "_f32.tsv" else ".tsv");
         Data : constant Rows.Vector := Read ("tests/fixtures/beams" & Suffix) &
           Read ("tests/data/influence_deflection" & Suffix);
      begin
         --  Given generated rows, when replayed, then values and error tags agree.
         for R of Data
         loop
            declare
               Name : constant String := Image (R.Function_Name);
            begin
               if Name (1 .. 7) = "influen" or else Name (1 .. 7) = "moving_" then
                  Replay_Row (R);
                  Count := Count + 1;
               end if;
            end;
         end loop;
         Assert (Count = 296, "all influence and moving rows");
      end Fixtures;
      --  Given unit-force rows, when evaluated, then all four response fields agree.
      procedure Unit_Rows is
         Count : Natural := 0;
         S     : I.Result;
         function Fits (R : Row; J : Positive; V : Real) return Boolean
         is (Matches
               (F.To_F64 (V),
                R.Oracle (J),
                R.Scale (J),
                R.K,
                F.To_F64 (F.Epsilon)));
      begin
         for R of
           Read
             ("tests/fixtures/"
              & (if Real'Machine_Mantissa = 24
                 then "beams_f32.tsv"
                 else "beams.tsv"))
         loop
            if Image (R.Function_Name) = "simple_point"
              and then Image (R.What) = "at"
              and then Image (R.Error_Tag) = ""
              and then Arg (R, 3) = 1.0
            then
               declare
                  L       : constant Real := Arg (R, 1);
                  A       : constant Real := Arg (R, 2);
                  X       : constant Real := F.From_F64 (R.Call (1));
                  E       : constant Real := F.From_F64 (R.Call (2));
                  Inertia : constant Real := F.From_F64 (R.Call (3));
                  RA      : constant I.Result := I.Influence_Reaction_A (L, A);
                  RB      : constant I.Result := I.Influence_Reaction_B (L, A);
                  Swapped : constant I.Result := I.Influence_Moment (L, A, X);
               begin
                  Assert
                    (abs (RA.Value + RB.Value - 1.0) <= 2.0 * F.Epsilon,
                     "force sum");
                  S := I.Influence_Shear (L, X, A);
                  Assert (Fits (R, 1, S.Value), "unit shear");
                  S := I.Influence_Moment (L, X, A);
                  Assert (Fits (R, 2, S.Value), "unit moment");
                  Assert
                    (abs (S.Value - Swapped.Value) <= 4.0 * F.Epsilon * L,
                     "moment reciprocity");
                  S := I.Influence_Slope (L, X, A, E, Inertia);
                  Assert (Fits (R, 3, S.Value), "unit slope");
                  S := I.Influence_Deflection (L, X, A, E, Inertia);
                  Assert (Fits (R, 4, S.Value), "unit deflection");
                  S := I.Influence_Deflection (L, A, X, E, Inertia);
                  Assert (Fits (R, 4, S.Value), "Maxwell reciprocity");
                  Count := Count + 1;
               end;
            end if;
         end loop;
         Assert (Count > 0, "unit-force fixture coverage");
      end Unit_Rows;
      function Train_Moment (Span, Section, Front : Real) return Real is
         Axles : constant M.Real_Array := [8.0, 32.0, 32.0];
         Sum   : Real := 0.0;
         X     : Real;
      begin
         for K in 0 .. 2 loop
            X := Front - Real (K) * 14.0;
            if X >= 0.0 and then X <= Span then
               Sum :=
                 Sum
                 + Axles (Axles'First + K)
                   * I.Influence_Moment (Span, Section, X).Value;
            end if;
         end loop;
         return Sum;
      end Train_Moment;
      --  Given a train, when maximized, then grids are bounded and the maximum is attained.
      procedure Moving_Properties is
         Axles            : constant M.Real_Array := [8.0, 32.0, 32.0];
         Spacings         : constant M.Real_Array := [14.0, 14.0];
         
         V, At_Section    : M.Result;
         Tolerance, Front : Real;
      begin
         for Section of M.Real_Array'[15.0, 30.0, 36.0] loop
            V := M.Moving_Max_Moment_At (60.0, Section, Axles, Spacings);
            Tolerance :=
              Real'Max (Real (1.0E-12), 32.0 * F.Epsilon) * V.Value.Value;
            Assert
              (abs (V.Value.Value
                    - Train_Moment (60.0, Section, V.Value.Front))
               <= Tolerance,
               "at maximum attained");
            for J in 0 .. 2000 loop
               Front := Real (J) * 88.0 / 2000.0;
               Assert
                 (Train_Moment (60.0, Section, Front)
                  <= V.Value.Value + Tolerance,
                  "front grid bound");
            end loop;
         end loop;
         for Span of M.Real_Array'[30.0, 60.0] loop
            V := M.Moving_Max_Moment (Span, Axles, Spacings);
            Tolerance :=
              Real'Max (Real (1.0E-12), 32.0 * F.Epsilon) * V.Value.Value;
            for J in 0 .. 200 loop
               At_Section :=
                 M.Moving_Max_Moment_At
                   (Span, Real (J) * Span / 200.0, Axles, Spacings);
               Assert
                 (At_Section.Value.Value <= V.Value.Value + Tolerance,
                  "section grid bound");
            end loop;
            At_Section :=
              M.Moving_Max_Moment_At (Span, V.Value.Section, Axles, Spacings);
            Assert
              (abs (At_Section.Value.Value - V.Value.Value) <= Tolerance,
               "absolute maximum attained");
         end loop;
      end Moving_Properties;
      --  Given edge inputs, when evaluated, then ties, zeros and first errors match Rust.
      procedure Edges is
         Empty    : constant M.Real_Array (1 .. 0) := [];
         Zero     : constant M.Real_Array := [0.0, 0.0, 0.0];
         Spacings : constant M.Real_Array := [14.0, 14.0];
         One      : constant M.Real_Array (-2 .. -2) := [10.0];
         V        : M.Result;
         S        : I.Result;
      begin
         V := M.Moving_Max_Moment (30.0, One, Empty);
         Assert (V.Value = M.T.Moving_Moment'(75.0, 15.0, 15.0), "single axle");
         V := M.Moving_Max_Moment (60.0, Zero, Spacings);
         Assert (V.Value = M.T.Moving_Moment'(0.0, 0.0, 0.0), "zero train");
         for Section of M.Real_Array'[0.0, 15.0, 30.0, 60.0] loop
            V := M.Moving_Max_Moment_At (60.0, Section, Zero, Spacings);
            Assert (V.Value.Value = 0.0 and V.Value.Front = Section, "zero ties");
         end loop;
         V := M.Moving_Max_Moment (10.0, M.Real_Array'[5.0, 5.0], M.Real_Array'[20.0]);
         Assert (V.Value.Front = 5.0, "earlier positive tie");
         V := M.Moving_Max_Moment_At (0.0, -1.0, Empty, Spacings);
         Assert (Tag (V.Fault) = "InvalidInput:span", "span first");
         V := M.Moving_Max_Moment_At (10.0, -1.0, Empty, Spacings);
         Assert
           (Tag (V.Fault) = "InvalidInput:section", "section before train");
         V := M.Moving_Max_Moment (10.0, M.Real_Array'[-1.0], Spacings);
         Assert
           (Error_Text (V.Fault)
            = "invalid input axles: must be finite and at least 0",
            "axles before count");
         V := M.Moving_Max_Moment (10.0, One, M.Real_Array'[-1.0]);
         Assert
           (Error_Text (V.Fault) = "slice spacings has length 1, needed is 0",
            "count first");
         S := I.Influence_Deflection (1.0, 0.5, 0.5, 0.0, 0.0);
         Assert (Tag (S.Fault) = "InvalidInput:e", "stiffness order");
         S := I.Influence_Shear (4.0, 2.0, 2.0);
         Assert (S.Value = -0.5, "right side shear");
         S := I.Influence_Slope (4.0, 2.0, 2.0, 1.0, 1.0);
         Assert (S.Value = 0.0, "symmetric slope");
         S :=
           I.Influence_Deflection
             (F.Max_Value, F.Max_Value / 2.0, F.Max_Value / 2.0, 1.0, 1.0);
         Assert (Tag (S.Fault) = "NoValue", "deflection overflow is a value");
         V :=
           M.Moving_Max_Moment
             (F.Max_Value, M.Real_Array'[F.Max_Value], Empty);
         Assert (Tag (V.Fault) = "NoValue", "moving overflow is a value");
      end Edges;
   end Checks;
   package Single is new Checks (Float);
   package Double is new Checks (Long_Float);
   procedure Run (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Single.Fixtures;
      Double.Fixtures;
      Single.Unit_Rows;
      Double.Unit_Rows;
      Single.Moving_Properties;
      Double.Moving_Properties;
      Single.Edges;
      Double.Edges;
   end Run;
end Influence_Moving_Tests;
