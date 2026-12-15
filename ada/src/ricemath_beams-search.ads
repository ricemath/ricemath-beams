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
   --  Max |moment| and |deflection|: 64 panels, up to 200 shear/slope bisections,
   --  plus c and c*(1-epsilon) per couple. Keep signs; ties keep smaller x.
   --  Two roots per panel can be missed. Length and callback define a valid beam.
   --  Consistent units: e force/area, i length**4, positions and deflection length,
   --  moment force*length. Errors: Invalid_Input for e, i, couples in that order;
   --  callback errors unchanged; No_Value for nonfinite selected values/positions.
   function Search_Extremes
     (Length, E, I : Real;
      Couples      : Real_Array;
      At_Position  :
        not null access function (X, E, I : Real) return Response_Result)
      return Result;
private
   package F is new Ricemath_Beams.Floats (Real);
end Ricemath_Beams.Search;
