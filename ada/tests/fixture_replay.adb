with Ada.Characters.Handling;
with Ada.Text_IO;
with Ada.Strings.Fixed;
with Ricemath_Beams.Floats;

package body Fixture_Replay is
   use type Ada.Containers.Count_Type;
   use type Text.Unbounded_String;
   package F is new Ricemath_Beams.Floats (Long_Float);
   function Finite (X : Long_Float) return Boolean renames F.Is_Finite;
   function Scalar (Field : String) return Long_Float is
      S : constant String := Ada.Characters.Handling.To_Lower (Field);
   begin
      if S = "nan" then
         return F.From_Bits (16#7ff8_0000_0000_0000#);
      elsif S = "inf" or else S = "+inf" then
         return F.From_Bits (16#7ff0_0000_0000_0000#);
      elsif S = "-inf" then
         return F.From_Bits (16#fff0_0000_0000_0000#);
      end if;
      return Long_Float'Value (Field);
   end Scalar;
   function Field (Line : String; N : Positive; Sep : Character) return String
   is
      Start : Positive := Line'First;
      Stop  : Natural;
   begin
      for J in 1 .. N loop
         Stop := Ada.Strings.Fixed.Index (Line, String'(1 => Sep), Start);
         if J = N then
            return Line (Start .. (if Stop = 0 then Line'Last else Stop - 1));
         end if;
         Start := (if Stop = 0 then raise Constraint_Error else Stop + 1);
      end loop;
      raise Constraint_Error;
   end Field;
   function Numbers
     (Field : String; Separator : Character := ',') return Values.Vector
   is
      Result : Values.Vector;
   begin
      if Field /= "-" then
         for J in
           1 .. Ada.Strings.Fixed.Count (Field, String'(1 => Separator)) + 1
         loop
            Result.Append
              (Scalar (Fixture_Replay.Field (Field, J, Separator)));
         end loop;
      end if;
      return Result;
   end Numbers;
   function Parse (Line : String; Number : Positive) return Row is
      function Col (N : Positive) return String
      is (Field (Line, N, ASCII.HT));
   begin
      if Ada.Strings.Fixed.Count (Line, String'(1 => ASCII.HT)) /= 6
        or else Ada.Strings.Fixed.Count (Col (4), ";") /= 1
      then
         raise Constraint_Error;
      end if;
      declare
         Oracle : constant String := Col (5);
         Result : Row :=
           (Text.To_Unbounded_String (Col (1)),
            Text.To_Unbounded_String (Col (2)),
            Text.Null_Unbounded_String,
            Natural'Value (Col (3)),
            Numbers (Field (Col (4), 1, ';')),
            Numbers (Field (Col (4), 2, ';')),
            Values.Empty_Vector,
            Numbers (Col (6)),
            (if Col (7) = "-" then 0.0 else Scalar (Col (7))),
            Number);
      begin
         if Oracle'Length >= 4 and then Oracle (1 .. 4) = "err:" then
            Result.Error_Tag :=
              Text.To_Unbounded_String (Oracle (5 .. Oracle'Last));
         else
            Result.Oracle := Numbers (Oracle);
         end if;
         return Result;
      end;
   exception
      when Constraint_Error =>
         raise Fixture_Error with "bad fixture line" & Number'Image;
   end Parse;
   function Read (Path : String) return Rows.Vector is
      File    : Ada.Text_IO.File_Type;
      Data    : Rows.Vector;
      Number  : Natural := 0;
      Header  : Boolean := False;
      Columns : constant String :=
        "function"
        & ASCII.HT
        & "what"
        & ASCII.HT
        & "case"
        & ASCII.HT
        & "args"
        & ASCII.HT
        & "o"
        & ASCII.HT
        & "scale"
        & ASCII.HT
        & "k";
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Raw  : constant String := Ada.Text_IO.Get_Line (File);
            Line : constant String :=
              (if Raw'Length > 0 and then Raw (Raw'Last) = ASCII.CR
               then Raw (Raw'First .. Raw'Last - 1)
               else Raw);
         begin
            Number := Number + 1;
            if Line'Length > 0 and then Line (Line'First) = '#' then
               null;
            elsif not Header then
               if Line /= Columns then
                  raise Fixture_Error
                    with Path & ": line" & Number'Image & ": bad columns";
               end if;
               Header := True;
            else
               Data.Append (Parse (Line, Number));
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      if not Header then
         raise Fixture_Error
           with Path & ": line" & Number'Image & ": missing header";
      end if;
      return Data;
   exception
      when others =>
         if Ada.Text_IO.Is_Open (File) then
            Ada.Text_IO.Close (File);
         end if;
         raise;
   end Read;
   function Matches (Y, Oracle, Scale, K, Epsilon : Long_Float) return Boolean
   is (Finite (Y)
       and then (abs Scale = F.From_Bits (16#7ff0_0000_0000_0000#)
                 or else abs (Y - Oracle) <= K * Epsilon * Scale));
   procedure Replay (Item : Row; Epsilon : Long_Float) is
      Y    : constant Outcome := Evaluate (Item.Ctor, Item.Call);
      Good : Boolean := Y.Error_Tag = Item.Error_Tag;
   begin
      if Good and then Text.Length (Item.Error_Tag) = 0 then
         Good :=
           Y.Value.Length = Item.Oracle.Length
           and then Item.Scale.Length = Item.Oracle.Length;
         if Good then
            for J in Item.Oracle.First_Index .. Item.Oracle.Last_Index loop
               Good :=
                 Good
                 and then Matches
                            (Y.Value (J),
                             Item.Oracle (J),
                             Item.Scale (J),
                             Item.K,
                             Epsilon);
            end loop;
         end if;
      end if;
      if not Good then
         raise Fixture_Error with "replay failed at line" & Item.Line'Image;
      end if;
   end Replay;
end Fixture_Replay;
