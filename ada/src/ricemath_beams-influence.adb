package body Ricemath_Beams.Influence is
   package N renames Input_Text;
   C2 : constant Long_Float := 2.0;
   C3 : constant Long_Float := 3.0;
   C6 : constant Long_Float := 6.0;
   function Checked (V : Real) return Result
   is (if F.Is_Finite (V)
       then (True, V)
       else (False, No_Value_Error (N.Nonfinite_Result'Access)));
   function Inputs
     (Span, Section, Load_X : Real; E, I : Real := 1.0) return Result is
   begin
      if not F.Is_Finite (Span) or else Span <= 0.0 then
         return (False, Invalid (N.Span'Access, N.Positive_Value'Access));
      elsif not F.Is_Finite (Section)
        or else Section < 0.0
        or else Section > Span
      then
         return (False, Invalid (N.Section'Access, N.Position'Access));
      elsif not F.Is_Finite (Load_X) or else Load_X < 0.0 or else Load_X > Span
      then
         return (False, Invalid (N.Load_X'Access, N.Position'Access));
      elsif not F.Is_Finite (E) or else E <= 0.0 then
         return (False, Invalid (N.E'Access, N.Positive_Value'Access));
      elsif not F.Is_Finite (I) or else I <= 0.0 then
         return (False, Invalid (N.I'Access, N.Positive_Value'Access));
      end if;
      return (True, 0.0);
   end Inputs;
   type Kind is (Reaction_A, Reaction_B, Shear, Moment);
   function Evaluate (Op : Kind; L, X, A : Real) return Result is
      Check : constant Result := Inputs (L, X, A);
   begin
      if not Check.Success then
         return Check;
      end if;
      case Op is
         when Reaction_A =>
            return Checked ((L - A) / L);

         when Reaction_B =>
            return Checked (A / L);

         when Shear      =>
            return Checked (if A <= X then -(A / L) else (L - A) / L);

         when Moment     =>
            return
              Checked
                (if A <= X then A * ((L - X) / L) else X * ((L - A) / L));
      end case;
   end Evaluate;
   function Influence_Reaction_A (Span, Load_X : Real) return Result
   is (Evaluate (Reaction_A, Span, 0.0, Load_X));
   function Influence_Reaction_B (Span, Load_X : Real) return Result
   is (Evaluate (Reaction_B, Span, 0.0, Load_X));
   function Influence_Shear (Span, Section, Load_X : Real) return Result
   is (Evaluate (Shear, Span, Section, Load_X));
   function Influence_Moment (Span, Section, Load_X : Real) return Result
   is (Evaluate (Moment, Span, Section, Load_X));
   procedure Ratios
     (Span, Section, Load_X : Real; Alpha, Beta, Xi, D : out Real) is
   begin
      if Section < Load_X then
         Alpha := (Span - Load_X) / Span;
         Beta := Load_X / Span;
         Xi := Section / Span;
         D := (Load_X - Section) / Span;
      else
         Alpha := Load_X / Span;
         Beta := (Span - Load_X) / Span;
         Xi := (Span - Section) / Span;
         D := (Section - Load_X) / Span;
      end if;
   end Ratios;
   function Influence_Deflection
     (Span, Section, Load_X, E, I : Real) return Result
   is
      Check                     : constant Result :=
        Inputs (Span, Section, Load_X, E, I);
      Alpha, Beta, Xi, D, Shape : Real;
   begin
      if not Check.Success then
         return Check;
      end if;
      Ratios (Span, Section, Load_X, Alpha, Beta, Xi, D);
      Shape :=
        -Alpha * Xi * (D * (Beta + Xi) + Real (C2) * Alpha * Beta) / Real (C6);
      return Checked (((Span / E) * (Span / I) * Span) * Shape);
   end Influence_Deflection;
   function Influence_Slope (Span, Section, Load_X, E, I : Real) return Result
   is
      Check                     : constant Result :=
        Inputs (Span, Section, Load_X, E, I);
      Alpha, Beta, Xi, D, Shape : Real;
      Sign                      : constant Real :=
        (if Section < Load_X then -1.0 else 1.0);
   begin
      if not Check.Success then
         return Check;
      end if;
      Ratios (Span, Section, Load_X, Alpha, Beta, Xi, D);
      Shape :=
        Alpha * (Beta * (1.0 + Alpha) - Real (C3) * Xi * Xi) / Real (C6);
      return Checked (((Span / E) * (Span / I)) * (Sign * Shape));
   end Influence_Slope;
end Ricemath_Beams.Influence;
