with Ada.Text_IO;    use Ada.Text_IO;
with Ricemath_Beams; use Ricemath_Beams;
with Ricemath_Beams.Influence;
with Ricemath_Beams.Moving;
with Ricemath_Beams.Continuous;

procedure Beam_Example is
   package IL is new Ricemath_Beams.Influence (Long_Float);
   package Train is new Ricemath_Beams.Moving (Long_Float);
   package CB is new Ricemath_Beams.Continuous (Long_Float);
   package Numbers is new Ada.Text_IO.Float_IO (Long_Float);
   Spans    : constant CB.Span_Array :=
     [(Length => 4.0, W => 2.0, P => 0.0, A => 0.0)];
   function At_X (X, E, I : Long_Float) return CB.S.Response_Result is
   begin
      return CB.Continuous_At (Spans, 0, X, E, I);
   end At_X;
   procedure Show (Label : String; Value : Long_Float) is
   begin
      Put (Label & " = ");
      Numbers.Put (Value, Fore => 1, Aft => 3, Exp => 0);
      New_Line;
   end Show;
   Reaction : constant IL.Result := IL.Influence_Reaction_A (4.0, 2.0);
   Moving   : constant Train.Result :=
     Train.Moving_Max_Moment (4.0, [2.0], Train.Real_Array'(1 .. 0 => 0.0));
   Ends     : constant CB.Ends_Result := CB.Continuous_Span_Ends (Spans);
   Response : constant CB.S.Response_Result := At_X (2.0, 200.0, 1.0);
   Peak     : constant CB.S.Result :=
     CB.S.Search_Extremes (4.0, 200.0, 1.0, [], At_X'Access);
   Bad      : constant IL.Result := IL.Influence_Reaction_A (0.0, 2.0);
begin
   if not (Reaction.Success
           and Moving.Success
           and Ends.Success
           and Response.Success
           and Peak.Success)
     or else Bad.Success
   then
      raise Program_Error with "unexpected example result";
   end if;
   Show ("reaction per unit force", Reaction.Value);
   Show ("moving moment", Moving.Value.Value);
   Show ("left shear", Ends.Value (1).Shear_Left);
   Show ("midspan deflection", Response.Value.Deflection);
   Show ("peak moment", Peak.Value.Moment.Value);
   Put_Line (Error_Text (Bad.Fault));
end Beam_Example;
