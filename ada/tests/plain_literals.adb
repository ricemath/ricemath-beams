with Ada.Text_IO;
with Ricemath_Beams.Influence;

procedure Plain_Literals is
   package B is new Ricemath_Beams.Influence (Long_Float);
   use B;
   R : Uncertain_Result;
begin
   --  These calls deliberately use plain literals and no qualified expressions.
   pragma Assert (Influence_Reaction_A (4.0, 2.0).Success);
   pragma Assert (Influence_Reaction_B (4.0, 2.0).Success);
   pragma Assert (Influence_Shear (4.0, 1.0, 2.0).Success);
   pragma Assert (Influence_Moment (4.0, 1.0, 2.0).Success);
   pragma Assert (Influence_Deflection (4.0, 1.0, 2.0, 21.0, 3.0).Success);
   pragma Assert (Influence_Slope (4.0, 1.0, 2.0, 21.0, 3.0).Success);
   --  This program links without C; a measured call reports the missing library.
   R := Influence_Reaction_A ((4.0, 0.01), (2.0, 0.01));
   pragma Assert (not R.Success);
   Ada.Text_IO.Put_Line ("Ada plain literals passed without C");
end Plain_Literals;
