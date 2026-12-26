with Ricemath_Beams.Floats;

package body Ricemath_Beams.Superposition is
   package F is new Ricemath_Beams.Floats (Real);
   package N renames Input_Text;
   use type T.Load_Kind;
   use type T.Supports;

   --  The order of the float operations is that of src/superposition.rs.
   type Sums is array (0 .. 3) of Real;
   type Start_Values is record
      Force, Moment, Slope : Real;
   end record;

   function Position_Ok (A, Length : Real) return Boolean
   is (F.Is_Finite (A) and then A >= 0.0 and then A <= Length);

   function Load_Ok (Item : T.Load; Length : Real) return Boolean
   is (case Item.Kind is
         when T.Point       =>
           Position_Ok (Item.Point_A, Length)
           and then F.Is_Finite (Item.Point_P),
         when T.Couple      =>
           Position_Ok (Item.Couple_A, Length)
           and then F.Is_Finite (Item.Couple_M),
         when T.Distributed =>
           Position_Ok (Item.A1, Length)
           and then Position_Ok (Item.A2, Length)
           and then F.Is_Finite (Item.W1)
           and then F.Is_Finite (Item.W2));

   function Load_Terms (Item : T.Load; X : Real) return Sums is
   begin
      case Item.Kind is
         when T.Point       =>
            if X < Item.Point_A then
               return [others => 0.0];
            end if;
            declare
               P : constant Real := Item.Point_P;
               U : constant Real := X - Item.Point_A;
            begin
               return [P, P * U, P * U * U / 2.0, P * U * U * U / 6.0];
            end;

         when T.Couple      =>
            if X < Item.Couple_A then
               return [others => 0.0];
            end if;
            declare
               M : constant Real := Item.Couple_M;
               U : constant Real := X - Item.Couple_A;
            begin
               return [0.0, -M, -M * U, -M * U * U / 2.0];
            end;

         when T.Distributed =>
            if X < Item.A1 then
               return [others => 0.0];
            end if;
            declare
               W1 : constant Real := Item.W1;
               C  : constant Real := Item.A2 - Item.A1;
               K  : constant Real := (Item.W2 - W1) / C;
               U  : constant Real := (if X <= Item.A2 then X - Item.A1 else C);
               V  : constant Real := W1 * U + K * U * U / 2.0;
               M  : constant Real := W1 * U * U / 2.0 + K * U * U * U / 6.0;
               Tt : constant Real :=
                 W1 * U * U * U / 6.0 + K * U * U * U * U / 24.0;
               D  : constant Real :=
                 W1 * U * U * U * U / 24.0 + K * U * U * U * U * U / 120.0;
               Z  : constant Real := X - Item.A2;
            begin
               if X <= Item.A2 then
                  return [V, M, Tt, D];
               end if;
               return
                 [V,
                  M + V * Z,
                  Tt + M * Z + V * Z * Z / 2.0,
                  D + Tt * Z + M * Z * Z / 2.0 + V * Z * Z * Z / 6.0];
            end;
      end case;
   end Load_Terms;

   function Load_Sums (Loads : Load_Array; X : Real) return Sums is
      Total : Sums := [others => 0.0];
   begin
      for Item of Loads loop
         declare
            Term : constant Sums := Load_Terms (Item, X);
         begin
            for K in Sums'Range loop
               Total (K) := Total (K) + Term (K);
            end loop;
         end;
      end loop;
      return Total;
   end Load_Sums;

   function Start
     (Length : Real; Supports : T.Supports; Loads : Load_Array)
      return Start_Values
   is
      L     : constant Real := Length;
      Total : constant Sums := Load_Sums (Loads, L);
      Lv    : constant Real := Total (0);
      Lm    : constant Real := Total (1);
      Lt    : constant Real := Total (2);
      Ld    : constant Real := Total (3);
      Ra    : Real;
   begin
      case Supports is
         when T.Simple_Simple =>
            Ra := Lm / L;
            return (Ra, 0.0, (Ld + (-1.0) * Ra * L * L * L / 6.0) / L);

         when T.Fixed_Free    =>
            return (Lv, Lm - Lv * L, 0.0);

         when T.Fixed_Fixed   =>
            Ra := (6.0 * Lt * L - 12.0 * Ld) / (L * L * L);
            return (Ra, Lt / L - Ra * L / 2.0, 0.0);

         when T.Fixed_Simple  =>
            Ra := 3.0 * (Lm * L * L / 2.0 - Ld) / (L * L * L);
            return (Ra, Lm - Ra * L, 0.0);
      end case;
   end Start;

   --  The first fault of LoadedBeam::new, as a Boolean and an error.
   procedure Validate
     (Length : Real; Loads : Load_Array; Fault : out Error; Bad : out Boolean)
   is
   begin
      Fault := Invalid (N.Length'Access, N.Positive_Value'Access);
      Bad := not (F.Is_Finite (Length) and then Length > 0.0);
      if Bad then
         return;
      end if;
      for Item of Loads loop
         if not Load_Ok (Item, Length) then
            Fault := Invalid (N.Loads'Access, N.Position'Access);
            Bad := True;
            return;
         elsif Item.Kind = T.Distributed and then Item.A2 <= Item.A1 then
            Fault := Invalid (N.Loads'Access, N.Load_Order'Access);
            Bad := True;
            return;
         end if;
      end loop;
   end Validate;

   function Finite4 (A, B, C, D : Real) return Boolean
   is (F.Is_Finite (A)
       and then F.Is_Finite (B)
       and then F.Is_Finite (C)
       and then F.Is_Finite (D));

   function Loaded_Reactions
     (Length : Real; Supports : T.Supports; Loads : Load_Array)
      return Reactions_Result
   is
      Fault : Error;
      Bad   : Boolean;
   begin
      Validate (Length, Loads, Fault, Bad);
      if Bad then
         return (False, Fault);
      end if;
      declare
         Begin_At : constant Start_Values := Start (Length, Supports, Loads);
         Total    : constant Sums := Load_Sums (Loads, Length);
         Result   : constant T.Reactions :=
           (Force_A  => Begin_At.Force,
            Force_B  => Total (0) - Begin_At.Force,
            Moment_A => Begin_At.Moment,
            Moment_B =>
              (if Supports = T.Fixed_Fixed
               then Begin_At.Moment + Begin_At.Force * Length - Total (1)
               else 0.0));
      begin
         if Finite4
              (Result.Force_A,
               Result.Force_B,
               Result.Moment_A,
               Result.Moment_B)
         then
            return (True, Result);
         end if;
         return (False, No_Value_Error (N.Nonfinite_Result'Access));
      end;
   end Loaded_Reactions;

   function Loaded_At
     (Length : Real; Supports : T.Supports; Loads : Load_Array; X, E, I : Real)
      return S.Response_Result
   is
      Fault : Error;
      Bad   : Boolean;
   begin
      Validate (Length, Loads, Fault, Bad);
      if Bad then
         return (False, Fault);
      elsif not Position_Ok (X, Length) then
         return (False, Invalid (N.X'Access, N.Position'Access));
      elsif not F.Is_Finite (E) or else E <= 0.0 then
         return (False, Invalid (N.E'Access, N.Positive_Value'Access));
      elsif not F.Is_Finite (I) or else I <= 0.0 then
         return (False, Invalid (N.I'Access, N.Positive_Value'Access));
      end if;
      declare
         Begin_At : constant Start_Values := Start (Length, Supports, Loads);
         Total    : constant Sums := Load_Sums (Loads, X);
         Ra       : constant Real := Begin_At.Force;
         Ma       : constant Real := Begin_At.Moment;
         Result   : constant T.Response :=
           (Shear      => Ra - Total (0),
            Moment     => Ma + Ra * X - Total (1),
            Slope      =>
              (Begin_At.Slope + Ma * X + Ra * X * X / 2.0 - Total (2)) / E / I,
            Deflection =>
              (Begin_At.Slope
               * X
               + Ma * X * X / 2.0
               + Ra * X * X * X / 6.0
               - Total (3))
              / E
              / I);
      begin
         if Finite4
              (Result.Shear, Result.Moment, Result.Slope, Result.Deflection)
         then
            return (True, Result);
         end if;
         return (False, No_Value_Error (N.Nonfinite_Result'Access));
      end;
   end Loaded_At;

   function Loaded_Extremes
     (Length : Real; Supports : T.Supports; Loads : Load_Array; E, I : Real)
      return S.Result
   is
      Fault        : Error;
      Bad          : Boolean;
      Couple_Count : Natural := 0;
   begin
      Validate (Length, Loads, Fault, Bad);
      if Bad then
         return (False, Fault);
      end if;
      for Item of Loads loop
         if Item.Kind = T.Couple then
            Couple_Count := Couple_Count + 1;
         end if;
      end loop;
      declare
         Couples : S.Real_Array (1 .. Couple_Count);
         Next    : Natural := 0;

         function At_Position (X, E, I : Real) return S.Response_Result
         is (Loaded_At (Length, Supports, Loads, X, E, I));
      begin
         for Item of Loads loop
            if Item.Kind = T.Couple then
               Next := Next + 1;
               Couples (Next) := Item.Couple_A;
            end if;
         end loop;
         return
           S.Search_Extremes
             (Length, E, I, Couples, At_Position'Unrestricted_Access);
      end;
   end Loaded_Extremes;
end Ricemath_Beams.Superposition;
