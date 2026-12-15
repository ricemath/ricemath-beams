with AUnit.Assertions;
with Fixture_Replay; use Fixture_Replay;
with Ricemath_Beams; use Ricemath_Beams;
with Ricemath_Beams.Floats;
with Ricemath_Beams.Influence;
with Ricemath_Beams.Moving;
package body Influence_Moving_Tests is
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
   function Tag (E : Error) return String is
     (case E.Kind is
        when Invalid_Input => "InvalidInput:" & E.Name.all,
        when Length_Mismatch => "LengthMismatch:" & E.Slice_Name.all,
        when No_Value => "NoValue");
   function Scalar (Op : Positive; C : Values.Vector) return I.Scalar_Result is
      L : constant Real := N (C (1));
      X : constant Real := N (C (2));
   begin
      return (case Op is
         when 1 => I.Influence_Reaction_A (L, X),
         when 2 => I.Influence_Reaction_B (L, X),
         when 3 => I.Influence_Shear (L, X, N (C (3))),
         when 4 => I.Influence_Moment (L, X, N (C (3))),
         when 5 => I.Influence_Deflection (L, X, N (C (3)), N (C (4)), N (C (5))),
         when others => I.Influence_Slope (L, X, N (C (3)), N (C (4)), N (C (5))));
   end Scalar;
   type Counts is array (1 .. 8) of Natural;
   Seen, Errors : Counts := [others => 0];
   procedure Replay_Row (R : Row; Op : Positive) is
      V : Values.Vector;
      E : Text.Unbounded_String;
      C : Values.Vector := R.Ctor;
   begin
      if Op <= 6 then
         declare
            Y : constant I.Scalar_Result := Scalar (Op, C);
         begin
            if Y.Success then
               V.Append (W (Y.Value));
               if Op = 1 then
                  Check (abs (Y.Value + Scalar (2, C).Value - 1.0) <= 2.0 * F.Epsilon);
               elsif Op = 4 or else Op = 5 then
                  C.Replace_Element (2, R.Ctor (3));
                  C.Replace_Element (3, R.Ctor (2));
                  Check (abs (Y.Value - Scalar (Op, C).Value) <= N (2.0 * R.K * W (F.Epsilon) * R.Scale (1)));
               end if;
            else
               E := Text.To_Unbounded_String (Tag (Y.Fault));
            end if;
         end;
      else
         declare
            Start : constant Positive := (if Op = 7 then 3 else 2);
            NA : constant Natural := Natural (C (Start));
            NS : constant Natural := Natural (C (Start + 1));
            A : constant M.Real_Array := [for J in 1 .. NA => N (C (Start + 1 + J))];
            S : constant M.Real_Array := [for J in 1 .. NS => N (C (Start + 1 + NA + J))];
            Y : constant M.Moving_Result :=
              (if Op = 7 then At_X (N (C (1)), N (C (2)), A, S) else All_X (N (C (1)), A, S));
         begin
            Check (Natural (C.Length) = Start + 1 + NA + NS);
            if Y.Success then
               V := W (Y.Value.Value) & W (Y.Value.Section) & W (Y.Value.Front);
            else
               E := Text.To_Unbounded_String (Tag (Y.Fault));
            end if;
         end;
      end if;
      Seen (Op) := Seen (Op) + 1;
      Errors (Op) := Errors (Op) + Boolean'Pos (Image (E) /= "");
      AUnit.Assertions.Assert (Replay (R, V, Image (E), W (F.Epsilon)), R.Line'Image);
   end Replay_Row;
   procedure File (Path : String) is
      Names : constant String := "reaction_a reaction_b shear moment deflection slope";
      Ops : constant array (1 .. 4) of Positive := [3, 4, 6, 5];
      Name : Text.Unbounded_String;
   begin
      for R of Read (Path) loop
         for Op in 1 .. 8 loop
            if Op <= 6 then
               Name := Text.To_Unbounded_String ("influence_" & Image (Text.To_Unbounded_String (Names)));
            end if;
         end loop;
      end loop;
   end File;
end Influence_Moving_Tests;
