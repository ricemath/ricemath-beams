with Ada.Characters.Handling;
with Ada.Text_IO;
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
   package Fields is new
     Ada.Containers.Vectors (Positive, Text.Unbounded_String);
   function Split (Line : String; Separator : Character) return Fields.Vector
   is
      Result : Fields.Vector;
      Start  : Positive := Line'First;
   begin
      for J in Line'Range loop
         if Line (J) = Separator then
            Result.Append (Text.To_Unbounded_String (Line (Start .. J - 1)));
            Start := J + 1;
         end if;
      end loop;
      Result.Append (Text.To_Unbounded_String (Line (Start .. Line'Last)));
      return Result;
   end Split;
   function Numbers
     (Field : String; Separator : Character := ',') return Values.Vector
   is
      Result : Values.Vector;
   begin
      if Field /= "-" then
         for Part of Split (Field, Separator) loop
            Result.Append (Scalar (Image (Part)));
         end loop;
      end if;
      return Result;
   end Numbers;
   function Parse (Line : String; Number : Positive) return Row is
      Col    : constant Fields.Vector := Split (Line, ASCII.HT);
      Result : Row;
   begin
      if Col.Length /= 7 then
         raise Constraint_Error with "expected seven columns";
      end if;
      Result.Function_Name := Col (1);
      Result.What := Col (2);
      Result.Case_Number := Natural'Value (Image (Col (3)));
      declare
         Args   : constant Fields.Vector := Split (Image (Col (4)), ';');
         Oracle : constant String := Image (Col (5));
      begin
         if Args.Length /= 2 then
            raise Constraint_Error with "expected constructor;call";
         end if;
         Result.Ctor := Numbers (Image (Args (1)));
         Result.Call := Numbers (Image (Args (2)));
         if Oracle'Length >= 4 and then Oracle (1 .. 4) = "err:" then
            Result.Error_Tag :=
              Text.To_Unbounded_String (Oracle (5 .. Oracle'Last));
         else
            Result.Oracle := Numbers (Oracle);
         end if;
      end;
      Result.Scale := Numbers (Image (Col (6)));
      Result.K :=
        (if Image (Col (7)) = "-" then 0.0 else Scalar (Image (Col (7))));
      Result.Line := Number;
      return Result;
   exception
      when Constraint_Error =>
         raise Fixture_Error with "bad fixture line" & Number'Image;
   end Parse;
   function Read (Path : String) return Rows.Vector is
      File    : Ada.Text_IO.File_Type;
      Data    : Rows.Vector;
      Number  : Natural := 0;
      Header  : Boolean := False;
      use type Fields.Vector;
      Columns : constant Fields.Vector :=
        Split ("function|what|case|args|o|scale|k", '|');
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
               if Split (Line, ASCII.HT) /= Columns then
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
