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
   --  Max |moment| and |deflection| over 64 panels and shear/slope roots.
   --  Bisect at most 200 times. Include c and c*(1-epsilon) for each couple.
   --  Keep signs; ties keep smaller x. Two roots in one panel can be missed.
   --  Length and At_Position describe a valid beam, as in Rust's Beam trait.
   --  Units: length, e force/area, i length**4, couples length; output moment
   --  force*length, deflection length, and positions length. Use consistent units.
   --  Errors in order: Invalid_Input for e, i, couples; callback errors unchanged;
   --  No_Value if a selected value or position is not finite.
   function Search_Extremes
     (Length, E, I : Real;
      Couples      : Real_Array;
      At_Position  :
        not null access function (X, E, I : Real) return Response_Result)
      return Result;
private
   package F is new Ricemath_Beams.Floats (Real);
end Ricemath_Beams.Search;
