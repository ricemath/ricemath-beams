with Ada.Characters.Handling;
with Ada.Containers.Indefinite_Vectors;
with Ada.Directories;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions; use AUnit.Assertions;
with Beam_Example;

package body Document_Tests is
   package Lines is new Ada.Containers.Indefinite_Vectors (Positive, String);
   use Ada.Strings.Fixed;
   use Ada.Text_IO;
   function Read (Path : String) return Lines.Vector is
      File : File_Type;
      Data : Lines.Vector;
   begin
      Open (File, In_File, Path);
      while not End_Of_File (File) loop
         Data.Append (Get_Line (File));
      end loop;
      Close (File);
      return Data;
   end Read;
   function Contains (Data : Lines.Vector; Text : String) return Boolean is
   begin
      for Line of Data loop
         if Index (Line, Text) > 0 then
            return True;
         end if;
      end loop;
      return False;
   end Contains;
   Page : constant Lines.Vector := Read ("docs/ada.md");
   procedure Same_Block (Marker : String; Actual : Lines.Vector) is
      Start : Positive := 1;
   begin
      while Start <= Page.Last_Index and then Page (Start) /= Marker loop
         Start := Start + 1;
      end loop;
      Assert (Start < Page.Last_Index, "missing " & Marker);
      Start := Start + 1;
      for N in Actual.First_Index .. Actual.Last_Index loop
         Assert
           (Start <= Page.Last_Index and then Page (Start) = Actual (N),
            "docs/ada.md line" & Start'Image & " differs from " & Marker);
         Start := Start + 1;
      end loop;
      Assert (Page (Start) = "```", "extra line in " & Marker);
   end Same_Block;
   --  Given public declarations, when checked, then each has a complete section.
   procedure Coverage is
      Search     : Ada.Directories.Search_Type;
      Entry_Info : Ada.Directories.Directory_Entry_Type;
      Count      : Natural := 0;
   begin
      Ada.Directories.Start_Search (Search, "ada/src", "*.ads");
      while Ada.Directories.More_Entries (Search) loop
         Ada.Directories.Get_Next_Entry (Search, Entry_Info);
         --  Private child units implement the binding and are not user API.
         if not Contains
                  (Read (Ada.Directories.Full_Name (Entry_Info)),
                   "private package ")
         then
            for Line of Read (Ada.Directories.Full_Name (Entry_Info)) loop
               exit when Trim (Line, Ada.Strings.Both) = "private";
               declare
                  Pos  : constant Natural := Index (Line, "function ");
                  Last : Natural := Pos + 9;
               begin
                  if Pos > 0
                    and then Index (Trim (Line, Ada.Strings.Both), "function ")
                             = 1
                  then
                     while Last <= Line'Last
                       and then (Ada.Characters.Handling.Is_Alphanumeric
                                   (Line (Last))
                                 or else Line (Last) = '_')
                     loop
                        Last := Last + 1;
                     end loop;
                     declare
                        Name   : constant String := Line (Pos + 9 .. Last - 1);
                        Found  : Boolean := False;
                        Fields : array (1 .. 4) of Boolean :=
                          [others => False];
                     begin
                        for Text of Page loop
                           if Text = "### " & Name then
                              Found := True;
                           elsif Found and then Index (Text, "### ") = 1 then
                              exit;
                           elsif Found then
                              Fields (1) :=
                                Fields (1) or Index (Text, "**Call:") > 0;
                              Fields (2) :=
                                Fields (2) or Index (Text, "**Units:") > 0;
                              Fields (3) :=
                                Fields (3) or Index (Text, "**Errors:") > 0;
                              Fields (4) :=
                                Fields (4) or Index (Text, "**Example:") > 0;
                           end if;
                        end loop;
                        Assert
                          (Found and Fields = [True, True, True, True], Name);
                        Count := Count + 1;
                     end;
                  end if;
               end;
            end loop;
         end if;
      end loop;
      Ada.Directories.End_Search (Search);
      Assert (Count > 20, "public Ada declarations were not scanned");
   end Coverage;
   --  Given Alire metadata, when read, then owner fields and length agree.
   procedure Metadata is
      Data : constant Lines.Vector := Read ("ada/alire.toml");
   begin
      for Field of Data loop
         if Index (Field, "description = """) = 1 then
            Assert
              (Field'Length - 16 <= 72, "description exceeds 72 characters");
         end if;
      end loop;
      Assert (Contains (Data, "description = """), "description");
      Assert (Contains (Data, "long-description = '''"), "long-description");
      Assert (Contains (Data, "https://ricemath.com/beams"), "website");
      Assert
        (Contains (Data, "website = ""https://ricemath.com/beams"""),
         "website field");
      Assert (Contains (Data, "authors = [""Kevin J. Rice""]"), "authors");
      Assert
        (Contains
           (Data, "maintainers = [""Kevin J. Rice <info@ricemath.com>""]"),
         "maintainers");
      Assert
        (Contains (Data, "maintainers-logins = [""justanyone""]"), "login");
      Assert (Contains (Data, "licenses = ""MIT OR Apache-2.0"""), "licenses");
      Assert (Contains (Data, "tags = ["), "tags");
   end Metadata;
   --  Given the example, when run, then its source and output equal the page.
   procedure Example is
      Output : File_Type;
      Path   : constant String := "target/ada/document-example.txt";
   begin
      Same_Block
        ("```ada checked-example", Read ("ada/examples/beam_example.adb"));
      Create (Output, Out_File, Path);
      Set_Output (Output);
      begin
         Beam_Example;
      exception
         when others =>
            Set_Output (Standard_Output);
            Close (Output);
            raise;
      end;
      Set_Output (Standard_Output);
      Close (Output);
      Same_Block ("```text checked-output", Read (Path));
   end Example;
   procedure Checks (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Coverage;
      Metadata;
      Example;
   end Checks;
end Document_Tests;
