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
      for K in 1 .. Spacings'Length loop
         if not F.Is_Finite (Spacings (Spacings'First + K - 1))
           or else Spacings (Spacings'First + K - 1) <= 0.0
         then
            return
              (False, Invalid (Spacings_Name'Access, Positive_Reason'Access));
         end if;
      end loop;
      return (True, (0.0, 0.0, 0.0));
   end Check;
   function Solve
     (Span, Section : Real; Axles, Spacings : Real_Array; At_Section : Boolean)
      return Moving_Result
   is
      O     : Real_Array (0 .. Axles'Length) := [others => 0.0];
      Best  : Model.Moving_Moment := (0.0, 0.0, 0.0);
      Found : Boolean := False;
      function A (Q : Natural) return Real
      is (Axles (Axles'First + Q));
      procedure Candidate (I, J : Natural; Front, X : Real) is
         Y, P : Real := 0.0;
      begin
         for Q in I .. J loop
            P := Front - O (Q);
            if not At_Section or else (P >= 0.0 and then P <= Span) then
               Y :=
                 Y
                 + A (Q)
                   * (if P <= X
                      then P * ((Span - X) / Span)
                      else X * ((Span - P) / Span));
            end if;
         end loop;
         if not Found
           or else Y > Best.Value
           or else (Y = Best.Value and then Front < Best.Front)
         then
            Best := (Y, X, Front);
            Found := True;
         end if;
      end Candidate;
      procedure Group (I, J : Natural) is
         Lo        : Real := O (J);
         Hi        : Real := Span + O (I);
         W, WO     : Real := 0.0;
         CG, Front : Real;
      begin
         if I > 0 then
            Lo := Real'Max (Lo, Span + O (I - 1));
         end if;
         if J < Axles'Length - 1 then
            Hi := Real'Min (Hi, O (J + 1));
         end if;
         if Lo > Hi then
            return;
         end if;
         for Q in I .. J loop
            W := W + A (Q);
            WO := WO + A (Q) * O (Q);
         end loop;
         if W <= 0.0 then
            return;
         end if;
         CG := WO / W;
         for K in I .. J loop
            Front := (Span + O (K) + CG) / Real (Long_Float'(2.0));
            Front := Real'Max (Lo, Real'Min (Hi, Front));
            Candidate (I, J, Front, Front - O (K));
         end loop;
      end Group;
   begin
      declare
         C : constant Moving_Result := Check (Span, Section, Axles, Spacings);
      begin
         if not C.Success then
            return C;
         end if;
      end;
      for K in 1 .. Spacings'Length loop
         O (K) := O (K - 1) + Spacings (Spacings'First + K - 1);
      end loop;
      for I in 0 .. Axles'Length - 1 loop
         if At_Section then
            Candidate (0, Axles'Length - 1, Section + O (I), Section);
         else
            for J in I .. Axles'Length - 1 loop
               Group (I, J);
            end loop;
         end if;
      end loop;
      return
        (if F.Is_Finite (Best.Value)
           and then F.Is_Finite (Best.Section)
           and then F.Is_Finite (Best.Front)
         then (True, Best)
         else (False, No_Value_Error (Result_Reason'Access)));
   end Solve;
   function Moving_Max_Moment_At
     (Span, Section : Real; Axles, Spacings : Real_Array) return Moving_Result
   is (Solve (Span, Section, Axles, Spacings, True));
   function Moving_Max_Moment
     (Span : Real; Axles, Spacings : Real_Array) return Moving_Result
   is (Solve (Span, 0.0, Axles, Spacings, False));
end Ricemath_Beams.Moving;
