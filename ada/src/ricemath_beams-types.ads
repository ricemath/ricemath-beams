--  The public structs and enums of src/types.rs, generic over the float type.

generic
   type Real is digits <>;
package Ricemath_Beams.Types is
   --  Float arithmetic follows in later rows; this unit is not SPARK.
   pragma SPARK_Mode (Off);

   type Response is record
      Shear, Moment, Slope, Deflection : Real;
   end record;

   type Reactions is record
      Force_A, Force_B, Moment_A, Moment_B : Real;
   end record;

   type Extreme is record
      Value, X : Real;
   end record;

   type Extremes is record
      Moment, Deflection : Extreme;
   end record;

   type Supports is (Simple_Simple, Fixed_Free, Fixed_Fixed, Fixed_Simple);

   type Load_Kind is (Point, Couple, Distributed);

   type Load (Kind : Load_Kind := Point) is record
      case Kind is
         when Point =>
            Point_A, Point_P : Real;

         when Couple =>
            Couple_A, Couple_M : Real;

         when Distributed =>
            A1, A2, W1, W2 : Real;
      end case;
   end record;

   type Moving_Moment is record
      Value, Section, Front : Real;
   end record;

   type Span_Load is record
      Length, W, P, A : Real;
   end record;

   type Span_Ends is record
      Moment_Left, Moment_Right, Shear_Left, Shear_Right : Real;
   end record;
end Ricemath_Beams.Types;
