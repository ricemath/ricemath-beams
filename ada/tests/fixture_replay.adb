with Ada.Characters.Handling;
with Ada.Exceptions;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with Ada.Unchecked_Conversion;
with Interfaces;

package body Fixture_Replay is
   use type Ada.Containers.Count_Type;
   use type Interfaces.Unsigned_64;
   use type Text.Unbounded_String;
   function From_Bits is new
     Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Long_Float);
   function Bits is new
     Ada.Unchecked_Conversion (Long_Float, Interfaces.Unsigned_64);

   function Finite (X : Long_Float) return Boolean
   is ((Bits (X) and 16#7ff0_0000_0000_0000#) /= 16#7ff0_0000_0000_0000#);

   function Scalar (Field : String) return Long_Float is
      S : constant String := Ada.Characters.Handling.To_Lower (Field);
   begin
      if S = "nan" then
         return From_Bits (16#7ff8_0000_0000_0000#);
      elsif S = "inf" or else S = "+inf" then
         return From_Bits (16#7ff0_0000_0000_0000#);
      elsif S = "-inf" then
         return From_Bits (16#fff0_0000_0000_0000#);
      end if;
      return Long_Float'Value (Field);
   end Scalar;

   function Numbers
     (Field : String; Separator : Character := ',') return Values.Vector
   is
      Result : Values.Vector;
      Start  : Positive := Field'First;
   begin
      if Field = "-" then
         return Result;
      end if;
      for J in Field'Range loop
         if Field (J) = Separator then
            Result.Append (Scalar (Field (Start .. J - 1)));
            Start := J + 1;
         end if;
      end loop;
      Result.Append (Scalar (Field (Start .. Field'Last)));
      return Result;
   end Numbers;

   function Parse (Line : String; Number : Positive) return Row is
      Fields : array (1 .. 7) of Text.Unbounded_String;
      Column : Positive := 1;
      Start  : Positive := Line'First;
      Result : Row;
   begin
      for J in Line'Range loop
         if Line (J) = ASCII.HT then
            if Column = Fields'Last then
               raise Constraint_Error with "too many columns";
            end if;
            Fields (Column) :=
              Text.To_Unbounded_String (Line (Start .. J - 1));
            Column := Column + 1;
            Start := J + 1;
         end if;
      end loop;
      if Column /= Fields'Last then
         raise Constraint_Error with "expected seven columns";
      end if;
      Fields (Column) := Text.To_Unbounded_String (Line (Start .. Line'Last));
      Result.Function_Name := Fields (1);
      Result.What := Fields (2);
      Result.Case_Number := Natural'Value (Image (Fields (3)));
      declare
         Args   : constant String := Image (Fields (4));
         Semi   : constant Natural := Ada.Strings.Fixed.Index (Args, ";");
         Oracle : constant String := Image (Fields (5));
      begin
         if Semi = 0 then
            raise Constraint_Error with "args without semicolon";
         end if;
         Result.Ctor := Numbers (Args (Args'First .. Semi - 1));
         Result.Call := Numbers (Args (Semi + 1 .. Args'Last));
         if Oracle'Length >= 4 and then Oracle (1 .. 4) = "err:" then
            Result.Error_Tag :=
              Text.To_Unbounded_String (Oracle (5 .. Oracle'Last));
         else
            Result.Oracle := Numbers (Oracle);
         end if;
      end;
      Result.Scale := Numbers (Image (Fields (6)));
      Result.K :=
        (if Image (Fields (7)) = "-"
         then 0.0
         else Scalar (Image (Fields (7))));
      Result.Line := Number;
      return Result;
   exception
      when E : Constraint_Error =>
         raise Fixture_Error
           with
             "line"
             & Number'Image
             & ": "
             & Ada.Exceptions.Exception_Message (E);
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
   is
   begin
      if not Finite (Y) then
         return False;
      elsif abs Scale = From_Bits (16#7ff0_0000_0000_0000#) then
         return True;
      end if;
      return abs (Y - Oracle) <= K * Epsilon * Scale;
   end Matches;

   function Replay
     (Data : Rows.Vector; Function_Name, What : String; Epsilon : Long_Float)
      return Report
   is
      Result : Report;
   begin
      for R of Data loop
         if Image (R.Function_Name) = Function_Name
           and then Image (R.What) = What
         then
            Result.Count := Result.Count + 1;
            declare
               Y    : constant Outcome := Evaluate (R.Ctor, R.Call);
               Good : Boolean := Y.Error_Tag = R.Error_Tag;
            begin
               if Text.Length (R.Error_Tag) > 0 then
                  Result.Errors := Result.Errors + 1;
               else
                  Good :=
                    Good
                    and then Y.Value.Length = R.Oracle.Length
                    and then R.Scale.Length = R.Oracle.Length;
                  if Good then
                     for J in R.Oracle.First_Index .. R.Oracle.Last_Index loop
                        Good :=
                          Good
                          and Matches
                                (Y.Value (J),
                                 R.Oracle (J),
                                 R.Scale (J),
                                 R.K,
                                 Epsilon);
                        if Finite (Y.Value (J))
                          and then Finite (R.Scale (J))
                          and then R.Scale (J) > 0.0
                        then
                           Result.Worst :=
                             Long_Float'Max
                               (Result.Worst,
                                abs (Y.Value (J) - R.Oracle (J))
                                / (Epsilon * R.Scale (J)));
                        end if;
                     end loop;
                  end if;
               end if;
               if not Good then
                  raise Fixture_Error
                    with "line" & R.Line'Image & ": replay failed";
               end if;
            end;
         end if;
      end loop;
      if Result.Count = 0 then
         raise Fixture_Error with "no rows for " & Function_Name & " " & What;
      end if;
      return Result;
   end Replay;
end Fixture_Replay;
