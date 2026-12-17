with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions;
with AUnit.Test_Cases;
with GNAT.Source_Info;
with Ricemath_Beams; use Ricemath_Beams;
with Ricemath_Beams.Floats;
with Ricemath_Beams.Stiffness;

procedure Stiffness_Tests (Test : in out AUnit.Test_Cases.Test_Case'Class) is
   pragma Unreferenced (Test);

   --  The reference file of the Rust test tests/stiffness.rs.
   Path : constant String := "tests/data/stiffness.tsv";

   procedure Check
     (Ok : Boolean; Where : String := GNAT.Source_Info.Source_Location) is
   begin
      AUnit.Assertions.Assert (Ok, Where);
   end Check;

   --  Field Number (from 1) of Line; fields are separated by Mark.
   function Field
     (Line : String; Number : Positive; Mark : Character) return String
   is
      First : Positive := Line'First;
      Stop  : Natural;
   begin
      for K in 1 .. Number loop
         Stop := Ada.Strings.Fixed.Index (Line, [Mark], First);
         if K = Number then
            return Line (First .. (if Stop = 0 then Line'Last else Stop - 1));
         elsif Stop = 0 then
            return "";
         end if;
         First := Stop + 1;
      end loop;
      return "";
   end Field;

   generic
      type Real is digits <>;
   procedure Checks (Tolerance : Long_Float);
   procedure Checks (Tolerance : Long_Float) is
      package F is new Ricemath_Beams.Floats (Real);
      package K is new Ricemath_Beams.Stiffness (Real);
      use K;

      function Value (Text : String) return Real
      is (F.From_F64 (Long_Float'Value (Text)));

      function Load_Of (Text : String) return T.Load is
         Kind : constant String := Field (Text, 1, ',');
         function V (Number : Positive) return Real
         is (Value (Field (Text, Number, ',')));
      begin
         if Kind = "P" then
            return (T.Point, V (2), V (3));
         elsif Kind = "C" then
            return (T.Couple, V (2), V (3));
         end if;
         return (T.Distributed, V (2), V (3), V (4), V (5));
      end Load_Of;

      --  Replays all positions of one case; returns their count.
      function Replay_Case (Line : String) return Natural is
         Name  : constant String := Field (Line, 2, ASCII.HT);
         Codes : constant String := Field (Line, 3, ASCII.HT);
         Text  : constant String := Field (Line, 4, ASCII.HT);
         Count : constant Positive := Codes'Length - 1;
         Nodes : Support_Array (1 .. Count + 1);
         Spans : Span_Array (1 .. Count);
         Scale : array (1 .. 4) of Long_Float := [others => 0.0];
         Seen  : Natural := 0;

         procedure Each_Row (Visit : not null access procedure (Row : String))
         is
            File : Ada.Text_IO.File_Type;
         begin
            Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path, "shared=no");
            while not Ada.Text_IO.End_Of_File (File) loop
               declare
                  Row : constant String := Ada.Text_IO.Get_Line (File);
               begin
                  if Field (Row, 1, ASCII.HT) = "V"
                    and then Field (Row, 2, ASCII.HT) = Name
                  then
                     Visit (Row);
                  end if;
               end;
            end loop;
            Ada.Text_IO.Close (File);
         end Each_Row;

         function Want (Row : String; J : Positive) return Long_Float
         is (Long_Float'Value (Field (Row, 4 + J, ASCII.HT)));

         procedure Measure (Row : String) is
         begin
            for J in Scale'Range loop
               Scale (J) := Long_Float'Max (Scale (J), abs Want (Row, J));
            end loop;
         end Measure;

         procedure Compare (Row : String) is
            R : constant S.Response_Result :=
              Stiffness_At
                (Spans,
                 Nodes,
                 Natural'Value (Field (Row, 3, ASCII.HT)),
                 Value (Field (Row, 4, ASCII.HT)));
         begin
            Check (R.Success);
            declare
               Got : constant array (1 .. 4) of Real :=
                 [R.Value.Shear,
                  R.Value.Moment,
                  R.Value.Slope,
                  R.Value.Deflection];
            begin
               for J in Got'Range loop
                  AUnit.Assertions.Assert
                    (abs (F.To_F64 (Got (J)) - Want (Row, J))
                     <= Tolerance * Scale (J),
                     Name & " item" & J'Image & " at " & Row);
               end loop;
            end;
            Seen := Seen + 1;
         end Compare;
      begin
         for Q in Nodes'Range loop
            Nodes (Q) :=
              (case Codes (Codes'First + Q - 1) is
                 when 'F'    => Free,
                 when 'P'    => Pinned,
                 when others => Fixed);
         end loop;
         for Q in Spans'Range loop
            declare
               Part  : constant String := Field (Text, Q, ';');
               Loads : constant String := Field (Part, 4, ':');
               Total : constant Positive :=
                 Ada.Strings.Fixed.Count (Loads, "|") + 1;
               type Draft is access Load_Array;
               List  : constant Draft := new Load_Array (1 .. Total);
            begin
               for J in List'Range loop
                  List (J) := Load_Of (Field (Loads, J, '|'));
               end loop;
               Spans (Q) :=
                 (Value (Field (Part, 1, ':')),
                  Value (Field (Part, 2, ':')),
                  Value (Field (Part, 3, ':')),
                  new Load_Array'(List.all));
            end;
         end loop;
         Each_Row (Measure'Access);
         Each_Row (Compare'Access);
         return Seen;
      end Replay_Case;

      --  Given the mpmath values that Rust replays, when each case is solved,
      --  then all values agree within the Rust tolerance.
      procedure Reference is
         File          : Ada.Text_IO.File_Type;
         Cases, Values : Natural := 0;
      begin
         Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path, "shared=no");
         while not Ada.Text_IO.End_Of_File (File) loop
            declare
               Line : constant String := Ada.Text_IO.Get_Line (File);
            begin
               if Field (Line, 1, ASCII.HT) = "C" then
                  Values := Values + Replay_Case (Line);
                  Cases := Cases + 1;
               end if;
            end;
         end loop;
         Ada.Text_IO.Close (File);
         Check (Cases = 6 and then Values = 75);
      end Reference;

      Far  : aliased constant Load_Array := [(T.Point, 5.0, 1.0)];
      Huge : aliased constant Load_Array :=
        [(T.Distributed, 0.0, 4.0, F.Max_Value, F.Max_Value)];

      --  Given one bad input, when solved, then the error names it, in the
      --  order of the Rust checks.
      procedure Errors is
         Good : constant Span := (4.0, 1.0, 1.0, null);
         None : constant Span_Array (1 .. 0) := [others => Good];
         Pins : constant Support_Array := [Pinned, Pinned];

         function Names (E : Error; Name : String) return Boolean
         is (E.Kind = Invalid_Input and then E.Name.all = Name);

         procedure Bad
           (Spans : Span_Array; Nodes : Support_Array; Name : String)
         is
            R : constant Solve_Result := Stiffness_Solve (Spans, Nodes);
         begin
            Check (not R.Success and then Names (R.Fault, Name));
         end Bad;
      begin
         Bad (None, [Fixed], "spans");
         Bad ([(0.0, 1.0, 1.0, null)], [Fixed, Free], "spans");
         Bad ([(4.0, -1.0, 1.0, null)], [Fixed, Free], "spans");
         Bad ([(4.0, 1.0, 0.0, null)], [Fixed, Free], "spans");
         Bad ([(4.0, 1.0, 1.0, Far'Access)], [Fixed, Free], "spans");
         Bad ([Good], [Free, Free], "supports");
         Bad ([Good], [Pinned, Free], "supports");
         declare
            R : constant Solve_Result := Stiffness_Solve ([Good], [Fixed]);
         begin
            Check
              (not R.Success
               and then R.Fault.Kind = Length_Mismatch
               and then R.Fault.Expected = 2
               and then R.Fault.Found = 1);
         end;
         declare
            A : constant S.Response_Result :=
              Stiffness_At ([Good], Pins, 1, 0.0);
            B : constant S.Response_Result :=
              Stiffness_At ([Good], Pins, 0, 4.5);
            C : constant Solve_Result :=
              Stiffness_Solve ([(4.0, 1.0, 1.0, Huge'Access)], [Fixed, Free]);
         begin
            Check (not A.Success and then Names (A.Fault, "span"));
            Check (not B.Success and then Names (B.Fault, "x"));
            Check (not C.Success and then C.Fault.Kind = No_Value);
         end;
      end Errors;
   begin
      Reference;
      Errors;
   end Checks;

   procedure Single is new Checks (Float);
   procedure Double is new Checks (Long_Float);
begin
   Single (2.0E-4);
   Double (1.0E-12);
end Stiffness_Tests;
