package body Ricemath_Beams.Moving is
   package N renames Input_Text;
   C2 : constant Long_Float := 2.0;
   function Inputs
     (Span, Section : Real; Axles, Spacings : Real_Array) return Result is
   begin
      if not F.Is_Finite (Span) or else Span <= 0.0 then
         return (False, Invalid (N.Span'Access, N.Positive_Value'Access));
      elsif not F.Is_Finite (Section)
        or else Section < 0.0
        or else Section > Span
      then
         return (False, Invalid (N.Section'Access, N.Position'Access));
      elsif Axles'Length = 0 then
         return (False, Invalid (N.Axles'Access, N.Empty_Train'Access));
      end if;
      for P of Axles loop
         if not F.Is_Finite (P) or else P < 0.0 then
            return (False, Invalid (N.Axles'Access, N.Nonnegative'Access));
         end if;
      end loop;
      if Spacings'Length /= Axles'Length - 1 then
         return
           (False,
            Mismatch (N.Spacings'Access, Axles'Length - 1, Spacings'Length));
      end if;
      for S of Spacings loop
         if not F.Is_Finite (S) or else S <= 0.0 then
            return
              (False, Invalid (N.Spacings'Access, N.Positive_Value'Access));
         end if;
      end loop;
      return (True, (0.0, 0.0, 0.0));
   end Inputs;
   function Unit_Moment (Span, Section, Load_X : Real) return Real
   is (if Load_X <= Section
       then Load_X * ((Span - Section) / Span)
       else Section * ((Span - Load_X) / Span));
   function Offset (Spacings : Real_Array; K : Natural) return Real is
      Sum : Real := 0.0;
   begin
      for Q in 0 .. Integer (K) - 1 loop
         Sum := Sum + Spacings (Spacings'First + Q);
      end loop;
      return Sum;
   end Offset;
   procedure Keep_Best (Best : in out Result; Candidate : T.Moving_Moment) is
   begin
      if not Best.Success
        or else Candidate.Value > Best.Value.Value
        or else (Candidate.Value = Best.Value.Value
                 and then Candidate.Front < Best.Value.Front)
      then
         Best := (True, Candidate);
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
   function Train_Moment
     (Span, Section, Front : Real;
      Axles, Spacings      : Real_Array;
      First, Last          : Natural) return Real
   is
      Sum : Real := 0.0;
      X   : Real;
   begin
      for Q in First .. Last loop
         X := Front - Offset (Spacings, Q);
         if X >= 0.0 and then X <= Span then
            Sum :=
              Sum + Axles (Axles'First + Q) * Unit_Moment (Span, Section, X);
         end if;
      end loop;
      return Sum;
   end Train_Moment;
   function Moving_Max_Moment_At
     (Span, Section : Real; Axles, Spacings : Real_Array) return Result
   is
      Check : constant Result := Inputs (Span, Section, Axles, Spacings);
      Best  : Result;
      Front : Real;
   begin
      if not Check.Success then
         return Check;
      end if;
      for K in 0 .. Axles'Length - 1 loop
         Front := Section + Offset (Spacings, K);
         Keep_Best
           (Best,
            (Train_Moment
               (Span, Section, Front, Axles, Spacings, 0, Axles'Length - 1),
             Section,
             Front));
      end loop;
      return Checked (Best);
   end Moving_Max_Moment_At;
   procedure Group_Candidates
     (Span            : Real;
      Axles, Spacings : Real_Array;
      First, Last     : Natural;
      Best            : in out Result)
   is
      Lo                                       : Real :=
        Offset (Spacings, Last);
      Hi                                       : Real :=
        Span + Offset (Spacings, First);
      Bound, W, WO, CG, Front, Section, Moment : Real;
   begin
      if First > 0 then
         Bound := Span + Offset (Spacings, First - 1);
         Lo := (if Bound > Lo then Bound else Lo);
      end if;
      if Last < Axles'Length - 1 then
         Bound := Offset (Spacings, Last + 1);
         Hi := (if Bound < Hi then Bound else Hi);
      end if;
      if Lo > Hi then
         return;
      end if;
      W := 0.0;
      WO := 0.0;
      for Q in First .. Last loop
         W := W + Axles (Axles'First + Q);
         WO := WO + Axles (Axles'First + Q) * Offset (Spacings, Q);
      end loop;
      if W <= 0.0 then
         return;
      end if;
      CG := WO / W;
      for K in First .. Last loop
         Front := (Span + Offset (Spacings, K) + CG) / Real (C2);
         Front := (if Front < Lo then Lo elsif Front > Hi then Hi else Front);
         Section := Front - Offset (Spacings, K);
         Moment := 0.0;
         for Q in First .. Last loop
            Moment :=
              Moment
              + Axles (Axles'First + Q)
                * Unit_Moment (Span, Section, Front - Offset (Spacings, Q));
         end loop;
         Keep_Best (Best, (Moment, Section, Front));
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
      for First in 0 .. Axles'Length - 1 loop
         for Last in First .. Axles'Length - 1 loop
            Group_Candidates (Span, Axles, Spacings, First, Last, Best);
         end loop;
      end loop;
      return Checked (Best);
   end Moving_Max_Moment;
end Ricemath_Beams.Moving;
