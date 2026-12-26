with AUnit.Assertions;
with AUnit.Test_Cases;
with Fixture_Replay;
with Ricemath_Beams; use Ricemath_Beams;
with Ricemath_Beams.Superposition;

procedure Superposition_Tests (Test : in out AUnit.Test_Cases.Test_Case'Class)
is
   pragma Unreferenced (Test);
   package B is new Ricemath_Beams.Superposition (Long_Float);
   use Fixture_Replay;

   procedure Check (Ok : Boolean; Text : String) is
   begin
      AUnit.Assertions.Assert (Ok, Text);
   end Check;

   function Tag (E : Error) return String
   is (case E.Kind is
         when Invalid_Input   => "InvalidInput:" & E.Name.all,
         when Length_Mismatch => "LengthMismatch:" & E.Slice_Name.all,
         when No_Value        => "NoValue");

   --  Loads of a row: n, then kind and four numbers for each load.
   function Loads_Of (V : Values.Vector; First : Positive) return B.Load_Array
   is
      Count : constant Natural := Natural (V.Element (First));
      Out_L : B.Load_Array (1 .. Count);
   begin
      for K in 1 .. Count loop
         declare
            Base : constant Positive := First + 1 + (K - 1) * 5;
            Kind : constant Natural := Natural (V.Element (Base));
         begin
            Out_L (K) :=
              (case Kind is
                 when 0      =>
                   (B.T.Point, V.Element (Base + 1), V.Element (Base + 2)),
                 when 1      =>
                   (B.T.Couple, V.Element (Base + 1), V.Element (Base + 2)),
                 when others =>
                   (B.T.Distributed,
                    V.Element (Base + 1),
                    V.Element (Base + 2),
                    V.Element (Base + 3),
                    V.Element (Base + 4)));
         end;
      end loop;
      return Out_L;
   end Loads_Of;

   Data   : constant Rows.Vector := Read ("tests/fixtures/beams.tsv");
   Counts : Natural := 0;
   Errors : Natural := 0;
begin
   for R of Data loop
      declare
         Name     : constant String := Image (R.Function_Name);
         What     : constant String := Image (R.What);
         Has_Kind : constant Boolean := Name = "loaded_beam_supports";
      begin
         if Name = "loaded_beam" or else Has_Kind then
            declare
               First    : constant Positive := (if Has_Kind then 2 else 1);
               Supports : constant B.T.Supports :=
                 (if Has_Kind
                  then B.T.Supports'Val (Natural (R.Ctor.Element (1)))
                  else B.T.Simple_Simple);
               Length   : constant Long_Float := R.Ctor.Element (First);
               Loads    : constant B.Load_Array :=
                 Loads_Of (R.Ctor, First + 1);
               Got      : Values.Vector;
               Fault    : Error := Invalid (null, null);
               Failed   : Boolean := False;
            begin
               if What = "new" then
                  declare
                     Res : constant B.Reactions_Result :=
                       B.Loaded_Reactions (Length, Supports, Loads);
                  begin
                     Failed := not Res.Success;
                     if Failed then
                        Fault := Res.Fault;
                     end if;
                  end;
               elsif What = "reactions" then
                  declare
                     Res : constant B.Reactions_Result :=
                       B.Loaded_Reactions (Length, Supports, Loads);
                  begin
                     Failed := not Res.Success;
                     if Failed then
                        Fault := Res.Fault;
                     else
                        Got.Append (Res.Value.Force_A);
                        Got.Append (Res.Value.Force_B);
                        Got.Append (Res.Value.Moment_A);
                        Got.Append (Res.Value.Moment_B);
                     end if;
                  end;
               elsif What = "at" then
                  declare
                     Res : constant B.S.Response_Result :=
                       B.Loaded_At
                         (Length,
                          Supports,
                          Loads,
                          R.Call.Element (1),
                          R.Call.Element (2),
                          R.Call.Element (3));
                  begin
                     Failed := not Res.Success;
                     if Failed then
                        Fault := Res.Fault;
                     else
                        Got.Append (Res.Value.Shear);
                        Got.Append (Res.Value.Moment);
                        Got.Append (Res.Value.Slope);
                        Got.Append (Res.Value.Deflection);
                     end if;
                  end;
               else
                  declare
                     Res : constant B.S.Result :=
                       B.Loaded_Extremes
                         (Length,
                          Supports,
                          Loads,
                          R.Call.Element (1),
                          R.Call.Element (2));
                  begin
                     Failed := not Res.Success;
                     if Failed then
                        Fault := Res.Fault;
                     else
                        Got.Append (Res.Value.Moment.Value);
                        Got.Append (Res.Value.Moment.X);
                        Got.Append (Res.Value.Deflection.Value);
                        Got.Append (Res.Value.Deflection.X);
                     end if;
                  end;
               end if;
               Check
                 (Replay
                    (R, Got, (if Failed then Tag (Fault) else ""), 2.0**(-52)),
                  Name & " " & What & " line" & R.Line'Image);
               Counts := Counts + 1;
               if Failed then
                  Errors := Errors + 1;
               end if;
            end;
         end if;
      end;
   end loop;
   --  Given the rows of the reference file, when each is replayed, then all
   --  agree, and at least one row is an invalid input.
   Check (Counts > 50 and then Errors > 0, "rows replayed");
   --  Given a bad length, when called, then the error names length.
   declare
      R : constant B.Reactions_Result :=
        B.Loaded_Reactions (-1.0, B.T.Simple_Simple, []);
   begin
      Check
        (not R.Success and then Tag (R.Fault) = "InvalidInput:length",
         "length");
   end;
end Superposition_Tests;
