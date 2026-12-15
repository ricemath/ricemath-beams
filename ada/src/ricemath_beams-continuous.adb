with Ricemath_Beams.Floats;

package body Ricemath_Beams.Continuous is
   package F is new Ricemath_Beams.Floats (Real);
   package N renames Input_Text;
   Spans_Name   : aliased constant String := "spans";
   Empty_Spans  : aliased constant String := "must contain at least one span";
   Finite_Only  : aliased constant String := "must be finite";
   Span_Count   : aliased constant String :=
     "must be less than the span count";
   X_Name       : aliased constant String := "x";
   Bad_End      : aliased constant String := "nonfinite span end result";
   type Vec is array (Natural range <>) of Real;
   function Zero_Ends return T.Span_Ends is (0.0, 0.0, 0.0, 0.0);

   function Fail (Reason : Text) return Error
   is (Invalid (Spans_Name'Access, Reason));

   --  The checks of check_spans, in the order of the Rust code.
   function Spans_Fault (Sp : Span_Array) return Error is
   begin
      for Item of Sp loop
         if not F.Is_Finite (Item.Length) or else Item.Length <= 0.0 then
            return Fail (N.Positive_Value'Access);
         elsif not F.Is_Finite (Item.W) or else not F.Is_Finite (Item.P) then
            return Fail (Finite_Only'Access);
         elsif not F.Is_Finite (Item.A) or else Item.A < 0.0 or else Item.A > Item.Length
         then
            return Fail (N.Position'Access);
         end if;
      end loop;
      return Fail (Empty_Spans'Access);
   end Spans_Fault;

   function Spans_Ok (Sp : Span_Array) return Boolean
   is (Sp'Length > 0
       and then (for all Item of Sp =>
                   F.Is_Finite (Item.Length)
                   and then Item.Length > 0.0
                   and then F.Is_Finite (Item.W)
                   and then F.Is_Finite (Item.P)
                   and then F.Is_Finite (Item.A)
                   and then Item.A >= 0.0
                   and then Item.A <= Item.Length));

   function Stiffness_Fault (E, I : Real) return Error
   is (if not F.Is_Finite (E) or else E <= 0.0
       then Invalid (N.E'Access, N.Positive_Value'Access)
       elsif not F.Is_Finite (I) or else I <= 0.0
       then Invalid (N.I'Access, N.Positive_Value'Access)
       else Invalid (N.I'Access, N.Positive_Value'Access));

   function Stiffness_Ok (E, I : Real) return Boolean
   is (F.Is_Finite (E) and then E > 0.0 and then F.Is_Finite (I) and then I > 0.0);

   --  Solve the support moments Ms (0 .. N), Ms (0) and Ms (N) are zero.
   procedure Solve (Sp : Span_Array; Ms : out Vec) is
      Count : constant Natural := Sp'Length;
      Tl    : Vec (0 .. Count - 1);
      Tr    : Vec (0 .. Count - 1);
      Diag  : Vec (0 .. Count - 1) := [others => 0.0];
      Rhs   : Vec (0 .. Count - 1) := [others => 0.0];
      function Len (Q : Natural) return Real is (Sp (Sp'First + Q).Length);
   begin
      Ms := [others => 0.0];
      for Q in 0 .. Count - 1 loop
         declare
            Item : constant T.Span_Load := Sp (Sp'First + Q);
            L    : constant Real := Item.Length;
            B    : constant Real := L - Item.A;
            U    : constant Real := Item.W * L * L * L / 4.0;
         begin
            Tl (Q) := U + Item.P * Item.A * B * (L + B) / L;
            Tr (Q) := U + Item.P * Item.A * B * (L + Item.A) / L;
         end;
      end loop;
      if Count > 1 then
         for Q in 1 .. Count - 1 loop
            Diag (Q - 1) := 2.0 * (Len (Q - 1) + Len (Q));
            Rhs (Q - 1) := -(Tr (Q - 1) + Tl (Q));
         end loop;
         for Q in 1 .. Count - 2 loop
            declare
               Factor : constant Real := Len (Q) / Diag (Q - 1);
            begin
               Diag (Q) := Diag (Q) - Factor * Len (Q);
               Rhs (Q) := Rhs (Q) - Factor * Rhs (Q - 1);
            end;
         end loop;
         Ms (Count - 1) := Rhs (Count - 2) / Diag (Count - 2);
         for Q in reverse 0 .. Count - 3 loop
            Ms (Q + 1) := (Rhs (Q) - Len (Q + 1) * Ms (Q + 2)) / Diag (Q);
         end loop;
      end if;
   end Solve;

   function Ends_Of (Sp : Span_Array) return Ends_Result is
      Count : constant Natural := Sp'Length;
      Ms    : Vec (0 .. Count);
      Ends  : Ends_Array (1 .. Count) := [others => Zero_Ends];
   begin
      Solve (Sp, Ms);
      for Q in 0 .. Count - 1 loop
         declare
            Item : constant T.Span_Load := Sp (Sp'First + Q);
            L    : constant Real := Item.Length;
            Ml   : constant Real := Ms (Q);
            Mr   : constant Real := Ms (Q + 1);
            G    : constant Real := (Mr - Ml) / L;
            Sl   : constant Real :=
              Item.W * L / 2.0 + Item.P * ((L - Item.A) / L) + G;
            Sr   : constant Real :=
              -(Item.W * L / 2.0 + Item.P * (Item.A / L)) + G;
         begin
            if not (F.Is_Finite (Ml)
                    and then F.Is_Finite (Mr)
                    and then F.Is_Finite (Sl)
                    and then F.Is_Finite (Sr))
            then
               return (False, 0, No_Value_Error (Bad_End'Access));
            end if;
            Ends (Q + 1) := (Ml, Mr, Sl, Sr);
         end;
      end loop;
      return (True, Count, Ends);
   end Ends_Of;

   function Continuous_Span_Ends (Spans : Span_Array) return Ends_Result is
   begin
      if not Spans_Ok (Spans) then
         return (False, 0, Spans_Fault (Spans));
      end if;
      return Ends_Of (Spans);
   end Continuous_Span_Ends;

   function Finite4 (R : T.Response) return Boolean
   is (F.Is_Finite (R.Shear)
       and then F.Is_Finite (R.Moment)
       and then F.Is_Finite (R.Slope)
       and then F.Is_Finite (R.Deflection));

   function Checked (R : T.Response) return S.Response_Result
   is (if Finite4 (R)
       then (True, R)
       else (False, No_Value_Error (N.Nonfinite_Result'Access)));

   --  Factors of simple.rs: force, moment, slope, deflection.
   function Factors_From_Force
     (Force, L, E, I : Real) return T.Response
   is (Force,
       Force * L,
       ((Force * L) / E) * (L / I),
       (((Force * L) / E) * (L / I)) * L);

   function Scale (Fa, Sh : T.Response) return T.Response
   is (Fa.Shear * Sh.Shear,
       Fa.Moment * Sh.Moment,
       Fa.Slope * Sh.Slope,
       Fa.Deflection * Sh.Deflection);

   function Uniform_Shape (L, W, X, E, I : Real) return T.Response is
      Xi : constant Real := X / L;
      Xr : constant Real := (L - X) / L;
      Q  : constant Real := Xi * Xr;
   begin
      return
        Scale
          (Factors_From_Force (W * L, L, E, I),
           ((Xr - Xi) / 2.0,
            Q / 2.0,
            -(Xr - Xi) * (1.0 + 2.0 * Q) / 24.0,
            -Q * (1.0 + Q) / 24.0));
   end Uniform_Shape;

   function Point_Shape (L, A, P, X, E, I : Real) return T.Response is
      Alpha : constant Real := A / L;
      Beta  : constant Real := (L - A) / L;
      Xi    : constant Real := X / L;
      Xr    : constant Real := (L - X) / L;
      Ab2   : constant Real := 2.0 * Alpha * Beta;
      Fa    : constant T.Response := Factors_From_Force (P, L, E, I);
   begin
      if X < A then
         declare
            Dl : constant Real := (A - X) / L;
         begin
            return
              Scale
                (Fa,
                 (Beta,
                  Beta * Xi,
                  -Beta * (Alpha * (1.0 + Beta) - 3.0 * Xi * Xi) / 6.0,
                  -Beta * Xi * (Dl * (Alpha + Xi) + Ab2) / 6.0));
         end;
      end if;
      declare
         Dr : constant Real := (X - A) / L;
      begin
         return
           Scale
             (Fa,
              (-Alpha,
               Alpha * Xr,
               Alpha * (Beta * (1.0 + Alpha) - 3.0 * Xr * Xr) / 6.0,
               -Alpha * Xr * (Dr * (Beta + Xr) + Ab2) / 6.0));
      end;
   end Point_Shape;

   function Moments_Shape (L, Ma, Mb, X, E, I : Real) return T.Response is
      Xi : constant Real := X / L;
      Xr : constant Real := (L - X) / L;
      Sa : constant Real := (Ma / E) * (L / I);
      Sb : constant Real := (Mb / E) * (L / I);
   begin
      return
        ((Mb - Ma) / L,
         Ma * Xr + Mb * Xi,
         Sa * (-(2.0 - 6.0 * Xi + 3.0 * Xi * Xi) / 6.0)
         + Sb * (-(1.0 - 3.0 * Xi * Xi) / 6.0),
         (Sa * L) * (-Xi * Xr * (1.0 + Xr) / 6.0)
         + (Sb * L) * (-Xi * Xr * (1.0 + Xi) / 6.0));
   end Moments_Shape;

   --  Sum of the three checked parts of one span. The checks of x, e and i
   --  of each part are done by the caller.
   function Sum_At
     (Sp : T.Span_Load; Ml, Mr, X, E, I : Real) return S.Response_Result
   is
      U : constant T.Response := Uniform_Shape (Sp.Length, Sp.W, X, E, I);
      P : constant T.Response :=
        Point_Shape (Sp.Length, Sp.A, Sp.P, X, E, I);
      M : constant T.Response := Moments_Shape (Sp.Length, Ml, Mr, X, E, I);
   begin
      if not (Finite4 (U) and then Finite4 (P) and then Finite4 (M)) then
         return (False, No_Value_Error (N.Nonfinite_Result'Access));
      end if;
      return
        Checked
          ((U.Shear + P.Shear + M.Shear,
            U.Moment + P.Moment + M.Moment,
            U.Slope + P.Slope + M.Slope,
            U.Deflection + P.Deflection + M.Deflection));
   end Sum_At;

   function Continuous_At
     (Spans : Span_Array; Span : Natural; X, E, I : Real)
      return S.Response_Result is
   begin
      if not Spans_Ok (Spans) then
         return (False, Spans_Fault (Spans));
      elsif Span >= Spans'Length then
         return
           (False,
            Invalid
              (N.Span'Access, Span_Count'Access));
      end if;
      declare
         Sp   : constant T.Span_Load := Spans (Spans'First + Span);
         Ends : constant Ends_Result := Ends_Of (Spans);
      begin
         if not F.Is_Finite (X) or else X < 0.0 or else X > Sp.Length then
            return (False, Invalid (X_Name'Access, N.Position'Access));
         elsif not Stiffness_Ok (E, I) then
            return (False, Stiffness_Fault (E, I));
         elsif not Ends.Success then
            return (False, Ends.Fault);
         end if;
         return
           Sum_At
             (Sp,
              Ends.Value (Span + 1).Moment_Left,
              Ends.Value (Span + 1).Moment_Right,
              X, E, I);
      end;
   end Continuous_At;

   function Span_Reactions
     (Span : T.Span_Load; Moment_Left, Moment_Right : Real)
      return Reactions_Result
   is
      L    : constant Real := Span.Length;
      Half : constant Real := Span.W * L / 2.0;
      R    : constant Real := (Moment_Right - Moment_Left) / L;
      --  Uniform part, point part, end-moment part; the moments are zero.
      Fa   : constant Real :=
        Half + Span.P * ((L - Span.A) / L) + R;
      Fb   : constant Real := Half + Span.P * (Span.A / L) + (-R);
      Ma   : constant Real := 0.0 + 0.0 + R * 0.0;
      Mb   : constant Real := 0.0 + 0.0 + R * 0.0;
   begin
      if F.Is_Finite (Fa)
        and then F.Is_Finite (Fb)
        and then F.Is_Finite (Ma)
        and then F.Is_Finite (Mb)
      then
         return (True, (Fa, Fb, Ma, Mb));
      end if;
      return (False, No_Value_Error (N.Nonfinite_Result'Access));
   end Span_Reactions;

   function Continuous_Extremes
     (Spans : Span_Array; E, I : Real) return Extremes_Result
   is
      Count : constant Natural := Spans'Length;
      Out_X : Extremes_Array (1 .. Count) :=
        [others => ((0.0, 0.0), (0.0, 0.0))];
      Item  : T.Span_Load := (1.0, 0.0, 0.0, 0.0);
      Ml    : Real := 0.0;
      Mr    : Real := 0.0;
      function At_Span (X, E, I : Real) return S.Response_Result
      is (Sum_At (Item, Ml, Mr, X, E, I));
   begin
      if not Spans_Ok (Spans) then
         return (False, 0, Spans_Fault (Spans));
      elsif not Stiffness_Ok (E, I) then
         return (False, 0, Stiffness_Fault (E, I));
      end if;
      declare
         Ends : constant Ends_Result := Ends_Of (Spans);
      begin
         if not Ends.Success then
            return (False, 0, Ends.Fault);
         end if;
         for Q in 1 .. Count loop
            Item := Spans (Spans'First + Q - 1);
            Ml := Ends.Value (Q).Moment_Left;
            Mr := Ends.Value (Q).Moment_Right;
            declare
               R : constant S.Result :=
                 S.Search_Extremes (Item.Length, E, I, [], At_Span'Access);
            begin
               if not R.Success then
                  return (False, 0, R.Fault);
               end if;
               Out_X (Q) := R.Value;
            end;
         end loop;
         return (True, Count, Out_X);
      end;
   end Continuous_Extremes;
end Ricemath_Beams.Continuous;
