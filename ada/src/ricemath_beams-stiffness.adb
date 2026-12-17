with Ricemath_Beams.Floats;

package body Ricemath_Beams.Stiffness is
   package F is new Ricemath_Beams.Floats (Real);
   package N renames Input_Text;
   use type T.Load_Kind;

   --  The order of the float operations is that of src/stiffness.rs and of
   --  the fixed-fixed case of src/superposition.rs.
   type Vector is array (0 .. 1) of Real;
   type Matrix is array (0 .. 1, 0 .. 1) of Real;
   type Held_Set is array (0 .. 1) of Boolean;
   Zero_Vector : constant Vector := [0.0, 0.0];
   Zero_Matrix : constant Matrix := [[0.0, 0.0], [0.0, 0.0]];

   --  Load sums: shear, moment, and the first two integrals of the moment.
   type Sums is array (0 .. 3) of Real;

   type Pair is record
      Left, Right : Vector;
   end record;
   type Pair_Array is array (Positive range <>) of Pair;

   function Mul (M : Matrix; V : Vector) return Vector
   is ([M (0, 0) * V (0) + M (0, 1) * V (1),
        M (1, 0) * V (0) + M (1, 1) * V (1)]);

   function Product (M, P : Matrix) return Matrix is
      C0 : constant Vector := Mul (M, [P (0, 0), P (1, 0)]);
      C1 : constant Vector := Mul (M, [P (0, 1), P (1, 1)]);
   begin
      return [[C0 (0), C1 (0)], [C0 (1), C1 (1)]];
   end Product;

   function Transpose (M : Matrix) return Matrix
   is ([[M (0, 0), M (1, 0)], [M (0, 1), M (1, 1)]]);

   --  Inverse of a positive definite matrix by elimination.
   function Inverse (M : Matrix) return Matrix is
      P : constant Real := 1.0 / M (0, 0);
      L : constant Real := M (1, 0) * P;
      Q : constant Real := 1.0 / (M (1, 1) - L * M (0, 1));
      U : constant Real := P * M (0, 1);
   begin
      return [[P + U * Q * L, -U * Q], [-Q * L, Q]];
   end Inverse;

   function Held (Support : Node_Support) return Held_Set
   is ([Support /= Free, Support = Fixed]);

   procedure Mask (M : in out Matrix; Rows, Cols : Held_Set) is
   begin
      for R in 0 .. 1 loop
         for C in 0 .. 1 loop
            if Rows (R) or else Cols (C) then
               M (R, C) := 0.0;
            end if;
         end loop;
      end loop;
   end Mask;

   --  Inverse of one node block; a held degree of freedom gives zero.
   function Pivot
     (Block : Matrix; R : in out Vector; Support : Node_Support) return Matrix
   is
      H : constant Held_Set := Held (Support);
      D : Matrix := Block;
   begin
      Mask (D, H, H);
      for K in 0 .. 1 loop
         if H (K) then
            D (K, K) := 1.0;
            R (K) := 0.0;
         end if;
      end loop;
      return Inverse (D);
   end Pivot;

   type Element is record
      Left, Cross, Right : Matrix;
   end record;

   function Element_Of (Sp : Span) return Element is
      L    : constant Real := Sp.Length;
      Unit : constant Real := Sp.E * (Sp.I / L);
      C    : constant Real := 4.0 * Unit;
      D    : constant Real := 2.0 * Unit;
      B    : constant Real := 6.0 * Unit / L;
      A    : constant Real := 12.0 * Unit / L / L;
   begin
      return
        (Left  => [[A, B], [B, C]],
         Cross => [[-A, B], [-B, D]],
         Right => [[A, -B], [-B, C]]);
   end Element_Of;

   function Load_Terms (Item : T.Load; X : Real) return Sums is
   begin
      case Item.Kind is
         when T.Point       =>
            if X < Item.Point_A then
               return [others => 0.0];
            end if;
            declare
               P : constant Real := Item.Point_P;
               U : constant Real := X - Item.Point_A;
            begin
               return [P, P * U, P * U * U / 2.0, P * U * U * U / 6.0];
            end;

         when T.Couple      =>
            if X < Item.Couple_A then
               return [others => 0.0];
            end if;
            declare
               M : constant Real := Item.Couple_M;
               U : constant Real := X - Item.Couple_A;
            begin
               return [0.0, -M, -M * U, -M * U * U / 2.0];
            end;

         when T.Distributed =>
            if X < Item.A1 then
               return [others => 0.0];
            end if;
            declare
               W1 : constant Real := Item.W1;
               C  : constant Real := Item.A2 - Item.A1;
               K  : constant Real := (Item.W2 - W1) / C;
               U  : constant Real := (if X <= Item.A2 then X - Item.A1 else C);
               V  : constant Real := W1 * U + K * U * U / 2.0;
               M  : constant Real := W1 * U * U / 2.0 + K * U * U * U / 6.0;
               Tt : constant Real :=
                 W1 * U * U * U / 6.0 + K * U * U * U * U / 24.0;
               D  : constant Real :=
                 W1 * U * U * U * U / 24.0 + K * U * U * U * U * U / 120.0;
               Z  : constant Real := X - Item.A2;
            begin
               if X <= Item.A2 then
                  return [V, M, Tt, D];
               end if;
               return
                 [V,
                  M + V * Z,
                  Tt + M * Z + V * Z * Z / 2.0,
                  D + Tt * Z + M * Z * Z / 2.0 + V * Z * Z * Z / 6.0];
            end;
      end case;
   end Load_Terms;

   function Load_Sums (Sp : Span; X : Real) return Sums is
      Out_S : Sums := [others => 0.0];
   begin
      if Sp.Loads /= null then
         for Item of Sp.Loads.all loop
            declare
               Term : constant Sums := Load_Terms (Item, X);
            begin
               for K in Sums'Range loop
                  Out_S (K) := Out_S (K) + Term (K);
               end loop;
            end;
         end loop;
      end if;
      return Out_S;
   end Load_Sums;

   function Finite4 (A, B, C, D : Real) return Boolean
   is (F.Is_Finite (A)
       and then F.Is_Finite (B)
       and then F.Is_Finite (C)
       and then F.Is_Finite (D));

   --  Reactions of the span with both ends fixed. Not checked for finiteness.
   function Fixed_End (Sp : Span) return T.Reactions is
      L     : constant Real := Sp.Length;
      Total : constant Sums := Load_Sums (Sp, L);
      Ra    : constant Real :=
        (6.0 * Total (2) * L - 12.0 * Total (3)) / (L * L * L);
      Ma    : constant Real := Total (2) / L - Ra * L / 2.0;
   begin
      return (Ra, Total (0) - Ra, Ma, Ma + Ra * L - Total (1));
   end Fixed_End;

   function Finite_Ends (R : T.Reactions) return Boolean
   is (Finite4 (R.Force_A, R.Force_B, R.Moment_A, R.Moment_B));

   function Position_Ok (A, Length : Real) return Boolean
   is (F.Is_Finite (A) and then A >= 0.0 and then A <= Length);

   function Load_Ok (Item : T.Load; Length : Real) return Boolean
   is (case Item.Kind is
         when T.Point       =>
           Position_Ok (Item.Point_A, Length)
           and then F.Is_Finite (Item.Point_P),
         when T.Couple      =>
           Position_Ok (Item.Couple_A, Length)
           and then F.Is_Finite (Item.Couple_M),
         when T.Distributed =>
           Position_Ok (Item.A1, Length)
           and then Position_Ok (Item.A2, Length)
           and then F.Is_Finite (Item.W1)
           and then F.Is_Finite (Item.W2)
           and then Item.A2 > Item.A1);

   function Positive_Ok (V : Real) return Boolean
   is (F.Is_Finite (V) and then V > 0.0);

   type Check_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            null;

         when False =>
            Fault : Error;
      end case;
   end record;

   function Check
     (Spans : Span_Array; Supports : Support_Array) return Check_Result
   is
      Fixed_Found : Boolean := False;
      Held_Count  : Natural := 0;
   begin
      if Spans'Length = 0 then
         return (False, Invalid (N.Spans'Access, N.Empty_Spans'Access));
      end if;
      for Sp of Spans loop
         if not (Positive_Ok (Sp.Length)
                 and then Positive_Ok (Sp.E)
                 and then Positive_Ok (Sp.I))
         then
            return (False, Invalid (N.Spans'Access, N.Positive_Value'Access));
         elsif Sp.Loads /= null
           and then not (for all Item of Sp.Loads.all =>
                           Load_Ok (Item, Sp.Length))
         then
            return (False, Invalid (N.Spans'Access, N.Bad_Load'Access));
         end if;
      end loop;
      if Supports'Length /= Spans'Length + 1 then
         return
           (False,
            Mismatch (N.Supports'Access, Spans'Length + 1, Supports'Length));
      end if;
      for Support of Supports loop
         Fixed_Found := Fixed_Found or else Support = Fixed;
         if Support /= Free then
            Held_Count := Held_Count + 1;
         end if;
      end loop;
      if Fixed_Found or else Held_Count >= 2 then
         return (Ok => True);
      end if;
      return (False, Invalid (N.Supports'Access, N.Mechanism'Access));
   end Check;

   --  Block Thomas solution for the node displacements of each span.
   procedure Displacements
     (Spans    : Span_Array;
      Supports : Support_Array;
      Nodes    : out Pair_Array;
      Ok       : out Boolean)
   is
      Count : constant Natural := Spans'Length;
      type Row is record
         Inv : Matrix;
         R   : Vector;
         K12 : Matrix;
      end record;
      Rows  : array (1 .. Count) of Row :=
        [others => (Zero_Matrix, Zero_Vector, Zero_Matrix)];
      Carry : Matrix := Zero_Matrix;
      Rhs   : Vector := Zero_Vector;
   begin
      Nodes := [others => (Zero_Vector, Zero_Vector)];
      Ok := False;
      for Q in 1 .. Count loop
         declare
            Sp    : constant Span := Spans (Spans'First + Q - 1);
            Left  : constant Node_Support := Supports (Supports'First + Q - 1);
            Right : constant Node_Support := Supports (Supports'First + Q);
            K     : constant Element := Element_Of (Sp);
            Ends  : constant T.Reactions := Fixed_End (Sp);
            K12   : Matrix := K.Cross;
            D     : Matrix := Carry;
            R     : Vector :=
              [Rhs (0) - Ends.Force_A, Rhs (1) + Ends.Moment_A];
            Inv   : Matrix;
            G, U  : Matrix;
            Y     : Vector;
         begin
            if not Finite_Ends (Ends) then
               return;
            end if;
            for A in 0 .. 1 loop
               for B in 0 .. 1 loop
                  D (A, B) := D (A, B) + K.Left (A, B);
               end loop;
            end loop;
            Inv := Pivot (D, R, Left);
            Mask (K12, Held (Left), Held (Right));
            G := Product (Transpose (K12), Inv);
            U := Product (G, K12);
            for A in 0 .. 1 loop
               for B in 0 .. 1 loop
                  Carry (A, B) := K.Right (A, B) - U (A, B);
               end loop;
            end loop;
            Y := Mul (G, R);
            Rhs := [-Ends.Force_B - Y (0), -Ends.Moment_B - Y (1)];
            Rows (Q) := (Inv, R, K12);
         end;
      end loop;
      declare
         Inv  : constant Matrix :=
           Pivot (Carry, Rhs, Supports (Supports'Last));
         Next : Vector := Mul (Inv, Rhs);
      begin
         for Q in reverse 1 .. Count loop
            declare
               U    : constant Vector := Mul (Rows (Q).K12, Next);
               Here : constant Vector :=
                 Mul
                   (Rows (Q).Inv,
                    [Rows (Q).R (0) - U (0), Rows (Q).R (1) - U (1)]);
            begin
               Nodes (Nodes'First + Q - 1) := (Here, Next);
               Next := Here;
            end;
         end loop;
      end;
      Ok := True;
   end Displacements;

   --  The span ends from the node displacements.
   procedure Solution
     (Sp : Span; Node : Pair; Result : out Span_Solution; Ok : out Boolean)
   is
      K     : constant Element := Element_Of (Sp);
      A     : constant Vector := Mul (K.Left, Node.Left);
      B     : constant Vector := Mul (K.Cross, Node.Right);
      C     : constant Vector := Mul (Transpose (K.Cross), Node.Left);
      D     : constant Vector := Mul (K.Right, Node.Right);
      Shear : constant Real := A (0) + B (0);
      Fe    : constant T.Reactions := Fixed_End (Sp);
      Ends  : constant T.Reactions :=
        (Fe.Force_A + Shear,
         Fe.Force_B - Shear,
         Fe.Moment_A - (A (1) + B (1)),
         Fe.Moment_B + (C (1) + D (1)));
   begin
      Result :=
        (Ends, Node.Left (0), Node.Left (1), Node.Right (0), Node.Right (1));
      Ok :=
        Finite_Ends (Fe)
        and then Finite_Ends (Ends)
        and then Finite4
                   (Node.Left (0),
                    Node.Left (1),
                    Node.Right (0),
                    Node.Right (1));
   end Solution;

   function No_Result return Error
   is (No_Value_Error (N.Nonfinite_Result'Access));

   function Stiffness_Solve
     (Spans : Span_Array; Supports : Support_Array) return Solve_Result
   is
      Checked : constant Check_Result := Check (Spans, Supports);
      Count   : constant Natural := Spans'Length;
   begin
      if not Checked.Ok then
         return (False, 0, Checked.Fault);
      end if;
      declare
         Nodes  : Pair_Array (1 .. Count);
         Values : Solution_Array (1 .. Count);
         Ok     : Boolean;
      begin
         Displacements (Spans, Supports, Nodes, Ok);
         if not Ok then
            return (False, 0, No_Result);
         end if;
         for Q in 1 .. Count loop
            Solution (Spans (Spans'First + Q - 1), Nodes (Q), Values (Q), Ok);
            if not Ok then
               return (False, 0, No_Result);
            end if;
         end loop;
         return (True, Count, Values);
      end;
   end Stiffness_Solve;

   function Stiffness_At
     (Spans : Span_Array; Supports : Support_Array; Index : Natural; X : Real)
      return S.Response_Result
   is
      Checked : constant Check_Result := Check (Spans, Supports);
   begin
      if not Checked.Ok then
         return (False, Checked.Fault);
      elsif Index >= Spans'Length then
         return (False, Invalid (N.Span'Access, N.Span_Count'Access));
      elsif not Position_Ok (X, Spans (Spans'First + Index).Length) then
         return (False, Invalid (N.X'Access, N.Position'Access));
      end if;
      declare
         Sp     : constant Span := Spans (Spans'First + Index);
         Nodes  : Pair_Array (1 .. Spans'Length);
         Solved : Span_Solution;
         Ok     : Boolean;
      begin
         Displacements (Spans, Supports, Nodes, Ok);
         if not Ok then
            return (False, No_Result);
         end if;
         Solution (Sp, Nodes (Index + 1), Solved, Ok);
         if not Ok then
            return (False, No_Result);
         end if;
         declare
            Fe     : constant T.Reactions := Fixed_End (Sp);
            Part   : constant Sums := Load_Sums (Sp, X);
            Ra     : constant Real := Fe.Force_A;
            Ma     : constant Real := Fe.Moment_A;
            T0     : constant Real := 0.0;
            --  The fixed-fixed response of the loads.
            Base_V : constant Real := Ra - Part (0);
            Base_M : constant Real := Ma + Ra * X - Part (1);
            Base_T : constant Real :=
              (T0 + Ma * X + Ra * X * X / 2.0 - Part (2)) / Sp.E / Sp.I;
            Base_D : constant Real :=
              (T0 * X + Ma * X * X / 2.0 + Ra * X * X * X / 6.0 - Part (3))
              / Sp.E
              / Sp.I;
            --  The cubic of the node displacements.
            Shear  : constant Real := Solved.Ends.Force_A - Ra;
            Moment : constant Real := Solved.Ends.Moment_A - Ma;
            V1     : constant Real := Solved.Deflection_A;
            T1     : constant Real := Solved.Slope_A;
            V2     : constant Real := Solved.Deflection_B;
            T2     : constant Real := Solved.Slope_B;
            L      : constant Real := Sp.Length;
            R      : constant Real := X / L;
            Q      : constant Real := 1.0 - R;
            Defl   : constant Real :=
              V1
              * Q
              * Q
              * (1.0 + 2.0 * R)
              + T1 * L * R * Q * Q
              + V2 * R * R * (3.0 - 2.0 * R)
              - T2 * L * R * R * Q;
            Slope  : constant Real :=
              6.0
              * R
              * Q
              * ((V2 - V1) / L)
              + T1 * Q * (1.0 - 3.0 * R)
              - T2 * R * (2.0 - 3.0 * R);
            Total  : constant T.Response :=
              (Base_V + Shear,
               Base_M + Moment + Shear * X,
               Base_T + Slope,
               Base_D + Defl);
         begin
            if Finite4 (Base_V, Base_M, Base_T, Base_D)
              and then Finite4
                         (Total.Shear,
                          Total.Moment,
                          Total.Slope,
                          Total.Deflection)
            then
               return (True, Total);
            end if;
            return (False, No_Result);
         end;
      end;
   end Stiffness_At;
end Ricemath_Beams.Stiffness;
