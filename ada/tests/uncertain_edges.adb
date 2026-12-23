with Interfaces;
with Ricemath_Beams.Floats;
with Ada.Text_IO;
with Ricemath_Beams.Influence;

procedure Uncertain_Edges is
   package B is new Ricemath_Beams.Influence (Long_Float);
   use B;
   package F is new Ricemath_Beams.Floats (Long_Float);
   package Single is new Ricemath_Beams.Influence (Float);
   type Bit_Patterns is array (Positive range <>) of Interfaces.Unsigned_64;
   Invalid_Deviations : constant Bit_Patterns :=
     [16#7FF0_0000_0000_0000#, 16#7FF8_0000_0000_0000#];
   S                  : Single.Uncertain_Result;
   P                  : constant Result := Influence_Moment (4.0, 1.0, 2.0);
   R                  : Uncertain_Result;
begin
   pragma Assert (P.Success and then P.Value = 0.5);
   R :=
     Influence_Moment
       (Measured'(4.0, 0.0), Measured'(1.0, 0.0), Measured'(2.0, 0.0));
   pragma Assert (R.Success and then R.Std_Dev = 0.0);
   R := Influence_Reaction_A (Measured'(4.0, 0.0), Measured'(0.01, 0.01));
   pragma Assert (R.Success and then R.Note mod 256 = 1);
   pragma Assert (Value (R) > 0.0 and then Image (R)'Length > 0);
   pragma Assert (R.Note_Input.all = "load_x");
   R :=
     Influence_Moment
       (Measured'(4.0, 0.0), Measured'(2.0, 0.01), Measured'(2.0, 0.0));
   pragma Assert (R.Success and then R.Note mod 256 = 1);
   R :=
     Influence_Shear
       (Measured'(4.0, 0.0), Measured'(2.0, 0.01), Measured'(2.0, 0.0));
   pragma Assert (not R.Success);
   begin
      Ada.Text_IO.Put_Line (Long_Float'Image (Value (R)));
      raise Program_Error with "unavailable value was readable";
   exception
      when Unavailable_Error =>
         null;
   end;
   R := Influence_Reaction_A (Measured'(4.0, -1.0), Measured'(2.0, 0.0));
   pragma Assert (not R.Success and then R.Fault.Name.all = "std_dev");
   R := Influence_Reaction_A (Measured'(-4.0, 0.0), Measured'(2.0, 0.0));
   pragma Assert (not R.Success and then R.Fault.Name.all = "span");
   for Bits of Invalid_Deviations loop
      R := Influence_Reaction_A ((4.0, F.From_Bits (Bits)), (2.0, 0.0));
      pragma Assert (not R.Success and then R.Fault.Name.all = "std_dev");
   end loop;
   R :=
     Influence_Reaction_A ((4.0, 0.01), (2.0, 0.01), [[1.0, 2.0], [2.0, 1.0]]);
   pragma Assert (not R.Success and then R.Fault.Name.all = "corr");
   S := Single.Influence_Reaction_A ((4.0, 0.001), (2.0, 0.002));
   pragma Assert (S.Success and then S.Std_Dev > 0.0);
   Ada.Text_IO.Put_Line ("Ada uncertainty edges passed");
end Uncertain_Edges;
