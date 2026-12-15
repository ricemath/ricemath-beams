package body Ricemath_Beams.Moving is
   package N renames Input_Text;
   C2 : constant Long_Float := 2.0;
   function Inputs (Span, X : Real; Loads, Gaps : Real_Array) return Result is
   begin
      if not F.Is_Finite (Span) or else Span <= 0.0 then
         return (False, Invalid (N.Span'Access, N.Positive_Value'Access));
      elsif not F.Is_Finite (X) or else X < 0.0 or else X > Span then
         return (False, Invalid (N.Section'Access, N.Position'Access));
      elsif Loads'Length = 0 then
         return (False, Invalid (N.Axles'Access, N.Empty_Train'Access));
      end if;
      for P of Loads loop
         if not F.Is_Finite (P) or else P < 0.0 then
            return (False, Invalid (N.Axles'Access, N.Nonnegative'Access));
         end if;
      end loop;
      if Gaps'Length /= Loads'Length - 1 then
         return
           (False,
            Mismatch (N.Spacings'Access, Loads'Length - 1, Gaps'Length));
      end if;
      for S of Gaps loop
         if not F.Is_Finite (S) or else S <= 0.0 then
            return
              (False, Invalid (N.Spacings'Access, N.Positive_Value'Access));
         end if;
      end loop;
      return (True, (0.0, 0.0, 0.0));
   end Inputs;
   function Unit_Moment (Span, X, Load_X : Real) return Real
   is (if Load_X <= X
       then Load_X * ((Span - X) / Span)
       else X * ((Span - Load_X) / Span));
   function Offset (Gaps : Real_Array; K : Natural) return Real is
      Sum : Real := 0.0;
   begin
      for Q in 0 .. Integer (K) - 1 loop
         Sum := Sum + Gaps (Gaps'First + Q);
      end loop;
      return Sum;
   end Offset;
   procedure Keep_Best (Best : in out Result; C : T.Moving_Moment) is
   begin
      if not Best.Success
        or else C.Value > Best.Value.Value
        or else (C.Value = Best.Value.Value
                 and then C.Front < Best.Value.Front)
      then
         Best := (True, C);
      end if;
   end Keep_Best;
   function Checked (Best : Result) return Result
   is (if not Best.Success
       then (True, (0.0, 0.0, 0.0))
       elsif F.Is_Finite (Best.Value.Value)
         and then F.Is_Finite (Best.Value.Section)
         and then F.Is_Finite (Best.Value.Front)
       then Best
       else (False, No_Value_Error (N.Nonfinite_Result'Access)));
   function Moving_Max_Moment_At
     (Span, Section : Real; Axles, Spacings : Real_Array) return Result
   is
      Check         : constant Result :=
        Inputs (Span, Section, Axles, Spacings);
      Best          : Result;
      Z, Section, M : Real;
   begin
      if not Check.Success then
         return Check;
      end if;
      for K in 0 .. Axles'Length - 1 loop
         Z := Section + Offset (Spacings, K);
         M := 0.0;
         for Q in 0 .. Axles'Length - 1 loop
            Section := Z - Offset (Spacings, Q);
            if Section >= 0.0 and then Section <= Span then
               M :=
                 M
                 + Axles (Axles'First + Q)
                   * Unit_Moment (Span, Section, Section);
            end if;
         end loop;
         Keep_Best (Best, (M, Section, Z));
      end loop;
      return Checked (Best);
   end Moving_Max_Moment_At;
   procedure Group_Candidates
     (Span        : Real;
      Loads, Gaps : Real_Array;
      A, B        : Natural;
      Best        : in out Result)
   is
      Lo                        : Real := Offset (Gaps, B);
      Hi                        : Real := Span + Offset (Gaps, A);
      Bound, W, WO, CG, Z, X, M : Real;
   begin
      if A > 0 then
         Bound := Span + Offset (Gaps, A - 1);
         Lo := (if Bound > Lo then Bound else Lo);
      end if;
      if B < Loads'Length - 1 then
         Bound := Offset (Gaps, B + 1);
         Hi := (if Bound < Hi then Bound else Hi);
      end if;
      if Lo > Hi then
         return;
      end if;
      W := 0.0;
      WO := 0.0;
      for Q in A .. B loop
         W := W + Loads (Loads'First + Q);
         WO := WO + Loads (Loads'First + Q) * Offset (Gaps, Q);
      end loop;
      if W <= 0.0 then
         return;
      end if;
      CG := WO / W;
      for K in A .. B loop
         Z := (Span + Offset (Gaps, K) + CG) / Real (C2);
         Z := (if Z < Lo then Lo elsif Z > Hi then Hi else Z);
         X := Z - Offset (Gaps, K);
         M := 0.0;
         for Q in A .. B loop
            M :=
              M
              + Loads (Loads'First + Q)
                * Unit_Moment (Span, X, Z - Offset (Gaps, Q));
         end loop;
         Keep_Best (Best, (M, X, Z));
      end loop;
   end Group_Candidates;
   function Moving_Max_Moment
     (Span : Real; Axles, Spacings : Real_Array) return Result
   is
      Check : constant Result := Inputs (Span, 0.0, Axles, Spacings);
      Best  : Result;
   begin
      if not Check.Success then
         return Check;
      end if;
      for A in 0 .. Axles'Length - 1 loop
         for B in A .. Axles'Length - 1 loop
            Group_Candidates (Span, Axles, Spacings, A, B, Best);
         end loop;
      end loop;
      return Checked (Best);
   end Moving_Max_Moment;
end Ricemath_Beams.Moving;
