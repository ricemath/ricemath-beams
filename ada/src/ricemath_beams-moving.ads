generic
   type Real is digits <>;
package Ricemath_Beams.Moving is
   pragma SPARK_Mode (Off); --  IEEE float arithmetic is not in SPARK.
   type Real_Array is array (Natural range <>) of Real;
   package Model is new Types (Real);
   type Moving_Result (Success : Boolean := False) is record
      case Success is
         when True =>
            Value : Model.Moving_Moment;

         when False =>
            Fault : Error;
      end case;
   end record;
   --  Maximize sum(P*unit_moment) with each axle at Section; ignore off-span axles.
   --  Units: force*length, length, length. Ties keep the smaller front.
   --  Invalid_Input: span, section, axles, spacings, in order.
   --  Length_Mismatch: spacing count. No_Value: nonfinite output.
   function Moving_Max_Moment_At
     (Span, Section : Real; Axles, Spacings : Real_Array) return Moving_Result;
   --  Maximize sum(P*unit_moment), front=(Span+offset+centroid)/2, clamped
   --  to each consecutive group's feasible interval. Units as above.
   --  Ties keep the smaller front; a zero train returns three zeros.
   --  Invalid_Input: span, axles, spacings; Length_Mismatch: spacing count;
   --  No_Value: nonfinite output. Checks follow argument order.
   function Moving_Max_Moment
     (Span : Real; Axles, Spacings : Real_Array) return Moving_Result;
end Ricemath_Beams.Moving;
