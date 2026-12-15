package body Ricemath_Beams.Influence is
   package N renames Input_Text;
   C2 : constant Long_Float := 2.0;
   C3 : constant Long_Float := 3.0;
   C6 : constant Long_Float := 6.0;
   function Checked (V : Real) return Result
   is (if F.Is_Finite (V)
       then (True, V)
       else (False, No_Value_Error (N.Nonfinite_Result'Access)));
   type Kind is (Reaction_A, Reaction_B, Shear, Moment, Deflection, Slope);
   function Evaluate
     (Op : Kind; L, X, A : Real; E, I : Real := 1.0) return Result
   is
      Args           : constant array (1 .. 5) of Real := [L, X, A, E, I];
      Names          : constant array (1 .. 5) of Text :=
        [N.Span'Access,
         N.Section'Access,
         N.Load_X'Access,
         N.E'Access,
         N.I'Access];
      U, V, Xi, D, Y : Real;
   begin
      for J in Args'Range loop
         if not F.Is_Finite (Args (J))
           or else (if J in 2 .. 3
                    then Args (J) < 0.0 or Args (J) > L
                    else Args (J) <= 0.0)
         then
            return
              (False,
               Invalid
                 (Names (J),
                  (if J in 2 .. 3
                   then N.Position'Access
                   else N.Positive_Value'Access)));
         end if;
      end loop;
      case Op is
         when Reaction_A         =>
            return Checked ((L - A) / L);

         when Reaction_B         =>
            return Checked (A / L);

         when Shear              =>
            return Checked (if A <= X then -(A / L) else (L - A) / L);

         when Moment             =>
            return
              Checked
                (if A <= X then A * ((L - X) / L) else X * ((L - A) / L));

         when Deflection | Slope =>
            U := (if X < A then (L - A) / L else A / L);
            V := (if X < A then A / L else (L - A) / L);
            Xi := (if X < A then X / L else (L - X) / L);
            D := (if X < A then (A - X) / L else (X - A) / L);
            if Op = Deflection then
               Y := -U * Xi * (D * (V + Xi) + Real (C2) * U * V) / Real (C6);
               return Checked (((L / E) * (L / I) * L) * Y);
            end if;
            Y := U * (V * (1.0 + U) - Real (C3) * Xi * Xi) / Real (C6);
            return
              Checked
                (((L / E) * (L / I)) * ((if X < A then -1.0 else 1.0) * Y));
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
   function Influence_Deflection
     (Span, Section, Load_X, E, I : Real) return Result
   is (Evaluate (Deflection, Span, Section, Load_X, E, I));
   function Influence_Slope (Span, Section, Load_X, E, I : Real) return Result
   is (Evaluate (Slope, Span, Section, Load_X, E, I));
end Ricemath_Beams.Influence;
