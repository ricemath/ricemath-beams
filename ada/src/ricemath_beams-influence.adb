with Ricemath_Beams.Floats;

package body Ricemath_Beams.Influence is
   package F is new Ricemath_Beams.Floats (Real);
   function Evaluate
     (Op : Positive; L, X, P : Real; E, I : Real := 1.0) return Scalar_Result
   is
      function Positive (V : Real) return Boolean
      is (F.Is_Finite (V) and then V > 0.0);
      function Position (V : Real) return Boolean
      is (F.Is_Finite (V) and then V >= 0.0 and then V <= L);
      A, B, Xi, D, Shape, Y : Real;
   begin
      if not Positive (L) then
         return (False, Invalid (Span_Name'Access, Positive_Reason'Access));
      elsif not Position (X) then
         return (False, Invalid (Section_Name'Access, Position_Reason'Access));
      elsif not Position (P) then
         return (False, Invalid (Load_Name'Access, Position_Reason'Access));
      elsif not Positive (E) then
         return (False, Invalid (E_Name'Access, Positive_Reason'Access));
      elsif not Positive (I) then
         return (False, Invalid (I_Name'Access, Positive_Reason'Access));
      end if;
      case Op is
         when 1      =>
            Y := (L - P) / L;

         when 2      =>
            Y := P / L;

         when 3      =>
            Y := (if P <= X then -(P / L) else (L - P) / L);

         when 4      =>
            Y := (if P <= X then P * ((L - X) / L) else X * ((L - P) / L));

         when others =>
            A := P / L;
            B := (L - P) / L;
            if X < P then
               A := (L - P) / L;
               B := P / L;
               Xi := X / L;
               D := (P - X) / L;
            else
               Xi := (L - X) / L;
               D := (X - P) / L;
            end if;
            if Op = 5 then
               Shape :=
                 -A
                 * Xi
                 * (D * (B + Xi) + Real (Long_Float'(2.0)) * A * B)
                 / Real (Long_Float'(6.0));
               Y := ((L / E) * (L / I) * L) * Shape;
            else
               Shape :=
                 A
                 * (B * (1.0 + A) - Real (Long_Float'(3.0)) * Xi * Xi)
                 / Real (Long_Float'(6.0));
               Y :=
                 ((L / E) * (L / I)) * ((if X < P then -1.0 else 1.0) * Shape);
            end if;
      end case;
      return
        (if F.Is_Finite (Y)
         then (True, Y)
         else (False, No_Value_Error (Result_Reason'Access)));
   end Evaluate;
   function Influence_Reaction_A (Span, Load_X : Real) return Scalar_Result
   is (Evaluate (1, Span, 0.0, Load_X));
   function Influence_Reaction_B (Span, Load_X : Real) return Scalar_Result
   is (Evaluate (2, Span, 0.0, Load_X));
   function Influence_Shear (Span, Section, Load_X : Real) return Scalar_Result
   is (Evaluate (3, Span, Section, Load_X));
   function Influence_Moment
     (Span, Section, Load_X : Real) return Scalar_Result
   is (Evaluate (4, Span, Section, Load_X));
   function Influence_Deflection
     (Span, Section, Load_X, E, I : Real) return Scalar_Result
   is (Evaluate (5, Span, Section, Load_X, E, I));
   function Influence_Slope
     (Span, Section, Load_X, E, I : Real) return Scalar_Result
   is (Evaluate (6, Span, Section, Load_X, E, I));
end Ricemath_Beams.Influence;
