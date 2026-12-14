with Interfaces;

generic
   type Real is digits <>;
package Ricemath_Beams.Floats is
   pragma SPARK_Mode (Off); --  IEEE float arithmetic is not in SPARK.
   Zero            : constant Real := 0.0;
   One             : constant Real := 1.0;
   Epsilon         : constant Real := Real'Model_Epsilon;
   Max_Value       : constant Real := Real'Last;
   Mantissa_Digits : constant Positive := Real'Machine_Mantissa;
   function From_F64 (Value : Long_Float) return Real;
   function To_F64 (Value : Real) return Long_Float;
   function Sqrt (Value : Real) return Real;
   function Absolute (Value : Real) return Real;
   function Is_NaN (Value : Real) return Boolean;
   function Is_Finite (Value : Real) return Boolean;
   --  The low 32 bits hold an f32 value. All 64 bits hold an f64 value.
   function To_Bits (Value : Real) return Interfaces.Unsigned_64;
   function From_Bits (Value : Interfaces.Unsigned_64) return Real;
end Ricemath_Beams.Floats;
