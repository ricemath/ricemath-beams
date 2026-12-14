generic
   type Real is digits <>;
package Ricemath_Beams.Influence is
   pragma SPARK_Mode (Off); --  IEEE float arithmetic is not in SPARK.
   type Scalar_Result (Success : Boolean := False) is record
      case Success is
         when True =>
            Value : Real;

         when False =>
            Fault : Error;
      end case;
   end record;
   --  (Span - Load_X) / Span, upward force/force.
   --  Errors: Invalid_Input for span then load_x; No_Value for overflow.
   function Influence_Reaction_A (Span, Load_X : Real) return Scalar_Result;
   --  Load_X / Span, upward force/force. Same errors as reaction A.
   function Influence_Reaction_B (Span, Load_X : Real) return Scalar_Result;
   --  -Load_X/Span at or after the force; (Span-Load_X)/Span before it.
   --  Units: force/force. Errors: span, section, load_x; then No_Value.
   function Influence_Shear
     (Span, Section, Load_X : Real) return Scalar_Result;
   --  Load_X*((Span-Section)/Span) on the left, with positions swapped on the right.
   --  Units: sagging moment/force (length). Errors: span, section, load_x; No_Value.
   function Influence_Moment
     (Span, Section, Load_X : Real) return Scalar_Result;
   --  ((Span/E)*(Span/I)*Span)*(-A*X*(D*(B+X)+2*A*B)/6).
   --  A,B,X,D are ratios from the nearer end, as in src/influence.rs.
   --  Units: upward length/force. Invalid_Input: span, section, load_x, e, i in order.
   --  No_Value: nonfinite output.
   function Influence_Deflection
     (Span, Section, Load_X, E, I : Real) return Scalar_Result;
   --  ((Span/E)*(Span/I))*(Sign*A*(B*(1+A)-3*X*X)/6).
   --  Sign is -1 before the load, +1 otherwise; ratios as above.
   --  Units: counterclockwise radians/force. Same errors as deflection.
   function Influence_Slope
     (Span, Section, Load_X, E, I : Real) return Scalar_Result;
end Ricemath_Beams.Influence;
