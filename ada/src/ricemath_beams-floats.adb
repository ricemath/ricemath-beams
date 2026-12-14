with Ada.Unchecked_Conversion;

package body Ricemath_Beams.Floats is
   use Interfaces;
   function Bits_32 is new Ada.Unchecked_Conversion (Float, Unsigned_32);
   function Bits_64 is new Ada.Unchecked_Conversion (Long_Float, Unsigned_64);
   function Float_32 is new Ada.Unchecked_Conversion (Unsigned_32, Float);
   function Float_64 is new Ada.Unchecked_Conversion (Unsigned_64, Long_Float);
   function To_Bits (Value : Real) return Unsigned_64
   is (if Mantissa_Digits = 24
       then Unsigned_64 (Bits_32 (Float (Value)))
       else Bits_64 (Long_Float (Value)));
   function From_Bits (Value : Unsigned_64) return Real
   is (if Mantissa_Digits = 24
       then Real (Float_32 (Unsigned_32 (Value and 16#ffff_ffff#)))
       else Real (Float_64 (Value)));
   function From_F64 (Value : Long_Float) return Real
   is (Real (Value));
   function To_F64 (Value : Real) return Long_Float
   is (Long_Float (Value));
   Infinity     : constant Unsigned_64 :=
     (if Mantissa_Digits = 24 then 16#7f80_0000# else 16#7ff0_0000_0000_0000#);
   Sign_Mask    : constant Unsigned_64 :=
     (if Mantissa_Digits = 24 then 16#7fff_ffff# else 16#7fff_ffff_ffff_ffff#);
   function Absolute (Value : Real) return Real
   is (From_Bits (To_Bits (Value) and Sign_Mask));
   --  Port of libm 0.2.16 src/math/generic/sqrt.rs (MIT).
   --  See LICENSE-libm. Integer steps use round-to-nearest, as in Rust.
   type Wide is mod 2**128;
   Width        : constant Positive :=
     (if Mantissa_Digits = 24 then 32 else 64);
   Fraction     : constant Positive := Mantissa_Digits - 1;
   Bias         : constant Positive := (if Width = 32 then 127 else 1023);
   Implicit_Bit : constant Unsigned_64 := Shift_Left (1, Fraction);
   Word_Mask    : constant Unsigned_64 :=
     (if Width = 32 then 16#ffff_ffff# else Unsigned_64'Last);
   --  Eight U0.16 entries per word, in the order of the libm table.
   Rsqrt_Tab    : constant array (Natural range 0 .. 15) of Wide :=
     [16#b451b2f0b196b044aef9adb6ac79ab43#,
      16#aa14a8eba7c8a6aaa592a480a373a26b#,
      16#a168a06a9f709e7b9d8a9c9d9bb59ad1#,
      16#99f09913983a9765969395c494f89430#,
      16#936b92a991ea912e90758fbe8f0a8e59#,
      16#8daa8cfe8c548bac8b078a6489c48925#,
      16#888987ee875686c0862b859985088479#,
      16#83ec836182d8825081c9814580c28040#,
      16#ff02fd0efb25f947f773f5aaf3eaf234#,
      16#f087eee3ed47ebb3ea27e8a3e727e5b2#,
      16#e443e2dce17ae020decbdd7ddc34daf1#,
      16#d9b3d87bd748d61ad4f1d3cdd2add192#,
      16#d07bcf69ce5bcd51cc4acb48ca4ac94f#,
      16#c858c764c674c587c49dc3b7c2d4c1f4#,
      16#c116c03cbf65be90bdbebcefbc23bb59#,
      16#ba91b9ccb90ab84ab78cb6d0b617b560#];
   function Mul_High (A, B : Unsigned_64; Bits : Positive) return Unsigned_64
   is (Unsigned_64 ((Wide (A) * Wide (B)) / 2**Bits));
   procedure Goldschmidt
     (R, S : in out Unsigned_64; Bits, Count : Positive; Final : Boolean)
   is
      Mask  : constant Unsigned_64 :=
        (if Bits = 32 then 16#ffff_ffff# else Unsigned_64'Last);
      Three : constant Unsigned_64 := Shift_Left (3, Bits - 2);
      U     : Unsigned_64 := R;
   begin
      for J in 1 .. Count loop
         S := Mul_High (S, U, Bits);
         if J > 1 and then (not Final or else J < Count) then
            S := Shift_Left (S, 1) and Mask;
         end if;
         U := (Three - Mul_High (S, R, Bits)) and Mask;
         R := Shift_Left (Mul_High (R, U, Bits), 1) and Mask;
      end loop;
   end Goldschmidt;
   function Sqrt (Value : Real) return Real is
      Ix              : Unsigned_64 := To_Bits (Value);
      Top             : Integer := Integer (Shift_Right (Ix, Fraction));
      M, R, S, D0, D1 : Unsigned_64;
      Index           : Natural;
   begin
      if (Ix and Sign_Mask) = 0 or else Ix = Infinity then
         return Value;
      elsif Ix > Infinity then
         return From_Bits (Infinity or Shift_Right (Implicit_Bit, 1));
      elsif Top = 0 then
         Ix := To_Bits (Value * Real (2.0**Fraction));
         Top := Integer (Shift_Right (Ix, Fraction)) - Fraction;
      end if;
      --  Reduce x to 4**e * m, with m in [1, 4), in U2 fixed point.
      M :=
        Shift_Left
          ((Ix and (Implicit_Bit - 1)) or Implicit_Bit, Width - 2 - Fraction);
      if Top mod 2 = 0 then
         M := Shift_Left (M, 1);
      end if;
      Index :=
        Natural (Shift_Right (Ix, Fraction - 6) and 63)
        + (if Top mod 2 = 0 then 0 else 64);
      R :=
        Shift_Left
          (Unsigned_64
             ((Rsqrt_Tab (Index / 8) / 2**((7 - Index rem 8) * 16))
              and 16#ffff#),
           16);
      if Width = 32 then
         S := M;
         Goldschmidt (R, S, 32, 3, True);
      else
         S := Shift_Right (M, 32);
         Goldschmidt (R, S, 32, 2, False);
         R := Shift_Left (R, 32);
         S := M;
         Goldschmidt (R, S, 64, 2, True);
      end if;
      S := Shift_Right (S, Width - Fraction - 3);
      D0 := (Shift_Left (M, 2 * Fraction - (Width - 2)) - S * S) and Word_Mask;
      D1 := (S - D0) and Word_Mask;
      S := S + Shift_Right (D1, Width - 1);
      S :=
        (S and (Implicit_Bit - 1))
        or Shift_Left (Unsigned_64 ((Top + Bias) / 2), Fraction);
      --  The Rust tiny add sets fenv flags but cannot alter nearest bits.
      return From_Bits (S);
   end Sqrt;
   function Is_NaN (Value : Real) return Boolean
   is (To_Bits (Absolute (Value)) > Infinity);
   function Is_Finite (Value : Real) return Boolean
   is (To_Bits (Absolute (Value)) < Infinity);
end Ricemath_Beams.Floats;
