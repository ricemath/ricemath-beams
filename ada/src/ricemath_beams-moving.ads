with Ricemath_Beams.Floats;

generic
   type Real is digits <>;
package Ricemath_Beams.Moving is
   pragma SPARK_Mode (Off); --  IEEE float arithmetic is not in SPARK.
   package T is new Types (Real);
   type Real_Array is array (Integer range <>) of Real;
   type Result (Success : Boolean := False) is record
      case Success is
         when True =>
            Value : T.Moving_Moment;

         when False =>
            Fault : Error;
      end case;
   end record;
   --  Max sum(p*unit_moment), with each axle at section. Ignore off-span axles.
   --  Units: force*length, length, length. Ties keep the earlier front.
   --  Errors in order: span, section, axles, spacings (Invalid_Input);
   --  Length_Mismatch for the spacing count; No_Value for nonfinite output.
   function Moving_Max_Moment_At
     (Span, Section : Real; Axles, Spacings : Real_Array) return Result;
   --  Max sum(p*unit_moment), front=(span+offset+cg)/2, clamped per group.
   --  Units: force*length, length, length. Zero trains return all zero fields.
   --  Ties keep the earlier front, then the first section at that front.
   --  Errors in order: span, axles, spacings (Invalid_Input);
   --  Length_Mismatch for the spacing count; No_Value for nonfinite output.
   function Moving_Max_Moment
     (Span : Real; Axles, Spacings : Real_Array) return Result;
private
   package F is new Ricemath_Beams.Floats (Real);
end Ricemath_Beams.Moving;
