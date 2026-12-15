with Ricemath_Beams.Floats;

package body Ricemath_Beams.Moving is
   package F is new Ricemath_Beams.Floats (Real);
   function Check
     (Span, Section : Real; Axles, Spacings : Real_Array) return Moving_Result
   is
   begin
      if not F.Is_Finite (Span) or else Span <= 0.0 then
         return (False, Invalid (Span_Name'Access, Positive_Reason'Access));
      elsif not F.Is_Finite (Section)
        or else Section < 0.0
        or else Section > Span
      then
         return (False, Invalid (Section_Name'Access, Position_Reason'Access));
      elsif Axles'Length = 0 then
         return (False, Invalid (Axles_Name'Access, Empty_Reason'Access));
      end if;
      for P of Axles loop
         if not F.Is_Finite (P) or else P < 0.0 then
            return (False, Invalid (Axles_Name'Access, Axle_Reason'Access));
         end if;
      end loop;
      if Spacings'Length /= Axles'Length - 1 then
         return
           (False,
            Mismatch
              (Spacings_Name'Access, Axles'Length - 1, Spacings'Length));
      end if;
      for S of Spacings loop
         if not F.Is_Finite (S) or else S <= 0.0 then
            return
              (False, Invalid (Spacings_Name'Access, Positive_Reason'Access));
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
   function Solve
     (Span, Section : Real; Axles, Spacings : Real_Array; Absolute : Boolean)
      return Moving_Result
   is
      C     : constant Moving_Result := Check (Span, Section, Axles, Spacings);
      Best  : Model.Moving_Moment := (0.0, 0.0, 0.0);
      Found : Boolean := False;
      procedure Candidate (X, Front : Real; First, Last : Natural) is
         Moment : Real := 0.0;
         P      : Real;
      begin
         for Q in First .. Last loop
            P := Front - Offset (Spacings, Q);
            if Absolute or else (P >= 0.0 and then P <= Span) then
               Moment :=
                 Moment + Axles (Axles'First + Q) * Unit_Moment (Span, X, P);
            end if;
         end loop;
         if not Found
           or else Moment > Best.Value
           or else (Moment = Best.Value and then Front < Best.Front)
         then
            Best := (Moment, X, Front);
            Found := True;
         end if;
      end Candidate;
      procedure Group_Candidates (I, J : Natural) is
         Lo        : Real := Offset (Spacings, J);
         Hi        : Real := Span + Offset (Spacings, I);
         W, WO     : Real := 0.0;
         CG, Front : Real;
      begin
         if I > 0 then
            Lo := Real'Max (Lo, Span + Offset (Spacings, I - 1));
         end if;
         if J < Axles'Length - 1 then
            Hi := Real'Min (Hi, Offset (Spacings, J + 1));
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
            Front :=
              (Span + Offset (Spacings, K) + CG) / Real (Long_Float'(2.0));
            if Front < Lo then
               Front := Lo;
            elsif Front > Hi then
               Front := Hi;
            end if;
            Candidate (Front - Offset (Spacings, K), Front, I, J);
         end loop;
      end Group_Candidates;
   begin
      if not C.Success then
         return C;
      end if;
      if Absolute then
         for I in 0 .. Axles'Length - 1 loop
            for J in I .. Axles'Length - 1 loop
               Group_Candidates (I, J);
            end loop;
         end loop;
      else
         for K in 0 .. Axles'Length - 1 loop
            Candidate
              (Section, Section + Offset (Spacings, K), 0, Axles'Length - 1);
         end loop;
      end if;
      return
        (if F.Is_Finite (Best.Value)
           and then F.Is_Finite (Best.Section)
           and then F.Is_Finite (Best.Front)
         then (True, Best)
         else (False, No_Value_Error (Result_Reason'Access)));
   end Solve;
   function Moving_Max_Moment_At
     (Span, Section : Real; Axles, Spacings : Real_Array) return Moving_Result
   is (Solve (Span, Section, Axles, Spacings, False));
   function Moving_Max_Moment
     (Span : Real; Axles, Spacings : Real_Array) return Moving_Result
   is (Solve (Span, 0.0, Axles, Spacings, True));
end Ricemath_Beams.Moving;
