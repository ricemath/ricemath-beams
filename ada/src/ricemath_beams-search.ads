with Ricemath_Beams.Floats;

generic
   type Real is digits <>;
package Ricemath_Beams.Search is
   pragma SPARK_Mode (Off); --  IEEE float arithmetic is not in SPARK.
   package T is new Types (Real);
   type Real_Array is array (Positive range <>) of Real;
   type Response_Result (Success : Boolean := False) is record
      case Success is
         when True =>
            Value : T.Response;

         when False =>
            Fault : Error;
      end case;
   end record;
   type Response_Function is
     access function (X, E, I : Real) return Response_Result;
   type Result (Success : Boolean := False) is record
      case Success is
         when True =>
            Value : T.Extremes;

         when False =>
            Fault : Error;
      end case;
   end record;
   --  Max |moment| and |deflection| over x = length*(j/64), j = 0..64.
   --  Bisect each shear/slope sign bracket for at most 200 steps; offer both ends.
   --  Also offer c and c*(1-epsilon). Keep signs; ties keep smaller x.
   --  Two roots in one panel can be missed. A rounded endpoint stops bisection.
   --  Length and callback define a valid beam. Consistent units: e force/area,
   --  i length**4, positions/deflection length, moment force*length. Errors: e, i,
   --  couples invalid in order; callback errors; No_Value for nonfinite selections.
   function Search_Extremes
     (Length, E, I : Real;
      Couples      : Real_Array;
      At_Position  : not null Response_Function) return Result;
private
   package F is new Ricemath_Beams.Floats (Real);
end Ricemath_Beams.Search;
