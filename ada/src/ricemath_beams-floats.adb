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
   Rsqrt_Tab    : constant array (Natural range 0 .. 127) of Unsigned_64 :=
     [16#b451#,
      16#b2f0#,
      16#b196#,
      16#b044#,
      16#aef9#,
      16#adb6#,
      16#ac79#,
      16#ab43#,
      16#aa14#,
      16#a8eb#,
      16#a7c8#,
      16#a6aa#,
      16#a592#,
      16#a480#,
      16#a373#,
      16#a26b#,
      16#a168#,
      16#a06a#,
      16#9f70#,
      16#9e7b#,
      16#9d8a#,
      16#9c9d#,
      16#9bb5#,
      16#9ad1#,
      16#99f0#,
      16#9913#,
      16#983a#,
      16#9765#,
      16#9693#,
      16#95c4#,
      16#94f8#,
      16#9430#,
      16#936b#,
      16#92a9#,
      16#91ea#,
      16#912e#,
      16#9075#,
      16#8fbe#,
      16#8f0a#,
      16#8e59#,
      16#8daa#,
      16#8cfe#,
      16#8c54#,
      16#8bac#,
      16#8b07#,
      16#8a64#,
      16#89c4#,
      16#8925#,
      16#8889#,
      16#87ee#,
      16#8756#,
      16#86c0#,
      16#862b#,
      16#8599#,
      16#8508#,
      16#8479#,
      16#83ec#,
      16#8361#,
      16#82d8#,
      16#8250#,
      16#81c9#,
      16#8145#,
      16#80c2#,
      16#8040#,
      16#ff02#,
      16#fd0e#,
      16#fb25#,
      16#f947#,
      16#f773#,
      16#f5aa#,
      16#f3ea#,
      16#f234#,
      16#f087#,
      16#eee3#,
      16#ed47#,
      16#ebb3#,
      16#ea27#,
      16#e8a3#,
      16#e727#,
      16#e5b2#,
      16#e443#,
      16#e2dc#,
      16#e17a#,
      16#e020#,
      16#decb#,
      16#dd7d#,
      16#dc34#,
      16#daf1#,
      16#d9b3#,
      16#d87b#,
      16#d748#,
      16#d61a#,
      16#d4f1#,
      16#d3cd#,
      16#d2ad#,
      16#d192#,
      16#d07b#,
      16#cf69#,
      16#ce5b#,
      16#cd51#,
      16#cc4a#,
      16#cb48#,
      16#ca4a#,
      16#c94f#,
      16#c858#,
      16#c764#,
      16#c674#,
      16#c587#,
      16#c49d#,
      16#c3b7#,
      16#c2d4#,
      16#c1f4#,
      16#c116#,
      16#c03c#,
      16#bf65#,
      16#be90#,
      16#bdbe#,
      16#bcef#,
      16#bc23#,
      16#bb59#,
      16#ba91#,
      16#b9cc#,
      16#b90a#,
      16#b84a#,
      16#b78c#,
      16#b6d0#,
      16#b617#,
      16#b560#];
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
      R := Shift_Left (Rsqrt_Tab (Index), 16);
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
