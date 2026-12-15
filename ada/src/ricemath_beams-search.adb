package body Ricemath_Beams.Search is
   package N renames Input_Text;
   Couples_Name : aliased constant String := "couples";
   C2           : constant Long_Float := 2.0;
   C64          : constant Long_Float := 64.0;
   type Quantity is (Shear, Slope);
   type Side is record
      X        : Real;
      Response : T.Response;
   end record;
   procedure Offer (Best : in out T.Extreme; Value, X : Real) is
      AV : constant Real := F.Absolute (Value);
      AB : constant Real := F.Absolute (Best.Value);
   begin
      if AV > AB or else (AV = AB and then X < Best.X) then
         Best := (Value, X);
      end if;
   end Offer;
   procedure Consider
     (Best : in out T.Extremes; Response : T.Response; X : Real) is
   begin
      Offer (Best.Moment, Response.Moment, X);
      Offer (Best.Deflection, Response.Deflection, X);
   end Consider;
   function Component (Response : T.Response; Q : Quantity) return Real
   is (case Q is
         when Shear => Response.Shear,
         when Slope => Response.Slope);
   function Strict_Sign (Value, Reference : Real) return Boolean
   is (if Reference > 0.0 then Value > 0.0 else Value < 0.0);
   function Bisect
     (E, I        : Real;
      Best        : in out T.Extremes;
      Left, Right : Side;
      Q           : Quantity;
      At_Position :
        not null access function (X, E, I : Real) return Response_Result)
      return Response_Result
   is
      A              : Side := Left;
      B              : Side := Right;
      FA             : constant Real := Component (A.Response, Q);
      FB             : constant Real := Component (B.Response, Q);
      Keep_Left      : Boolean;
      Reference, Mid : Real;
      R              : Response_Result;
   begin
      if FA /= 0.0 and then not Strict_Sign (FB, FA) then
         Keep_Left := True;
         Reference := FA;
      elsif FA = 0.0 and then FB /= 0.0 then
         Keep_Left := False;
         Reference := FB;
      else
         return (True, Left.Response);
      end if;
      for Step in 1 .. 200 loop
         Mid := A.X + (B.X - A.X) / Real (C2);
         exit when not (Mid > A.X and then Mid < B.X);
         R := At_Position (Mid, E, I);
         if not R.Success then
            return R;
         end if;
         if Strict_Sign (Component (R.Value, Q), Reference) = Keep_Left then
            A := (Mid, R.Value);
         else
            B := (Mid, R.Value);
         end if;
      end loop;
      Consider (Best, A.Response, A.X);
      Consider (Best, B.Response, B.X);
      return (True, A.Response);
   end Bisect;
   function Checked (Best : T.Extremes) return Result
   is (if F.Is_Finite (Best.Moment.Value)
         and then F.Is_Finite (Best.Moment.X)
         and then F.Is_Finite (Best.Deflection.Value)
         and then F.Is_Finite (Best.Deflection.X)
       then (True, Best)
       else (False, No_Value_Error (N.Nonfinite_Result'Access)));
   function Search_Extremes
     (Length, E, I : Real;
      Couples      : Real_Array;
      At_Position  :
        not null access function (X, E, I : Real) return Response_Result)
      return Result
   is
      LX             : Real := Length * 0.0;
      RX, Lo         : Real;
      Left, Right, R : Response_Result;
      Best           : T.Extremes;
   begin
      if not F.Is_Finite (E) or else E <= 0.0 then
         return (False, Invalid (N.E'Access, N.Positive_Value'Access));
      elsif not F.Is_Finite (I) or else I <= 0.0 then
         return (False, Invalid (N.I'Access, N.Positive_Value'Access));
      end if;
      for C of Couples loop
         if not F.Is_Finite (C) or else C < 0.0 or else C > Length then
            return
              (False,
               Invalid (Couples_Name'Unrestricted_Access, N.Position'Access));
         end if;
      end loop;
      Left := At_Position (LX, E, I);
      if not Left.Success then
         return (False, Left.Fault);
      end if;
      Best := ((Left.Value.Moment, LX), (Left.Value.Deflection, LX));
      for J in 1 .. 64 loop
         RX := (if J = 64 then Length else Length * (Real (J) / Real (C64)));
         Right := At_Position (RX, E, I);
         if not Right.Success then
            return (False, Right.Fault);
         end if;
         Consider (Best, Right.Value, RX);
         for Q in Quantity loop
            R :=
              Bisect
                (E,
                 I,
                 Best,
                 (LX, Left.Value),
                 (RX, Right.Value),
                 Q,
                 At_Position);
            if not R.Success then
               return (False, R.Fault);
            end if;
         end loop;
         LX := RX;
         Left := Right;
      end loop;
      for C of Couples loop
         R := At_Position (C, E, I);
         if not R.Success then
            return (False, R.Fault);
         end if;
         Consider (Best, R.Value, C);
         if C > 0.0 then
            Lo := C * (1.0 - F.Epsilon);
            R := At_Position (Lo, E, I);
            if not R.Success then
               return (False, R.Fault);
            end if;
            Consider (Best, R.Value, Lo);
         end if;
      end loop;
      return Checked (Best);
   end Search_Extremes;
end Ricemath_Beams.Search;
