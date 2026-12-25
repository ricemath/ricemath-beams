--  Closed-form beam formulas: a port of the Rust crate ricemath-beams.

package Ricemath_Beams is
   --  The access type holds string literals; this unit is not SPARK.
   pragma SPARK_Mode (Off);

   Version : constant String := "0.1.2";

   type Error_Kind is (Invalid_Input, Length_Mismatch, No_Value);

   type Text is access constant String;

   --  An error is a value, not an exception. It has one record per Rust variant.
   type Error (Kind : Error_Kind := Invalid_Input) is record
      case Kind is
         when Invalid_Input =>
            Name   : Text;
            Reason : Text;

         when Length_Mismatch =>
            Slice_Name : Text;
            Expected   : Natural;
            Found      : Natural;

         when No_Value =>
            No_Value_Reason : Text;
      end case;
   end record;

   function Invalid (Name, Reason : Text) return Error;
   function Mismatch (Name : Text; Expected, Found : Natural) return Error;
   function No_Value_Error (Reason : Text) return Error;

   --  The text of the Rust Display of the error.
   function Error_Text (E : Error) return String;

   --  The public structs and enums of src/types.rs, generic over the float type.
   generic
      type Real is digits <>;
   package Types is

      type Response is record
         Shear, Moment, Slope, Deflection : Real;
      end record;

      type Reactions is record
         Force_A, Force_B, Moment_A, Moment_B : Real;
      end record;

      type Extreme is record
         Value, X : Real;
      end record;

      type Extremes is record
         Moment, Deflection : Extreme;
      end record;

      type Supports is (Simple_Simple, Fixed_Free, Fixed_Fixed, Fixed_Simple);

      type Load_Kind is (Point, Couple, Distributed);

      type Load (Kind : Load_Kind := Point) is record
         case Kind is
            when Point =>
               Point_A, Point_P : Real;

            when Couple =>
               Couple_A, Couple_M : Real;

            when Distributed =>
               A1, A2, W1, W2 : Real;
         end case;
      end record;

      type Moving_Moment is record
         Value, Section, Front : Real;
      end record;

      type Span_Load is record
         Length, W, P, A : Real;
      end record;

      type Span_Ends is record
         Moment_Left, Moment_Right, Shear_Left, Shear_Right : Real;
      end record;
   end Types;

   package Single is new Types (Float);
   package Double is new Types (Long_Float);
private
   package Input_Text is
      Span             : aliased constant String := "span";
      Section          : aliased constant String := "section";
      Load_X           : aliased constant String := "load_x";
      E                : aliased constant String := "e";
      I                : aliased constant String := "i";
      Couples          : aliased constant String := "couples";
      Axles            : aliased constant String := "axles";
      Spacings         : aliased constant String := "spacings";
      Positive_Value   : aliased constant String :=
        "must be finite and greater than 0";
      Nonnegative      : aliased constant String :=
        "must be finite and at least 0";
      Position         : aliased constant String :=
        "must be finite and inside the beam";
      Empty_Train      : aliased constant String :=
        "must contain at least one axle";
      Spans            : aliased constant String := "spans";
      X                : aliased constant String := "x";
      Finite_Value     : aliased constant String := "must be finite";
      Empty_Spans      : aliased constant String :=
        "must contain at least one span";
      Span_Count       : aliased constant String :=
        "must be less than the span count";
      Bad_Span_End     : aliased constant String :=
        "nonfinite span end result";
      Nonfinite_Result : aliased constant String :=
        "a result is not finite in the type";
      Supports         : aliased constant String := "supports";
      Length           : aliased constant String := "length";
      Loads            : aliased constant String := "loads";
      Load_Order       : aliased constant String :=
        "a2 must be greater than a1";
      Bad_Load         : aliased constant String := "a load is not valid";
      Mechanism        : aliased constant String :=
        "the beam is a mechanism: fix one node or support two nodes";
   end Input_Text;
end Ricemath_Beams;
