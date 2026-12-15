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
   type Result (Success : Boolean := False) is record
      case Success is
         when True =>
            Value : T.Extremes;

         when False =>
            Fault : Error;
      end case;
   end record;
   --  Max |moment| and |deflection|: 65 ends x=length*j/64, 200-step shear/slope
   --  bisections, c and c*(1-epsilon). Keep signs; ties keep smaller x.
   --  Two roots in one panel can be missed; a rounded midpoint stops bisection.
   --  Valid beam; consistent units: e force/area, i length**4, positions and
   --  deflection length, moment force*length. Errors: e, i, couples in order;
   --  callback errors; No_Value for nonfinite selected values or positions.
   function Search_Extremes
     (Length, E, I : Real;
      Couples      : Real_Array;
      At_Position  :
        not null access function (X, E, I : Real) return Response_Result)
      return Result;
private
   package F is new Ricemath_Beams.Floats (Real);
end Ricemath_Beams.Search;
