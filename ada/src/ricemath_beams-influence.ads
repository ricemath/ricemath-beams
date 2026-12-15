with Ricemath_Beams.Floats;

generic
   type Real is digits <>;
package Ricemath_Beams.Influence is
   pragma SPARK_Mode (Off); --  IEEE float arithmetic is not in SPARK.
   --  Consistent units; invalid arguments are checked in signature order.
   --  Span, e, i: finite and positive; positions: finite, in 0..span.
   --  Errors: Invalid_Input for these checks; No_Value for nonfinite output.
   type Result (Success : Boolean := False) is record
      case Success is
         when True =>
            Value : Real;

         when False =>
            Fault : Error;
      end case;
   end record;
   --  (span-load_x)/span; upward force/force. Errors: span, load_x; No_Value.
   function Influence_Reaction_A (Span, Load_X : Real) return Result;
   --  load_x/span; upward force/force. Errors: span, load_x; No_Value.
   function Influence_Reaction_B (Span, Load_X : Real) return Result;
   --  -load_x/span at and after the force; else (span-load_x)/span.
   --  Units: force/force. Errors in order: span, section, load_x; No_Value.
   function Influence_Shear (Span, Section, Load_X : Real) return Result;
   --  load_x*((span-section)/span) before section; else section*((span-load_x)/span).
   --  Units: moment/force (length). Errors: span, section, load_x; No_Value.
   function Influence_Moment (Span, Section, Load_X : Real) return Result;
   --  Deflection: ((span/e)*(span/i)*span)*(-u*xi*(d*(v+xi)+2*u*v)/6).
   --  Before load_x: u=(span-load_x)/span, v=load_x/span, xi=section/span,
   --  d=(load_x-section)/span; after: swap u/v, reflect xi/d to the right.
   --  Units: upward length/force. Errors: span, section, load_x, e, i; No_Value.
   function Influence_Deflection
     (Span, Section, Load_X, E, I : Real) return Result;
   --  Slope: ((span/e)*(span/i))*(sign*u*(v*(1+u)-3*xi*xi)/6).
   --  Ratios as above; sign=-1 before load_x, else +1. Units: radians/force.
   --  Errors: span, section, load_x, e, i; No_Value.
   function Influence_Slope (Span, Section, Load_X, E, I : Real) return Result;
private
   package F is new Ricemath_Beams.Floats (Real);
end Ricemath_Beams.Influence;
