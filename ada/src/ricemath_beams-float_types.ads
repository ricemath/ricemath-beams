with Ricemath_Beams.Types;

--  The instances for Float and Long_Float.

package Ricemath_Beams.Float_Types is
   pragma SPARK_Mode (Off);
   package Single is new Ricemath_Beams.Types (Float);
   package Double is new Ricemath_Beams.Types (Long_Float);
end Ricemath_Beams.Float_Types;
