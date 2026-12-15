package body Ricemath_Beams.Influence is
   N_Span     : aliased constant String := "span";
   N_Section  : aliased constant String := "section";
   N_Load     : aliased constant String := "load_x";
   N_E        : aliased constant String := "e";
   N_I        : aliased constant String := "i";
   R_Positive : aliased constant String := "must be finite and greater than 0";
   R_Position : aliased constant String :=
     "must be finite and inside the beam";
   R_Result   : aliased constant String :=
     "a result is not finite in the type";
   C2         : constant Long_Float := 2.0;
   C3         : constant Long_Float := 3.0;
   C6         : constant Long_Float := 6.0;
   function Checked (V : Real) return Result
   is (if F.Is_Finite (V)
       then (True, V)
       else (False, No_Value_Error (R_Result'Access)));
   function Inputs
     (Span, Section, Load_X : Real; E, I : Real := 1.0) return Result is
   begin
      if not F.Is_Finite (Span) or else Span <= 0.0 then
         return (False, Invalid (N_Span'Access, R_Positive'Access));
      elsif not F.Is_Finite (Section)
        or else Section < 0.0
        or else Section > Span
      then
         return (False, Invalid (N_Section'Access, R_Position'Access));
      elsif not F.Is_Finite (Load_X) or else Load_X < 0.0 or else Load_X > Span
      then
         return (False, Invalid (N_Load'Access, R_Position'Access));
      elsif not F.Is_Finite (E) or else E <= 0.0 then
         return (False, Invalid (N_E'Access, R_Positive'Access));
      elsif not F.Is_Finite (I) or else I <= 0.0 then
         return (False, Invalid (N_I'Access, R_Positive'Access));
      end if;
      return (True, 0.0);
   end Inputs;
   function Influence_Reaction_A (Span, Load_X : Real) return Result is
      Check : constant Result := Inputs (Span, 0.0, Load_X);
   begin
      if not Check.Success then
         return Check;
      end if;
      return Checked ((Span - Load_X) / Span);
   end Influence_Reaction_A;
   function Influence_Reaction_B (Span, Load_X : Real) return Result is
      Check : constant Result := Inputs (Span, 0.0, Load_X);
   begin
      if not Check.Success then
         return Check;
      end if;
      return Checked (Load_X / Span);
   end Influence_Reaction_B;
   function Influence_Shear (Span, Section, Load_X : Real) return Result is
      Check : constant Result := Inputs (Span, Section, Load_X);
   begin
      if not Check.Success then
         return Check;
      end if;
      return
        Checked
          (if Load_X <= Section
           then -(Load_X / Span)
           else (Span - Load_X) / Span);
   end Influence_Shear;
   function Influence_Moment (Span, Section, Load_X : Real) return Result is
      Check : constant Result := Inputs (Span, Section, Load_X);
   begin
      if not Check.Success then
         return Check;
      end if;
      return
        Checked
          (if Load_X <= Section
           then Load_X * ((Span - Section) / Span)
           else Section * ((Span - Load_X) / Span));
   end Influence_Moment;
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
