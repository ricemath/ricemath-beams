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
   --  Results: moment (force*length), section and front (length).
   --  Errors: Invalid_Input in argument order; Length_Mismatch for spacing count;
   --  No_Value for nonfinite output. Equal moments keep the smaller front.
   --  Maximize sum(P*unit_moment) with each axle at Section, ignoring off-span axles.
   function Moving_Max_Moment_At
     (Span, Section : Real; Axles, Spacings : Real_Array) return Moving_Result;
   --  Maximize sum(P*unit_moment), front=(Span+offset+centroid)/2, clamped
   --  to each group's feasible interval. A zero train returns three zeros.
   --  Units and errors are as above; span is checked before axles and spacings.
   function Moving_Max_Moment
     (Span : Real; Axles, Spacings : Real_Array) return Moving_Result;
end Ricemath_Beams.Moving;
