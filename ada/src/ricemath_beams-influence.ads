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
   --  Units: force/force for reactions and shear; moment/force for moment.
   --  Errors: Invalid_Input in argument order; No_Value for nonfinite output.
   --  (Span - Load_X) / Span, upward reaction.
   function Influence_Reaction_A (Span, Load_X : Real) return Scalar_Result;
   --  Load_X / Span, upward reaction; same units and errors as reaction A.
   function Influence_Reaction_B (Span, Load_X : Real) return Scalar_Result;
   --  -Load_X/Span if Load_X <= Section; otherwise (Span-Load_X)/Span.
   function Influence_Shear
     (Span, Section, Load_X : Real) return Scalar_Result;
   --  Load_X*((Span-Section)/Span), swapping positions when Load_X > Section.
   function Influence_Moment
     (Span, Section, Load_X : Real) return Scalar_Result;
   --  ((Span/E)*(Span/I)*Span)*(-A*X*(D*(B+X)+2*A*B)/6), upward length/force.
   --  Ratios A,B,X,D: src/influence.rs. Errors: span, section, load_x, e, i; overflow.
   function Influence_Deflection
     (Span, Section, Load_X, E, I : Real) return Scalar_Result;
   --  ((Span/E)*(Span/I))*(Sign*A*(B*(1+A)-3*X*X)/6), radians/force.
   --  Sign is -1 before the load, +1 otherwise. Same ratios and errors as deflection.
   function Influence_Slope
     (Span, Section, Load_X, E, I : Real) return Scalar_Result;
end Ricemath_Beams.Influence;
