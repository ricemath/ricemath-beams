with Ada.Containers.Vectors;
with Ada.Strings.Unbounded;

--  Test support for the generated Rust and Go fixture tables.

package Fixture_Replay is
   pragma SPARK_Mode (Off); --  Test I/O and float arithmetic are not in SPARK.

   package Text renames Ada.Strings.Unbounded;
   function Image (Value : Text.Unbounded_String) return String
   renames Text.To_String;
   package Values is new Ada.Containers.Vectors (Positive, Long_Float);

   type Row is record
      Function_Name, What, Error_Tag : Text.Unbounded_String;
      Case_Number                    : Natural;
      Ctor, Call, Oracle, Scale      : Values.Vector;
      K                              : Long_Float;
      Line                           : Positive;
   end record;
   package Rows is new Ada.Containers.Vectors (Positive, Row);
   Fixture_Error : exception;

   function Numbers
     (Field : String; Separator : Character := ',') return Values.Vector;
   function Parse (Line : String; Number : Positive) return Row;
   function Read (Path : String) return Rows.Vector;
   function Matches (Y, Oracle, Scale, K, Epsilon : Long_Float) return Boolean;

   type Outcome is record
      Value     : Values.Vector;
      Error_Tag : Text.Unbounded_String;
   end record;
   type Report is record
      Count, Errors : Natural := 0;
      Worst         : Long_Float := 0.0;
   end record;
   --  Callbacks convert arguments to the precision of the function under test.
   generic
      with function Evaluate (Ctor, Call : Values.Vector) return Outcome;
   function Replay
     (Data : Rows.Vector; Function_Name, What : String; Epsilon : Long_Float)
      return Report;
end Fixture_Replay;
