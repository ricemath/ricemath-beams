with Ricemath_Beams.Floats;

package body Ricemath_Beams.Moving is
   package F is new Ricemath_Beams.Floats (Real);
   Span_Name       : aliased constant String := "span";
   Section_Name    : aliased constant String := "section";
   Axles_Name      : aliased constant String := "axles";
   Spacings_Name   : aliased constant String := "spacings";
   Positive_Reason : aliased constant String :=
     "must be finite and greater than 0";
   Position_Reason : aliased constant String :=
     "must be finite and inside the beam";
   Axle_Reason     : aliased constant String :=
     "must be finite and at least 0";
   Empty_Reason    : aliased constant String :=
     "must contain at least one axle";
   Result_Reason   : aliased constant String :=
     "a result is not finite in the type";
   function Check
     (Span, Section : Real; Axles, Spacings : Real_Array) return Moving_Result
   is
   begin
      if not F.Is_Finite (Span) or else Span <= 0.0 then
         return
           (False,
            Invalid
              (Span_Name'Unrestricted_Access,
               Positive_Reason'Unrestricted_Access));
      elsif not F.Is_Finite (Section)
        or else Section < 0.0
        or else Section > Span
      then
         return
           (False,
            Invalid
              (Section_Name'Unrestricted_Access,
               Position_Reason'Unrestricted_Access));
      elsif Axles'Length = 0 then
         return
           (False,
            Invalid
              (Axles_Name'Unrestricted_Access,
               Empty_Reason'Unrestricted_Access));
      end if;
      for P of Axles loop
         if not F.Is_Finite (P) or else P < 0.0 then
            return
              (False,
               Invalid
                 (Axles_Name'Unrestricted_Access,
                  Axle_Reason'Unrestricted_Access));
         end if;
      end loop;
      if Spacings'Length /= Axles'Length - 1 then
         return
           (False,
            Mismatch
              (Spacings_Name'Unrestricted_Access,
               Axles'Length - 1,
               Spacings'Length));
      end if;
      for S of Spacings loop
         if not F.Is_Finite (S) or else S <= 0.0 then
            return
              (False,
               Invalid
                 (Spacings_Name'Unrestricted_Access,
                  Positive_Reason'Unrestricted_Access));
         end if;
      end loop;
      return (True, (0.0, 0.0, 0.0));
   end Check;
   function Unit_Moment (Span, Section, X : Real) return Real
   is (if X <= Section
       then X * ((Span - Section) / Span)
       else Section * ((Span - X) / Span));
   function Offset (Spacings : Real_Array; K : Natural) return Real is
      Sum : Real := 0.0;
   begin
      for J in 0 .. K - 1 loop
         Sum := Sum + Spacings (Spacings'First + J);
      end loop;
      return Sum;
   end Offset;
   procedure Keep_Best
     (Best      : in out Model.Moving_Moment;
      Found     : in out Boolean;
      Candidate : Model.Moving_Moment) is
   begin
      if not Found
        or else Candidate.Value > Best.Value
        or else (Candidate.Value = Best.Value
                 and then Candidate.Front < Best.Front)
      then
         Best := Candidate;
         Found := True;
      end if;
   end Keep_Best;
   function Checked (B : Model.Moving_Moment) return Moving_Result is
   begin
      if not F.Is_Finite (B.Value)
        or else not F.Is_Finite (B.Section)
        or else not F.Is_Finite (B.Front)
      then
         return (False, No_Value_Error (Result_Reason'Unrestricted_Access));
      end if;
      return (True, B);
   end Checked;
   function Moving_Max_Moment_At
     (Span, Section : Real; Axles, Spacings : Real_Array) return Moving_Result
   is
      C                : constant Moving_Result :=
        Check (Span, Section, Axles, Spacings);
      Best             : Model.Moving_Moment := (0.0, 0.0, 0.0);
      Found            : Boolean := False;
      Front, Moment, X : Real;
   begin
      if not C.Success then
         return C;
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
         Keep_Best (Best, Found, (Moment, Section, Front));
      end loop;
      return Checked (Best);
   end Moving_Max_Moment_At;
   procedure Group_Candidates
     (Span            : Real;
      Axles, Spacings : Real_Array;
      I, J            : Natural;
      Best            : in out Model.Moving_Moment;
      Found           : in out Boolean)
   is
      Lo                                : Real := Offset (Spacings, J);
      Hi                                : Real := Span + Offset (Spacings, I);
      W, WO                             : Real := 0.0;
      Bound, CG, Front, Section, Moment : Real;
   begin
      if I > 0 then
         Bound := Span + Offset (Spacings, I - 1);
         if Bound > Lo then
            Lo := Bound;
         end if;
      end if;
      if J < Axles'Length - 1 then
         Bound := Offset (Spacings, J + 1);
         if Bound < Hi then
            Hi := Bound;
         end if;
      end if;
      if Lo > Hi then
         return;
      end if;
      for Q in I .. J loop
         W := W + Axles (Axles'First + Q);
         WO := WO + Axles (Axles'First + Q) * Offset (Spacings, Q);
      end loop;
      if W <= 0.0 then
         return;
      end if;
      CG := WO / W;
      for K in I .. J loop
         Front := (Span + Offset (Spacings, K) + CG) / Real (Long_Float'(2.0));
         if Front < Lo then
            Front := Lo;
         elsif Front > Hi then
            Front := Hi;
         end if;
         Section := Front - Offset (Spacings, K);
         Moment := 0.0;
         for Q in I .. J loop
            Moment :=
              Moment
              + Axles (Axles'First + Q)
                * Unit_Moment (Span, Section, Front - Offset (Spacings, Q));
         end loop;
         Keep_Best (Best, Found, (Moment, Section, Front));
      end loop;
   end Group_Candidates;
   function Moving_Max_Moment
     (Span : Real; Axles, Spacings : Real_Array) return Moving_Result
   is
      C     : constant Moving_Result := Check (Span, 0.0, Axles, Spacings);
      Best  : Model.Moving_Moment := (0.0, 0.0, 0.0);
      Found : Boolean := False;
   begin
      if not C.Success then
         return C;
      end if;
      for I in 0 .. Axles'Length - 1 loop
         for J in I .. Axles'Length - 1 loop
            Group_Candidates (Span, Axles, Spacings, I, J, Best, Found);
         end loop;
      end loop;
      return Checked (Best);
   end Moving_Max_Moment;
end Ricemath_Beams.Moving;
