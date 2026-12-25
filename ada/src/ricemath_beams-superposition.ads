with Ricemath_Beams.Search;

--  One span with several loads, by superposition: a port of the Rust type
--  LoadedBeam (src/superposition.rs) and of the C functions
--  rm_beams_loaded_reactions, rm_beams_loaded_at and rm_beams_loaded_extremes.
--  Units: any consistent set. Fixed-free and fixed-simple have the fixed end
--  at the left.

generic
   type Real is digits <>;
package Ricemath_Beams.Superposition is
   pragma SPARK_Mode (Off); --  IEEE float arithmetic is not in SPARK.
   package S is new Ricemath_Beams.Search (Real);
   package T renames S.T;

   type Load_Array is array (Positive range <>) of T.Load;

   type Reactions_Result (Success : Boolean := False) is record
      case Success is
         when True =>
            Value : T.Reactions;

         when False =>
            Fault : Error;
      end case;
   end record;

   --  Errors, in order: Invalid_Input "length" (not finite or not above 0);
   --  Invalid_Input "loads" (a position outside 0 .. Length, a value that is
   --  not finite, or a distributed load with A2 not above A1); No_Value.
   function Loaded_Reactions
     (Length : Real; Supports : T.Supports; Loads : Load_Array)
      return Reactions_Result;

   --  Errors: as Loaded_Reactions, then Invalid_Input "x", "e", "i"; No_Value.
   function Loaded_At
     (Length : Real;
      Supports : T.Supports;
      Loads    : Load_Array;
      X, E, I  : Real) return S.Response_Result;

   --  The largest moment and deflection, found by the bounded search of the
   --  package Search; each couple position is a search point. Errors: as
   --  Loaded_Reactions, then Invalid_Input "e", "i"; No_Value.
   function Loaded_Extremes
     (Length : Real; Supports : T.Supports; Loads : Load_Array; E, I : Real)
      return S.Result;
end Ricemath_Beams.Superposition;
