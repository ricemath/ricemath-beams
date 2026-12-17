with Ricemath_Beams.Search;

--  Continuous Euler-Bernoulli beams by the general (direct) stiffness method,
--  textbook theory: a port of the Rust module stiffness. N spans lie in a
--  line; each of the N + 1 nodes is free, pinned or fixed. The sign rules are
--  those of the Rust crate. Units: any consistent set.

generic
   type Real is digits <>;
package Ricemath_Beams.Stiffness is
   pragma SPARK_Mode (Off); --  IEEE float arithmetic is not in SPARK.
   package S is new Ricemath_Beams.Search (Real);
   package T renames S.T;

   --  Free: no support. Pinned: deflection 0. Fixed: deflection and slope 0.
   type Node_Support is (Free, Pinned, Fixed);
   type Support_Array is array (Positive range <>) of Node_Support;
   type Load_Array is array (Positive range <>) of T.Load;

   --  Loads are from the left node of the span; null means no load. Make the
   --  value with "new", or with 'Access of an aliased constant that is not
   --  nested deeper than the instance of this package.
   type Load_Ref is access constant Load_Array;
   type Span is record
      Length, E, I : Real;
      Loads        : Load_Ref;
   end record;
   type Span_Array is array (Positive range <>) of Span;

   --  Forces and bending moments at the ends, and the node displacements.
   type Span_Solution is record
      Ends                  : T.Reactions;
      Deflection_A, Slope_A : Real;
      Deflection_B, Slope_B : Real;
   end record;
   type Solution_Array is array (Positive range <>) of Span_Solution;

   type Solve_Result
     (Success : Boolean;
      Count   : Natural)
   is record
      case Success is
         when True =>
            Value : Solution_Array (1 .. Count);

         when False =>
            Fault : Error;
      end case;
   end record;

   --  Errors, in order: Invalid_Input "spans" (no span; Length, E or I not
   --  above 0; a load not valid); Length_Mismatch "supports" (not N + 1
   --  entries); Invalid_Input "supports" (mechanism); No_Value.
   function Stiffness_Solve
     (Spans : Span_Array; Supports : Support_Array) return Solve_Result;

   --  Shear, moment, slope and deflection at X from the left node of the
   --  zero-based span Index. Errors: as Stiffness_Solve, then Invalid_Input
   --  "span" or "x"; No_Value.
   function Stiffness_At
     (Spans : Span_Array; Supports : Support_Array; Index : Natural; X : Real)
      return S.Response_Result;
end Ricemath_Beams.Stiffness;
