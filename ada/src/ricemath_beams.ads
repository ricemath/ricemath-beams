--  Closed-form beam formulas: a port of the Rust crate ricemath-beams.

package Ricemath_Beams is
   --  The access type holds string literals; this unit is not SPARK.
   pragma SPARK_Mode (Off);

   Version : constant String := "0.1.1";

   type Error_Kind is (Invalid_Input, Length_Mismatch, No_Value);

   type Text is access constant String;

   --  An error is a value, not an exception. It has one record per Rust variant.
   type Error (Kind : Error_Kind := Invalid_Input) is record
      case Kind is
         when Invalid_Input =>
            Name   : Text;
            Reason : Text;

         when Length_Mismatch =>
            Slice_Name : Text;
            Expected   : Natural;
            Found      : Natural;

         when No_Value =>
            No_Value_Reason : Text;
      end case;
   end record;

   function Invalid (Name, Reason : Text) return Error;
   function Mismatch (Name : Text; Expected, Found : Natural) return Error;
   function No_Value_Error (Reason : Text) return Error;

   --  The text of the Rust Display of the error.
   function Error_Text (E : Error) return String;
end Ricemath_Beams;
