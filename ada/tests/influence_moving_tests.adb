with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Replay;   use Fixture_Replay;
with Ricemath_Beams;   use Ricemath_Beams;
with Ricemath_Beams.Floats;
with Ricemath_Beams.Influence;
with Ricemath_Beams.Moving;

package body Influence_Moving_Tests is
   package F is new Ricemath_Beams.Floats (Real);
   package I is new Ricemath_Beams.Influence (Real);
   package M is new Ricemath_Beams.Moving (Real);
   type Counts is array (Positive range 1 .. 8) of Natural;
   Seen, Errors : Counts := [others => 0];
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
   function Index (Name : String) return Natural is
   begin
      if Name = "influence_reaction_a" then
         return 1;
      elsif Name = "influence_reaction_b" then
         return 2;
      elsif Name = "influence_shear" then
         return 3;
      elsif Name = "influence_moment" then
         return 4;
      elsif Name = "influence_deflection" then
         return 5;
      elsif Name = "influence_slope" then
         return 6;
      elsif Name = "moving_max_moment_at" then
         return 7;
      elsif Name = "moving_max_moment" then
         return 8;
      end if;
      return 0;
   end Index;
   function Scalar (R : Row; Op : Positive) return I.Scalar_Result is
      function C (J : Positive) return Real
      is (F.From_F64 (R.Ctor (J)));
   begin
      case Op is
         when 1      =>
            return I.Influence_Reaction_A (C (1), C (2));

         when 2      =>
            return I.Influence_Reaction_B (C (1), C (2));

         when 3      =>
            return I.Influence_Shear (C (1), C (2), C (3));

         when 4      =>
            return I.Influence_Moment (C (1), C (2), C (3));

         when 5      =>
            return I.Influence_Deflection (C (1), C (2), C (3), C (4), C (5));

         when others =>
            return I.Influence_Slope (C (1), C (2), C (3), C (4), C (5));
      end case;
   end Scalar;
   procedure Replay_Scalar (R : Row; Op : Positive) is
      Y : constant I.Scalar_Result := Scalar (R, Op);
      V : Values.Vector;
   begin
      if Y.Success then
         V.Append (F.To_F64 (Y.Value));
         Assert
           (Replay (R, V, "", F.To_F64 (F.Epsilon)),
            "scalar fixture" & R.Line'Image);
         if Op = 1 then
            Assert
              (abs (Y.Value
                    + I.Influence_Reaction_B
                        (F.From_F64 (R.Ctor (1)), F.From_F64 (R.Ctor (2)))
                        .Value
                    - 1.0)
               <= 2.0 * F.Epsilon,
               "reaction sum");
         elsif Op = 4 or else Op = 5 then
            declare
               S : Row := R;
            begin
               S.Ctor.Replace_Element (2, R.Ctor (3));
               S.Ctor.Replace_Element (3, R.Ctor (2));
               Assert
                 (abs (Y.Value - Scalar (S, Op).Value)
                  <= Real (R.K * F.To_F64 (F.Epsilon) * R.Scale (1) * 2.0),
                  "moment or Maxwell symmetry");
            end;
         end if;
      else
         Errors (Op) := Errors (Op) + 1;
         Assert
           (Replay (R, V, Tag (Y.Fault), F.To_F64 (F.Epsilon)),
            "scalar error" & R.Line'Image);
      end if;
   end Replay_Scalar;
   procedure Replay_Moving (R : Row; Op : Positive) is
      Start : constant Positive := (if Op = 7 then 3 else 2);
      N     : constant Natural := Natural (R.Ctor.Element (Start));
      NS    : constant Natural := Natural (R.Ctor.Element (Start + 1));
      A     : M.Real_Array (1 .. N);
      S     : M.Real_Array (1 .. NS);
      Y     : M.Moving_Result;
      V     : Values.Vector;
   begin
      Assert (Natural (R.Ctor.Length) = Start + 1 + N + NS, "train encoding");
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
         V.Append (F.To_F64 (Y.Value.Value));
         V.Append (F.To_F64 (Y.Value.Section));
         V.Append (F.To_F64 (Y.Value.Front));
      else
         Errors (Op) := Errors (Op) + 1;
      end if;
      Assert
        (Replay
           (R,
            V,
            (if Y.Success then "" else Tag (Y.Fault)),
            F.To_F64 (F.Epsilon)),
         "moving fixture" & R.Line'Image);
   end Replay_Moving;
   procedure File (Path : String) is
   begin
      for R of Read (Path) loop
         declare
            Op : constant Natural := Index (Image (R.Function_Name));
         begin
            if Op > 0 then
               Seen (Op) := Seen (Op) + 1;
               if Op <= 6 then
                  Replay_Scalar (R, Op);
               else
                  Replay_Moving (R, Op);
               end if;
            elsif Image (R.Function_Name) = "simple_point"
              and then Image (R.What) = "at"
              and then R.Ctor (3) = 1.0
              and then Image (R.Error_Tag) = ""
            then
               for J in 1 .. 4 loop
                  declare
                     L : constant Real := F.From_F64 (R.Ctor (1));
                     A : constant Real := F.From_F64 (R.Ctor (2));
                     X : constant Real := F.From_F64 (R.Call (1));
                     E : constant Real := F.From_F64 (R.Call (2));
                     B : constant Real := F.From_F64 (R.Call (3));
                     Y : constant I.Scalar_Result :=
                       (case J is
                          when 1      => I.Influence_Shear (L, X, A),
                          when 2      => I.Influence_Moment (L, X, A),
                          when 3      => I.Influence_Slope (L, X, A, E, B),
                          when others =>
                            I.Influence_Deflection (L, X, A, E, B));
                  begin
                     Assert
                       (Y.Success
                        and then Matches
                                   (F.To_F64 (Y.Value),
                                    R.Oracle (J),
                                    R.Scale (J),
                                    R.K,
                                    F.To_F64 (F.Epsilon)),
                        "unit point equivalence");
                  end;
               end loop;
            end if;
         end;
      end loop;
   end File;
   function Train (Span, Section, Front : Real) return Real is
      A      : constant M.Real_Array := [8.0, 32.0, 32.0];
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
      A        : constant M.Real_Array := [8.0, 32.0, 32.0];
      S        : constant M.Real_Array := [14.0, 14.0];
      Sections : constant M.Real_Array := [15.0, 30.0, 36.0];
      Spans    : constant M.Real_Array := [30.0, 60.0];
      Y        : M.Moving_Result;
      Tol      : Real;
   begin
      for X of Sections loop
         Y := M.Moving_Max_Moment_At (60.0, X, A, S);
         Tol := 8192.0 * F.Epsilon * Y.Value.Value;
         Assert
           (abs (Y.Value.Value - Train (60.0, X, Y.Value.Front)) <= Tol,
            "front attained");
         for J in 0 .. 2000 loop
            Assert
              (Train (60.0, X, Real (J) * 88.0 / 2000.0)
               <= Y.Value.Value + Tol,
               "front grid bound");
         end loop;
      end loop;
      for L of Spans loop
         Y := M.Moving_Max_Moment (L, A, S);
         Tol := 8192.0 * F.Epsilon * Y.Value.Value;
         for J in 0 .. 200 loop
            Assert
              (M.Moving_Max_Moment_At (L, Real (J) * L / 200.0, A, S)
                 .Value
                 .Value
               <= Y.Value.Value + Tol,
               "section grid bound");
         end loop;
         Assert
           (abs (M.Moving_Max_Moment_At (L, Y.Value.Section, A, S).Value.Value
                 - Y.Value.Value)
            <= Tol,
            "section attained");
      end loop;
      Y := M.Moving_Max_Moment (30.0, [10.0], []);
      Assert
        (Y.Value.Value = 75.0
         and then Y.Value.Section = 15.0
         and then Y.Value.Front = 15.0,
         "single axle");
      Y := M.Moving_Max_Moment (60.0, [0.0, 0.0, 0.0], S);
      Assert
        (Y.Value.Value = 0.0
         and then Y.Value.Section = 0.0
         and then Y.Value.Front = 0.0,
         "zero train");
      for X of Sections loop
         Y := M.Moving_Max_Moment_At (60.0, X, [0.0, 0.0, 0.0], S);
         Assert (Y.Value.Value = 0.0 and then Y.Value.Front = X, "zero tie");
      end loop;
   end Properties;
   --  Given invalid and extreme inputs, when called, then errors stay values.
   procedure Edges is
      Y : M.Moving_Result;
      V : I.Scalar_Result;
      A : constant M.Real_Array (5 .. 6) := [10.0, 10.0];
      S : constant M.Real_Array (9 .. 9) := [2.0];
   begin
      V := I.Influence_Shear (4.0, 2.0, 2.0);
      Assert (V.Value = -0.5, "right side shear");
      V := I.Influence_Deflection (0.0, -1.0, -1.0, 0.0, 0.0);
      Assert
        (Error_Text (V.Fault)
         = "invalid input span: must be finite and greater than 0",
         "first input");
      V := I.Influence_Slope (4.0, 2.0, 2.0, 0.0, 0.0);
      Assert
        (Error_Text (V.Fault)
         = "invalid input e: must be finite and greater than 0",
         "stiffness order");
      Y := M.Moving_Max_Moment (4.0, [], []);
      Assert
        (Error_Text (Y.Fault)
         = "invalid input axles: must contain at least one axle",
         "empty train");
      Y := M.Moving_Max_Moment (4.0, [-1.0], [0.0]);
      Assert
        (Error_Text (Y.Fault)
         = "invalid input axles: must be finite and at least 0",
         "axle before count");
      Y := M.Moving_Max_Moment (4.0, [1.0, 1.0], []);
      Assert (Y.Fault.Expected = 1 and then Y.Fault.Found = 0, "count detail");
      Y := M.Moving_Max_Moment (4.0, A, S);
      Assert
        (Y.Value.Value
         = M.Moving_Max_Moment (4.0, [10.0, 10.0], [2.0]).Value.Value,
         "array bounds");
      Assert
        (Y.Value.Value = 11.25
         and then Y.Value.Front = 2.5
         and then Y.Value.Section = 2.5,
         "earlier front tie");
      Y :=
        M.Moving_Max_Moment_At
          (F.Max_Value, F.Max_Value / 2.0, [F.Max_Value], []);
      Assert
        (not Y.Success and then Y.Fault.Kind = No_Value, "moment overflow");
      V := I.Influence_Deflection (F.Max_Value, 0.0, 0.0, 1.0, 1.0);
      Assert
        (not V.Success and then V.Fault.Kind = No_Value,
         "deflection overflow");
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
      Assert (Seen = [23, 23, 72, 72, 14, 14, 53, 25], "row coverage");
      Assert (Errors = [5, 5, 6, 6, 6, 6, 8, 5], "error coverage");
      Properties;
      Edges;
   end Run;
end Influence_Moving_Tests;
