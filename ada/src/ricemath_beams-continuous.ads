with Ricemath_Beams.Search;

generic
   type Real is digits <>;
package Ricemath_Beams.Continuous is
   pragma SPARK_Mode (Off); --  IEEE float arithmetic is not in SPARK.
   package S is new Ricemath_Beams.Search (Real);
   package T renames S.T;
   type Span_Array is array (Positive range <>) of T.Span_Load;
   type Ends_Array is array (Positive range <>) of T.Span_Ends;
   type Extremes_Array is array (Positive range <>) of T.Extremes;
   type Ends_Result (Success : Boolean := False; Count : Natural := 0) is record
      case Success is
         when True =>
            Value : Ends_Array (1 .. Count);

         when False =>
            Fault : Error;
      end case;
   end record;
   type Extremes_Result
     (Success : Boolean := False; Count : Natural := 0) is
   record
      case Success is
         when True =>
            Value : Extremes_Array (1 .. Count);

         when False =>
            Fault : Error;
      end case;
   end record;
   type Reactions_Result (Success : Boolean := False) is record
      case Success is
         when True =>
            Value : T.Reactions;

         when False =>
            Fault : Error;
      end case;
   end record;

   --  Clapeyron: M[q-1] L[q-1] + 2 M[q] (L[q-1] + L[q]) + M[q+1] L[q]
   --  = -(tl[q-1] + tr[q]); Thomas algorithm; outer moments are zero.
   --  Units: Length, A length; W force/length; P force; results force*length
   --  and force. Errors: Invalid_Input "spans" (no span, Length not above 0,
   --  W or P not finite, A outside its span); No_Value (nonfinite result).
   --  Prefer Long_Float: the solver forms Length**3.
   function Continuous_Span_Ends (Spans : Span_Array) return Ends_Result;

   --  Sum of the uniform, point and end-moment simple-span responses, with
   --  EI*y'' = M. Span is zero-based; X is local to the span. Units: E
   --  force/area, I length**4. Errors, in order: "spans", "span", "x", "e",
   --  "i" (Invalid_Input); No_Value (nonfinite result).
   function Continuous_At
     (Spans : Span_Array; Span : Natural; X, E, I : Real)
      return S.Response_Result;

   --  Largest absolute moment and deflection of each span, by
   --  Search_Extremes on the sum of the simple-span responses. X is local to
   --  its span. Errors, in order: "spans", "e", "i" (Invalid_Input); No_Value.
   function Continuous_Extremes
     (Spans : Span_Array; E, I : Real) return Extremes_Result;

   --  Support reactions of one span: the sum of the uniform, point and
   --  end-moment parts. Units: force and force*length. Errors: No_Value.
   function Span_Reactions
     (Span : T.Span_Load; Moment_Left, Moment_Right : Real)
      return Reactions_Result;
end Ricemath_Beams.Continuous;
