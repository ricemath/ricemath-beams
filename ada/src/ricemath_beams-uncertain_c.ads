with Interfaces.C.Strings;
with System;

private package Ricemath_Beams.Uncertain_C is
   C_Required_Text  : aliased constant String :=
     "measured calls require the C library";
   Std_Text         : aliased constant String := "std_dev";
   Corr_Text        : aliased constant String := "corr";
   Bad_Uncertainty  : aliased constant String := "invalid uncertainty";
   Unavailable_Text : aliased constant String :=
     "uncertain output unavailable";
   type C_Function is
     access function
       (V, U, Corr, Ov, Ou, Note, Grad, Fault : System.Address)
        return Interfaces.C.int
   with Convention => C;
   type Detail is record
      Code, Flags                 : Interfaces.C.int;
      Expected, Found, Index      : Interfaces.Integer_64;
      Expected_Value, Found_Value : Interfaces.C.double;
      Field                       : Interfaces.C.char_array (1 .. 32);
      Reason                      : Interfaces.C.char_array (1 .. 128);
   end record
   with Convention => C;
   type Notes is array (Positive range 1 .. 1) of Interfaces.C.int
   with Convention => C;
   --  BEGIN GENERATED ADA_BINDING_2
   type Values_D is array (Positive range <>) of Interfaces.C.double
         with Convention => C;
       function C_Reaction_A_D
         (V, U, Corr, Ov, Ou, Note, Grad, Fault : System.Address)
          return Interfaces.C.int
         with Import, Convention => C, External_Name => "rm_beams_influence_reaction_a_propagate";
       pragma Weak_External (C_Reaction_A_D);
       function C_Reaction_B_D
         (V, U, Corr, Ov, Ou, Note, Grad, Fault : System.Address)
          return Interfaces.C.int
         with Import, Convention => C, External_Name => "rm_beams_influence_reaction_b_propagate";
       pragma Weak_External (C_Reaction_B_D);
       function C_Shear_D
         (V, U, Corr, Ov, Ou, Note, Grad, Fault : System.Address)
          return Interfaces.C.int
         with Import, Convention => C, External_Name => "rm_beams_influence_shear_propagate";
       pragma Weak_External (C_Shear_D);
       function C_Moment_D
         (V, U, Corr, Ov, Ou, Note, Grad, Fault : System.Address)
          return Interfaces.C.int
         with Import, Convention => C, External_Name => "rm_beams_influence_moment_propagate";
       pragma Weak_External (C_Moment_D);
       function C_Deflection_D
         (V, U, Corr, Ov, Ou, Note, Grad, Fault : System.Address)
          return Interfaces.C.int
         with Import, Convention => C, External_Name => "rm_beams_influence_deflection_propagate";
       pragma Weak_External (C_Deflection_D);
       function C_Slope_D
         (V, U, Corr, Ov, Ou, Note, Grad, Fault : System.Address)
          return Interfaces.C.int
         with Import, Convention => C, External_Name => "rm_beams_influence_slope_propagate";
       pragma Weak_External (C_Slope_D);
       type Values_S is array (Positive range <>) of Interfaces.C.C_float
         with Convention => C;
       function C_Reaction_A_S
         (V, U, Corr, Ov, Ou, Note, Grad, Fault : System.Address)
          return Interfaces.C.int
         with Import, Convention => C, External_Name => "rm_beams_influence_reaction_a_f32_propagate";
       pragma Weak_External (C_Reaction_A_S);
       function C_Reaction_B_S
         (V, U, Corr, Ov, Ou, Note, Grad, Fault : System.Address)
          return Interfaces.C.int
         with Import, Convention => C, External_Name => "rm_beams_influence_reaction_b_f32_propagate";
       pragma Weak_External (C_Reaction_B_S);
       function C_Shear_S
         (V, U, Corr, Ov, Ou, Note, Grad, Fault : System.Address)
          return Interfaces.C.int
         with Import, Convention => C, External_Name => "rm_beams_influence_shear_f32_propagate";
       pragma Weak_External (C_Shear_S);
       function C_Moment_S
         (V, U, Corr, Ov, Ou, Note, Grad, Fault : System.Address)
          return Interfaces.C.int
         with Import, Convention => C, External_Name => "rm_beams_influence_moment_f32_propagate";
       pragma Weak_External (C_Moment_S);
       function C_Deflection_S
         (V, U, Corr, Ov, Ou, Note, Grad, Fault : System.Address)
          return Interfaces.C.int
         with Import, Convention => C, External_Name => "rm_beams_influence_deflection_f32_propagate";
       pragma Weak_External (C_Deflection_S);
       function C_Slope_S
         (V, U, Corr, Ov, Ou, Note, Grad, Fault : System.Address)
          return Interfaces.C.int
         with Import, Convention => C, External_Name => "rm_beams_influence_slope_f32_propagate";
       pragma Weak_External (C_Slope_S);
       --  END GENERATED ADA_BINDING_2
   function C_Note_Text
     (Note : Interfaces.C.int) return Interfaces.C.Strings.chars_ptr
   with Import, Convention => C, External_Name => "rm_beams_note_text";
   pragma Weak_External (C_Note_Text);
end Ricemath_Beams.Uncertain_C;
