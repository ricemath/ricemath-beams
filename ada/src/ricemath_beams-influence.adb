with Ricemath_Beams.Floats;

package body Ricemath_Beams.Influence is
   package F is new Ricemath_Beams.Floats (Real);
   Span_Name       : aliased constant String := "span";
   Section_Name    : aliased constant String := "section";
   Load_Name       : aliased constant String := "load_x";
   E_Name          : aliased constant String := "e";
   I_Name          : aliased constant String := "i";
   Positive_Reason : aliased constant String :=
     "must be finite and greater than 0";
   Position_Reason : aliased constant String :=
     "must be finite and inside the beam";
   Result_Reason   : aliased constant String :=
     "a result is not finite in the type";
   function Value (X : Real) return Scalar_Result is
   begin
      if F.Is_Finite (X) then
         return (True, X);
      end if;
      return (False, No_Value_Error (Result_Reason'Unrestricted_Access));
   end Value;
   function Check (Span, Section, Load_X, E, I : Real) return Scalar_Result is
      function Positive (X : Real) return Boolean
      is (F.Is_Finite (X) and then X > 0.0);
      function Position (X : Real) return Boolean
      is (F.Is_Finite (X) and then X >= 0.0 and then X <= Span);
   begin
      if not Positive (Span) then
         return
           (False,
            Invalid
              (Span_Name'Unrestricted_Access,
               Positive_Reason'Unrestricted_Access));
      elsif not Position (Section) then
         return
           (False,
            Invalid
              (Section_Name'Unrestricted_Access,
               Position_Reason'Unrestricted_Access));
      elsif not Position (Load_X) then
         return
           (False,
            Invalid
              (Load_Name'Unrestricted_Access,
               Position_Reason'Unrestricted_Access));
      elsif not Positive (E) then
         return
           (False,
            Invalid
              (E_Name'Unrestricted_Access,
               Positive_Reason'Unrestricted_Access));
      elsif not Positive (I) then
         return
           (False,
            Invalid
              (I_Name'Unrestricted_Access,
               Positive_Reason'Unrestricted_Access));
      end if;
      return (True, 0.0);
   end Check;
   function Influence_Reaction_A (Span, Load_X : Real) return Scalar_Result is
      C : constant Scalar_Result := Check (Span, 0.0, Load_X, 1.0, 1.0);
   begin
      if not C.Success then
         return C;
      end if;
      return Value ((Span - Load_X) / Span);
   end Influence_Reaction_A;
   function Influence_Reaction_B (Span, Load_X : Real) return Scalar_Result is
      C : constant Scalar_Result := Check (Span, 0.0, Load_X, 1.0, 1.0);
   begin
      if not C.Success then
         return C;
      end if;
      return Value (Load_X / Span);
   end Influence_Reaction_B;
   function Influence_Shear (Span, Section, Load_X : Real) return Scalar_Result
   is
      C : constant Scalar_Result := Check (Span, Section, Load_X, 1.0, 1.0);
   begin
      if not C.Success then
         return C;
      end if;
      return
        Value
          (if Load_X <= Section
           then -(Load_X / Span)
           else (Span - Load_X) / Span);
   end Influence_Shear;
   function Influence_Moment
     (Span, Section, Load_X : Real) return Scalar_Result
   is
      C : constant Scalar_Result := Check (Span, Section, Load_X, 1.0, 1.0);
   begin
      if not C.Success then
         return C;
      end if;
      return
        Value
          (if Load_X <= Section
           then Load_X * ((Span - Section) / Span)
           else Section * ((Span - Load_X) / Span));
   end Influence_Moment;
   procedure Ratios (L, X, A : Real; Alpha, Beta, Xi, Distance : out Real) is
   begin
      Alpha := A / L;
      Beta := (L - A) / L;
      if X < A then
         Alpha := (L - A) / L;
         Beta := A / L;
         Xi := X / L;
         Distance := (A - X) / L;
      else
         Xi := (L - X) / L;
         Distance := (X - A) / L;
      end if;
   end Ratios;
   function Influence_Deflection
     (Span, Section, Load_X, E, I : Real) return Scalar_Result
   is
      C                 : constant Scalar_Result :=
        Check (Span, Section, Load_X, E, I);
      A, B, X, D, Shape : Real;
   begin
      if not C.Success then
         return C;
      end if;
      Ratios (Span, Section, Load_X, A, B, X, D);
      Shape :=
        -A
        * X
        * (D * (B + X) + Real (Long_Float'(2.0)) * A * B)
        / Real (Long_Float'(6.0));
      return Value (((Span / E) * (Span / I) * Span) * Shape);
   end Influence_Deflection;
   function Influence_Slope
     (Span, Section, Load_X, E, I : Real) return Scalar_Result
   is
      C                 : constant Scalar_Result :=
        Check (Span, Section, Load_X, E, I);
      A, B, X, D, Shape : Real;
      Sign              : constant Real :=
        (if Section < Load_X then -1.0 else 1.0);
   begin
      if not C.Success then
         return C;
      end if;
      Ratios (Span, Section, Load_X, A, B, X, D);
      Shape :=
        A
        * (B * (1.0 + A) - Real (Long_Float'(3.0)) * X * X)
        / Real (Long_Float'(6.0));
      return Value (((Span / E) * (Span / I)) * (Sign * Shape));
   end Influence_Slope;
end Ricemath_Beams.Influence;
