with Ricemath_Beams.Floats;

generic
   type Real is digits <>;
package Ricemath_Beams.Influence is
   pragma SPARK_Mode (Off); --  IEEE float arithmetic is not in SPARK.
   --  Span, e and i must be finite and positive. Positions must be finite
   --  and in 0..span. Invalid_Input names the first bad argument.
   --  No_Value means the output is not finite in Real.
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
   --  ((span/e)*(span/i)*span)*(-alpha*xi*(d*(beta+xi)+2*alpha*beta)/6).
   --  Before the force: alpha=(span-load_x)/span, beta=load_x/span,
   --  xi=section/span, d=(load_x-section)/span. After it, swap alpha/beta,
   --  use xi=(span-section)/span and d=(section-load_x)/span.
   --  Units: upward length/force in one consistent unit system.
   --  Errors in order: span, section, load_x, e, i; No_Value for nonfinite output.
   function Influence_Deflection
     (Span, Section, Load_X, E, I : Real) return Result;
   --  ((span/e)*(span/i))*(sign*alpha*(beta*(1+alpha)-3*xi*xi)/6).
   --  Near-end ratios; sign is negative before load_x. Units: radians/force.
   --  Errors in order: span, section, load_x, e, i; No_Value for nonfinite output.
   function Influence_Slope (Span, Section, Load_X, E, I : Real) return Result;
private
   package F is new Ricemath_Beams.Floats (Real);
end Ricemath_Beams.Influence;
