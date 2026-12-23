with Interfaces;
with Interfaces.C.Strings;
with System;

package body Ricemath_Beams.Influence is
   package N renames Input_Text;
   C2               : constant Long_Float := 2.0;
   C3               : constant Long_Float := 3.0;
   C6               : constant Long_Float := 6.0;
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
   --  BEGIN GENERATED UNCERTAINTY
   Std_Text         : aliased constant String := "std_dev";
   Corr_Text        : aliased constant String := "corr";
   Bad_Uncertainty  : aliased constant String := "invalid uncertainty";
   Unavailable_Text : aliased constant String :=
     "uncertain output unavailable";
   type Jet is record
      V : Real;
      G : Gradient_Vector;
   end record;
   function "+" (A, B : Jet) return Jet is
      R : Jet := (A.V + B.V, [others => 0.0]);
   begin
      for J in R.G'Range loop
         R.G (J) := A.G (J) + B.G (J);
      end loop;
      return R;
   end "+";
   function "-" (A, B : Jet) return Jet is
      R : Jet := (A.V - B.V, [others => 0.0]);
   begin
      for J in R.G'Range loop
         R.G (J) := A.G (J) - B.G (J);
      end loop;
      return R;
   end "-";
   function "*" (A, B : Jet) return Jet is
      R : Jet := (A.V * B.V, [others => 0.0]);
   begin
      for J in R.G'Range loop
         R.G (J) := A.G (J) * B.V + A.V * B.G (J);
      end loop;
      return R;
   end "*";
   function "/" (A, B : Jet) return Jet is
      R : Jet := (A.V / B.V, [others => 0.0]);
   begin
      for J in R.G'Range loop
         R.G (J) := (A.G (J) - R.V * B.G (J)) / B.V;
      end loop;
      return R;
   end "/";
   function Native_Gradient
     (Op : Kind; Args : Gradient_Vector) return Gradient_Vector
   is
      type Jet_Array is array (Positive range 1 .. 5) of Jet;
      Inputs                        : Jet_Array;
      L, X, A, E, I, U, V, Xi, D, Y : Jet;
      One                           : constant Jet := (1.0, [others => 0.0]);
      Two                           : constant Jet := (2.0, [others => 0.0]);
      Three                         : constant Jet := (3.0, [others => 0.0]);
      Six                           : constant Jet := (6.0, [others => 0.0]);
      Zero                          : constant Jet := (0.0, [others => 0.0]);
   begin
      for J in Inputs'Range loop
         Inputs (J) := (Args (J), [others => 0.0]);
         Inputs (J).G (J) := 1.0;
      end loop;
      L := Inputs (1);
      if Op in Reaction_A | Reaction_B then
         A := Inputs (2);
         Y := (if Op = Reaction_A then (L - A) / L else A / L);
         return Y.G;
      end if;
      X := Inputs (2);
      A := Inputs (3);
      E := Inputs (4);
      I := Inputs (5);
      case Op is
         when Shear                   =>
            Y := (if A.V <= X.V then Zero - A / L else (L - A) / L);

         when Moment                  =>
            Y := (if A.V <= X.V then A * ((L - X) / L) else X * ((L - A) / L));

         when Deflection | Slope      =>
            U := (if X.V < A.V then (L - A) / L else A / L);
            V := (if X.V < A.V then A / L else (L - A) / L);
            Xi := (if X.V < A.V then X / L else (L - X) / L);
            D := (if X.V < A.V then (A - X) / L else (X - A) / L);
            if Op = Deflection then
               Y :=
                 ((L / E) * (L / I) * L)
                 * ((Zero - U) * Xi * (D * (V + Xi) + Two * U * V) / Six);
            else
               Y := U * (V * (One + U) - Three * Xi * Xi) / Six;
               Y := ((L / E) * (L / I)) * (if X.V < A.V then Zero - Y else Y);
            end if;

         when Reaction_A | Reaction_B =>
            Y := Zero;
      end case;
      return Y.G;
   end Native_Gradient;

   type Detail is record
      Code, Flags                 : Interfaces.C.int;
      Expected, Found, Index      : Interfaces.Integer_64;
      Expected_Value, Found_Value : Interfaces.C.double;
      Field                       : Interfaces.C.char_array (1 .. 32);
      Reason                      : Interfaces.C.char_array (1 .. 128);
   end record
   with Convention => C;
   type Notes is array (Positive range 1 .. 1) of Interfaces.C.int
   with Convention => C;
   type Values_D is array (Positive range <>) of Interfaces.C.double
   with Convention => C;
   function C_Reaction_A_D
     (V, U, Corr, Ov, Ou, Note, Grad, Fault : System.Address)
      return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_beams_influence_reaction_a_propagate";
   pragma Weak_External (C_Reaction_A_D);
   function C_Reaction_B_D
     (V, U, Corr, Ov, Ou, Note, Grad, Fault : System.Address)
      return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_beams_influence_reaction_b_propagate";
   pragma Weak_External (C_Reaction_B_D);
   function C_Shear_D
     (V, U, Corr, Ov, Ou, Note, Grad, Fault : System.Address)
      return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_beams_influence_shear_propagate";
   pragma Weak_External (C_Shear_D);
   function C_Moment_D
     (V, U, Corr, Ov, Ou, Note, Grad, Fault : System.Address)
      return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_beams_influence_moment_propagate";
   pragma Weak_External (C_Moment_D);
   function C_Deflection_D
     (V, U, Corr, Ov, Ou, Note, Grad, Fault : System.Address)
      return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_beams_influence_deflection_propagate";
   pragma Weak_External (C_Deflection_D);
   function C_Slope_D
     (V, U, Corr, Ov, Ou, Note, Grad, Fault : System.Address)
      return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_beams_influence_slope_propagate";
   pragma Weak_External (C_Slope_D);
   type Values_S is array (Positive range <>) of Interfaces.C.C_float
   with Convention => C;
   function C_Reaction_A_S
     (V, U, Corr, Ov, Ou, Note, Grad, Fault : System.Address)
      return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_beams_influence_reaction_a_f32_propagate";
   pragma Weak_External (C_Reaction_A_S);
   function C_Reaction_B_S
     (V, U, Corr, Ov, Ou, Note, Grad, Fault : System.Address)
      return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_beams_influence_reaction_b_f32_propagate";
   pragma Weak_External (C_Reaction_B_S);
   function C_Shear_S
     (V, U, Corr, Ov, Ou, Note, Grad, Fault : System.Address)
      return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_beams_influence_shear_f32_propagate";
   pragma Weak_External (C_Shear_S);
   function C_Moment_S
     (V, U, Corr, Ov, Ou, Note, Grad, Fault : System.Address)
      return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_beams_influence_moment_f32_propagate";
   pragma Weak_External (C_Moment_S);
   function C_Deflection_S
     (V, U, Corr, Ov, Ou, Note, Grad, Fault : System.Address)
      return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_beams_influence_deflection_f32_propagate";
   pragma Weak_External (C_Deflection_S);
   function C_Slope_S
     (V, U, Corr, Ov, Ou, Note, Grad, Fault : System.Address)
      return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_beams_influence_slope_f32_propagate";
   pragma Weak_External (C_Slope_S);
   function C_Note_Text
     (Note : Interfaces.C.int) return Interfaces.C.Strings.chars_ptr
   with Import, Convention => C, External_Name => "rm_beams_note_text";
   pragma Weak_External (C_Note_Text);
   function Value (Item : Uncertain_Result) return Real is
   begin
      if not Item.Success or else not Item.Nominal.Available then
         raise Unavailable_Error with Image (Item);
      end if;
      return Item.Nominal.Number;
   end Value;
   function Image (Item : Uncertain_Result) return String is
   begin
      if not Item.Success then
         return Error_Text (Item.Fault);
      end if;
      return
        Interfaces.C.Strings.Value (C_Note_Text (Interfaces.C.int (Item.Note)))
        & (if Item.Note = 0 then "" else ": " & Item.Note_Input.all);
   end Image;
   type Measured_Array is array (Positive range <>) of Measured;
   function Propagate
     (Op          : Kind;
      Inputs      : Measured_Array;
      Nominal     : Result;
      Correlation : Correlation_Matrix) return Uncertain_Result
   is
      use type Interfaces.C.int;
      Count     : constant Positive := Inputs'Length;
      Fault     : aliased Detail;
      Note      : aliased Notes;
      Status    : Interfaces.C.int;
      type Name_Array is array (Positive range 1 .. 5) of Text;
      Names     : constant Name_Array :=
        (if Op in Reaction_A | Reaction_B
         then
           [N.Span'Access, N.Load_X'Access, N.E'Access, N.I'Access, N.X'Access]
         else
           [N.Span'Access,
            N.Section'Access,
            N.Load_X'Access,
            N.E'Access,
            N.I'Access]);
      Args      : Gradient_Vector := [others => 1.0];
      Gradient  : Gradient_Vector := [others => 0.0];
      Deviation : Real;
      --  Error text uses static library storage, never a local aliased string.
   begin
      for Input of Inputs loop
         if not F.Is_Finite (Input.Std_Dev) or else Input.Std_Dev < 0.0 then
            return (False, Invalid (Std_Text'Access, Bad_Uncertainty'Access));
         end if;
      end loop;
      if not Nominal.Success then
         return (False, Nominal.Fault);
      end if;
      if Correlation'Length (1) /= 0
        and then (Correlation'Length (1) /= Count
                  or else Correlation'Length (2) /= Count)
      then
         return (False, Invalid (Corr_Text'Access, Bad_Uncertainty'Access));
      end if;
      if Real'Size > 32 then
         declare
            V, U   : aliased Values_D (1 .. Count);
            Corr   : aliased Values_D (1 .. Count * Count);
            Ov, Ou : aliased Values_D (1 .. 1);
            Grad   : aliased Values_D (1 .. Count);
         begin
            for J in 1 .. Count loop
               V (J) := Interfaces.C.double (Inputs (J).Value);
               U (J) := Interfaces.C.double (Inputs (J).Std_Dev);
               Args (J) := Inputs (J).Value;
               for K in 1 .. Count loop
                  Corr ((J - 1) * Count + K) :=
                    (if Correlation'Length (1) = 0
                     then (if J = K then 1.0 else 0.0)
                     else
                       Interfaces.C.double
                         (Correlation
                            (Correlation'First (1) + J - 1,
                             Correlation'First (2) + K - 1)));
               end loop;
            end loop;
            case Op is
               when Reaction_A =>
                  Status :=
                    C_Reaction_A_D
                      (V'Address,
                       U'Address,
                       Corr'Address,
                       Ov'Address,
                       Ou'Address,
                       Note'Address,
                       Grad'Address,
                       Fault'Address);

               when Reaction_B =>
                  Status :=
                    C_Reaction_B_D
                      (V'Address,
                       U'Address,
                       Corr'Address,
                       Ov'Address,
                       Ou'Address,
                       Note'Address,
                       Grad'Address,
                       Fault'Address);

               when Shear      =>
                  Status :=
                    C_Shear_D
                      (V'Address,
                       U'Address,
                       Corr'Address,
                       Ov'Address,
                       Ou'Address,
                       Note'Address,
                       Grad'Address,
                       Fault'Address);

               when Moment     =>
                  Status :=
                    C_Moment_D
                      (V'Address,
                       U'Address,
                       Corr'Address,
                       Ov'Address,
                       Ou'Address,
                       Note'Address,
                       Grad'Address,
                       Fault'Address);

               when Deflection =>
                  Status :=
                    C_Deflection_D
                      (V'Address,
                       U'Address,
                       Corr'Address,
                       Ov'Address,
                       Ou'Address,
                       Note'Address,
                       Grad'Address,
                       Fault'Address);

               when Slope      =>
                  Status :=
                    C_Slope_D
                      (V'Address,
                       U'Address,
                       Corr'Address,
                       Ov'Address,
                       Ou'Address,
                       Note'Address,
                       Grad'Address,
                       Fault'Address);
            end case;
            if Status = 0 then
               Deviation := Real (Ou (1));
               for J in 1 .. Count loop
                  Gradient (J) := Real (Grad (J));
               end loop;
            end if;
         end;
      else
         declare
            V, U   : aliased Values_S (1 .. Count);
            Corr   : aliased Values_S (1 .. Count * Count);
            Ov, Ou : aliased Values_S (1 .. 1);
            Grad   : aliased Values_S (1 .. Count);
         begin
            for J in 1 .. Count loop
               V (J) := Interfaces.C.C_float (Inputs (J).Value);
               U (J) := Interfaces.C.C_float (Inputs (J).Std_Dev);
               Args (J) := Inputs (J).Value;
               for K in 1 .. Count loop
                  Corr ((J - 1) * Count + K) :=
                    (if Correlation'Length (1) = 0
                     then (if J = K then 1.0 else 0.0)
                     else
                       Interfaces.C.C_float
                         (Correlation
                            (Correlation'First (1) + J - 1,
                             Correlation'First (2) + K - 1)));
               end loop;
            end loop;
            case Op is
               when Reaction_A =>
                  Status :=
                    C_Reaction_A_S
                      (V'Address,
                       U'Address,
                       Corr'Address,
                       Ov'Address,
                       Ou'Address,
                       Note'Address,
                       Grad'Address,
                       Fault'Address);

               when Reaction_B =>
                  Status :=
                    C_Reaction_B_S
                      (V'Address,
                       U'Address,
                       Corr'Address,
                       Ov'Address,
                       Ou'Address,
                       Note'Address,
                       Grad'Address,
                       Fault'Address);

               when Shear      =>
                  Status :=
                    C_Shear_S
                      (V'Address,
                       U'Address,
                       Corr'Address,
                       Ov'Address,
                       Ou'Address,
                       Note'Address,
                       Grad'Address,
                       Fault'Address);

               when Moment     =>
                  Status :=
                    C_Moment_S
                      (V'Address,
                       U'Address,
                       Corr'Address,
                       Ov'Address,
                       Ou'Address,
                       Note'Address,
                       Grad'Address,
                       Fault'Address);

               when Deflection =>
                  Status :=
                    C_Deflection_S
                      (V'Address,
                       U'Address,
                       Corr'Address,
                       Ov'Address,
                       Ou'Address,
                       Note'Address,
                       Grad'Address,
                       Fault'Address);

               when Slope      =>
                  Status :=
                    C_Slope_S
                      (V'Address,
                       U'Address,
                       Corr'Address,
                       Ov'Address,
                       Ou'Address,
                       Note'Address,
                       Grad'Address,
                       Fault'Address);
            end case;
            if Status = 0 then
               Deviation := Real (Ou (1));
               for J in 1 .. Count loop
                  Gradient (J) := Real (Grad (J));
               end loop;
            end if;
         end;
      end if;
      if Status /= 0 then
         if Status = 1 then
            return
              (False,
               Invalid
                 ((if Interfaces.C.To_Ada (Fault.Field, Trim_Nul => True)
                     = "std_dev"
                   then Std_Text'Access
                   else Corr_Text'Access),
                  Bad_Uncertainty'Access));
         end if;
         return (False, No_Value_Error (Unavailable_Text'Access));
      end if;
      --  At a seam C compares complete side gradients and rescales the winner.
      --  Else derivatives are evaluated in Ada in the caller's real type.
      if Note (1) = 0 then
         Gradient := Native_Gradient (Op, Args);
      end if;
      return
        (True,
         (Nominal.Value, Note (1) mod 256 /= 2),
         Deviation,
         Gradient,
         Integer (Note (1)),
         Names (if Note (1) = 0 then 1 else Integer (Note (1) / 256)));
   end Propagate;
   function Influence_Reaction_A
     (Span, Load_X : Measured;
      Correlation  : Correlation_Matrix := [1 .. 0 => [1 .. 0 => 0.0]])
      return Uncertain_Result
   is (Propagate
         (Reaction_A,
          [Span, Load_X],
          Influence_Reaction_A (Span.Value, Load_X.Value),
          Correlation));
   function Influence_Reaction_B
     (Span, Load_X : Measured;
      Correlation  : Correlation_Matrix := [1 .. 0 => [1 .. 0 => 0.0]])
      return Uncertain_Result
   is (Propagate
         (Reaction_B,
          [Span, Load_X],
          Influence_Reaction_B (Span.Value, Load_X.Value),
          Correlation));
   function Influence_Shear
     (Span, Section, Load_X : Measured;
      Correlation           : Correlation_Matrix :=
        [1 .. 0 => [1 .. 0 => 0.0]]) return Uncertain_Result
   is (Propagate
         (Shear,
          [Span, Section, Load_X],
          Influence_Shear (Span.Value, Section.Value, Load_X.Value),
          Correlation));
   function Influence_Moment
     (Span, Section, Load_X : Measured;
      Correlation           : Correlation_Matrix :=
        [1 .. 0 => [1 .. 0 => 0.0]]) return Uncertain_Result
   is (Propagate
         (Moment,
          [Span, Section, Load_X],
          Influence_Moment (Span.Value, Section.Value, Load_X.Value),
          Correlation));
   function Influence_Deflection
     (Span, Section, Load_X, E, I : Measured;
      Correlation                 : Correlation_Matrix :=
        [1 .. 0 => [1 .. 0 => 0.0]]) return Uncertain_Result
   is (Propagate
         (Deflection,
          [Span, Section, Load_X, E, I],
          Influence_Deflection
            (Span.Value, Section.Value, Load_X.Value, E.Value, I.Value),
          Correlation));
   function Influence_Slope
     (Span, Section, Load_X, E, I : Measured;
      Correlation                 : Correlation_Matrix :=
        [1 .. 0 => [1 .. 0 => 0.0]]) return Uncertain_Result
   is (Propagate
         (Slope,
          [Span, Section, Load_X, E, I],
          Influence_Slope
            (Span.Value, Section.Value, Load_X.Value, E.Value, I.Value),
          Correlation));
end Ricemath_Beams.Influence;
