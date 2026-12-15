package body Ricemath_Beams.Moving is
   N_Span        : aliased constant String := "span";
   N_Section     : aliased constant String := "section";
   N_Axles       : aliased constant String := "axles";
   N_Spacings    : aliased constant String := "spacings";
   R_Positive    : aliased constant String :=
     "must be finite and greater than 0";
   R_Nonnegative : aliased constant String := "must be finite and at least 0";
   R_Position    : aliased constant String :=
     "must be finite and inside the beam";
   R_Empty       : aliased constant String := "must contain at least one axle";
   R_Result      : aliased constant String :=
     "a result is not finite in the type";
   C2            : constant Long_Float := 2.0;
   function Inputs
     (Span, Section : Real; Axles, Spacings : Real_Array) return Result is
   begin
      if not F.Is_Finite (Span) or else Span <= 0.0 then
         return (False, Invalid (N_Span'Access, R_Positive'Access));
      elsif not F.Is_Finite (Section)
        or else Section < 0.0
        or else Section > Span
      then
         return (False, Invalid (N_Section'Access, R_Position'Access));
      elsif Axles'Length = 0 then
         return (False, Invalid (N_Axles'Access, R_Empty'Access));
      end if;
      for P of Axles loop
         if not F.Is_Finite (P) or else P < 0.0 then
            return (False, Invalid (N_Axles'Access, R_Nonnegative'Access));
         end if;
      end loop;
      if Spacings'Length /= Axles'Length - 1 then
         return
           (False,
            Mismatch (N_Spacings'Access, Axles'Length - 1, Spacings'Length));
      end if;
      for S of Spacings loop
         if not F.Is_Finite (S) or else S <= 0.0 then
            return (False, Invalid (N_Spacings'Access, R_Positive'Access));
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
   function Checked (Best : Result) return Result is
      V : constant T.Moving_Moment :=
        (if Best.Success then Best.Value else (0.0, 0.0, 0.0));
   begin
      if not F.Is_Finite (V.Value)
        or else not F.Is_Finite (V.Section)
        or else not F.Is_Finite (V.Front)
      then
         return (False, No_Value_Error (R_Result'Access));
      end if;
      return (True, V);
   end Checked;
   function Moving_Max_Moment_At
     (Span, Section : Real; Axles, Spacings : Real_Array) return Result
   is
      Check            : constant Result :=
        Inputs (Span, Section, Axles, Spacings);
      Best             : Result;
      Front, X, Moment : Real;
   begin
      if not Check.Success then
         return Check;
      end if;
      for K in 0 .. Axles'Length - 1 loop
         Front := Section + Offset (Spacings, K);
         Moment := 0.0;
         for Q in 0 .. Axles'Length - 1 loop
            X := Front - Offset (Spacings, Q);
            if X >= 0.0 and then X <= Span then
               Moment :=
                 Moment
                 + Axles (Axles'First + Q) * Unit_Moment (Span, Section, X);
            end if;
         end loop;
         Keep_Best (Best, (Moment, Section, Front));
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
         if Bound > Lo then
            Lo := Bound;
         end if;
      end if;
      if Last < Axles'Length - 1 then
         Bound := Offset (Spacings, Last + 1);
         if Bound < Hi then
            Hi := Bound;
         end if;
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
         if Front < Lo then
            Front := Lo;
         elsif Front > Hi then
            Front := Hi;
         end if;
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
