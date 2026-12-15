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
   --  Max absolute moment/deflection: 65 panel ends, 200-step shear/slope roots,
   --  c and c*(1-epsilon). Keep signs; ties keep smaller x. Two roots per panel
   --  can be missed. Units: e force/area, i length**4, x/deflection length,
   --  moment force*length. Valid beam required. Errors: e, i, couples in order;
   --  callback errors; No_Value for nonfinite selected values or positions.
   function Search_Extremes
     (Length, E, I : Real;
      Couples      : Real_Array;
      At_Position  :
        not null access function (X, E, I : Real) return Response_Result)
      return Result;
end Ricemath_Beams.Search;
