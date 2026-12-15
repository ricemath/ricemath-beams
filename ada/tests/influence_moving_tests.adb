with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Replay;   use Fixture_Replay;
with Ricemath_Beams;   use Ricemath_Beams;
with Ricemath_Beams.Floats;
with Ricemath_Beams.Influence;
with Ricemath_Beams.Moving;

package body Influence_Moving_Tests is
   generic
      type Real is digits <>;
   procedure Check;
   procedure Check is
      package F is new Ricemath_Beams.Floats (Real);
      package I is new Ricemath_Beams.Influence (Real);
      package M is new Ricemath_Beams.Moving (Real);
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
            if not V.Success then
               Assert
                 (Replay (R, Y, Tag (V.Fault), F.To_F64 (F.Epsilon)),
                  Name & R.Case_Number'Image & " error");
               return;
            end if;
            Y.Append (F.To_F64 (V.Value.Value));
            Y.Append (F.To_F64 (V.Value.Section));
            Y.Append (F.To_F64 (V.Value.Front));
            Assert
              (Replay (R, Y, "", F.To_F64 (F.Epsilon)),
               Name & R.Case_Number'Image);
            return;
         end if;
         if S.Success then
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
      Count : Natural := 0;
   begin
      --  Given generated rows, when both precisions run, then all values and errors agree.
      for R of
        Read
          ("tests/fixtures/"
           & (if Real'Machine_Mantissa = 24
              then "beams_f32.tsv"
              else "beams.tsv"))
      loop
         declare
            Name : constant String := Image (R.Function_Name);
         begin
            if (Name'Length >= 10 and then Name (1 .. 10) = "influence_")
              or else Name = "moving_max_moment_at"
              or else Name = "moving_max_moment"
            then
               Replay_Row (R);
               Count := Count + 1;
            end if;
         end;
      end loop;
      Assert (Count = 268, "all fixture rows selected");
      Count := 0;
      for R of
        Read
          ("tests/data/influence_deflection"
           & (if Real'Machine_Mantissa = 24 then "_f32.tsv" else ".tsv"))
      loop
         Replay_Row (R);
         Count := Count + 1;
      end loop;
      Assert (Count = 28, "all displacement fixture rows selected");
   end Check;
   procedure Single is new Check (Float);
   procedure Double is new Check (Long_Float);
   procedure Run (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Single;
      Double;
   end Run;
end Influence_Moving_Tests;
