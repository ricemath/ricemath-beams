with Ada.Unchecked_Conversion;

package body Ricemath_Beams.Floats is
   use Interfaces;
   function Bits_32 is new Ada.Unchecked_Conversion (Float, Unsigned_32);
   function Bits_64 is new Ada.Unchecked_Conversion (Long_Float, Unsigned_64);
   function Float_32 is new Ada.Unchecked_Conversion (Unsigned_32, Float);
   function Float_64 is new Ada.Unchecked_Conversion (Unsigned_64, Long_Float);

   function To_Bits (Value : Real) return Unsigned_64 is
   begin
      if Mantissa_Digits = 24 then
         return Unsigned_64 (Bits_32 (Float (Value)));
      end if;
      return Bits_64 (Long_Float (Value));
   end To_Bits;

   function From_Bits (Value : Unsigned_64) return Real is
   begin
      if Mantissa_Digits = 24 then
         return Real (Float_32 (Unsigned_32 (Value and 16#ffff_ffff#)));
      end if;
      return Real (Float_64 (Value));
   end From_Bits;

   function From_F64 (Value : Long_Float) return Real
   is (Real (Value));
   function To_F64 (Value : Real) return Long_Float
   is (Long_Float (Value));

   function Absolute (Value : Real) return Real is
      Mask : constant Unsigned_64 :=
        (if Mantissa_Digits = 24
         then 16#7fff_ffff#
         else 16#7fff_ffff_ffff_ffff#);
   begin
      return From_Bits (To_Bits (Value) and Mask);
   end Absolute;

   function Is_NaN (Value : Real) return Boolean is
      Magnitude : constant Unsigned_64 := To_Bits (Absolute (Value));
      Infinity  : constant Unsigned_64 :=
        (if Mantissa_Digits = 24
         then 16#7f80_0000#
         else 16#7ff0_0000_0000_0000#);
   begin
      return Magnitude > Infinity;
   end Is_NaN;

   function Is_Finite (Value : Real) return Boolean is
      Magnitude : constant Unsigned_64 := To_Bits (Absolute (Value));
      Infinity  : constant Unsigned_64 :=
        (if Mantissa_Digits = 24
         then 16#7f80_0000#
         else 16#7ff0_0000_0000_0000#);
   begin
      return Magnitude < Infinity;
   end Is_Finite;
end Ricemath_Beams.Floats;
