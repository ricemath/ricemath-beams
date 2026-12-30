with Ricemath_Beams.Floats;

package body Ricemath_Beams.Search is
   package F is new Ricemath_Beams.Floats (Real);
   package N renames Input_Text;
   C2  : constant Long_Float := 2.0;
   C64 : constant Long_Float := 64.0;
   type Side is record
      X        : Real;
      Response : T.Response;
   end record;
   procedure Offer (Best : in out T.Extreme; Value, X : Real) is
   begin
      if abs Value > abs Best.Value
        or else (abs Value = abs Best.Value and then X < Best.X)
      then
         Best := (Value, X);
      end if;
   end Offer;
   procedure Consider
     (Best : in out T.Extremes; Response : T.Response; X : Real) is
   begin
      Offer (Best.Moment, Response.Moment, X);
      Offer (Best.Deflection, Response.Deflection, X);
   end Consider;
   function Component (R : T.Response; Slope : Boolean) return Real
   is (if Slope then R.Slope else R.Shear);
   function Strict_Sign (Value, Reference : Real) return Boolean
   is (if Reference > 0.0 then Value > 0.0 else Value < 0.0);
   function Bisect
     (E, I        : Real;
      Best        : in out T.Extremes;
      Left, Right : Side;
      Q           : Boolean;
      At_Position :
        not null access function (X, E, I : Real) return Response_Result)
      return Response_Result
   is
      A         : Side := Left;
      B         : Side := Right;
      FA        : constant Real := Component (A.Response, Q);
      FB        : constant Real := Component (B.Response, Q);
      Keep_Left : constant Boolean := FA /= 0.0;
      Reference : constant Real := (if Keep_Left then FA else FB);
      Mid       : Real;
      R         : Response_Result;
   begin
      if (FA = 0.0 and then FB = 0.0)
        or else (FA /= 0.0 and then Strict_Sign (FB, FA))
      then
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
   function Sweep
     (Length, E, I : Real;
      Best         : out T.Extremes;
      At_Position  :
        not null access function (X, E, I : Real) return Response_Result)
      return Result
   is
      X       : Real := Length * 0.0;
      Y       : Real;
      A, B, R : Response_Result;
   begin
      Best := (others => (others => 0.0));
      A := At_Position (X, E, I);
      if not A.Success then
         return (False, A.Fault);
      end if;
      Best := ((A.Value.Moment, X), (A.Value.Deflection, X));
      for J in 1 .. 64 loop
         Y := (if J = 64 then Length else Length * (Real (J) / Real (C64)));
         B := At_Position (Y, E, I);
         if not B.Success then
            return (False, B.Fault);
         end if;
         Consider (Best, B.Value, Y);
         for Q in Boolean loop
            R :=
              Bisect (E, I, Best, (X, A.Value), (Y, B.Value), Q, At_Position);
            if not R.Success then
               return (False, R.Fault);
            end if;
         end loop;
         X := Y;
         A := B;
      end loop;
      return (True, Best);
   end Sweep;
   function Scan_Couples
     (E, I        : Real;
      Couples     : Real_Array;
      Best        : in out T.Extremes;
      At_Position :
        not null access function (X, E, I : Real) return Response_Result)
      return Result
   is
      X : Real;
      R : Response_Result;
   begin
      for C of Couples loop
         for Left_Side in Boolean loop
            exit when Left_Side and then C <= 0.0;
            X := (if Left_Side then C * (1.0 - F.Epsilon) else C);
            R := At_Position (X, E, I);
            if not R.Success then
               return (False, R.Fault);
            end if;
            Consider (Best, R.Value, X);
         end loop;
      end loop;
      return (True, Best);
   end Scan_Couples;
   function Search_Extremes
     (Length, E, I : Real;
      Couples      : Real_Array;
      At_Position  :
        not null access function (X, E, I : Real) return Response_Result)
      return Result
   is
      Best : T.Extremes;
      R    : Result;
   begin
      if not F.Is_Finite (E) or else E <= 0.0 then
         return (False, Invalid (N.E'Access, N.Positive_Value'Access));
      elsif not F.Is_Finite (I) or else I <= 0.0 then
         return (False, Invalid (N.I'Access, N.Positive_Value'Access));
      end if;
      for C of Couples loop
         if not F.Is_Finite (C) or else C < 0.0 or else C > Length then
            return (False, Invalid (N.Couples'Access, N.Position'Access));
         end if;
      end loop;
      R := Sweep (Length, E, I, Best, At_Position);
      if not R.Success then
         return R;
      end if;
      R := Scan_Couples (E, I, Couples, Best, At_Position);
      if not R.Success then
         return R;
      end if;
      return
        (if F.Is_Finite (Best.Moment.Value)
           and then F.Is_Finite (Best.Moment.X)
           and then F.Is_Finite (Best.Deflection.Value)
           and then F.Is_Finite (Best.Deflection.X)
         then (True, Best)
         else (False, No_Value_Error (N.Nonfinite_Result'Access)));
   end Search_Extremes;
end Ricemath_Beams.Search;
