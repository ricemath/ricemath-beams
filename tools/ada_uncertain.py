"""Generate Ada influence overloads; native forward derivatives follow the checked formulas."""

from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
ARGS = {
    "Reaction_A": ["Span", "Load_X"],
    "Reaction_B": ["Span", "Load_X"],
    "Shear": ["Span", "Section", "Load_X"],
    "Moment": ["Span", "Section", "Load_X"],
    "Deflection": ["Span", "Section", "Load_X", "E", "I"],
    "Slope": ["Span", "Section", "Load_X", "E", "I"],
}
SPEC = """   --  Optional measured inputs; plain literal calls keep their original overload.
   type Measured is record
      Value, Std_Dev : Real;
   end record;
   type Gradient_Vector is array (Positive range 1 .. 5) of Real;
   type Correlation_Matrix is
     array (Positive range <>, Positive range <>) of Real;
   type Nominal_Value is private;
   type Uncertain_Result (Success : Boolean := False) is record
      case Success is
         when True =>
            Nominal : Nominal_Value;
            Std_Dev : Real;
            Gradient : Gradient_Vector;
            Note : Integer;
            Note_Input : Text;
         when False =>
            Fault : Error;
      end case;
   end record;
   Unavailable_Error : exception;
   function Value (Item : Uncertain_Result) return Real;
   function Image (Item : Uncertain_Result) return String;
"""
for name, args in ARGS.items():
    SPEC += (
        f"   function Influence_{name}\n     ("
        + ", ".join(args)
        + """ : Measured;
      Correlation : Correlation_Matrix := [1 .. 0 => [1 .. 0 => 0.0]])
      return Uncertain_Result;
"""
    )
p = ROOT / "ada/src/ricemath_beams-influence.ads"
s = p.read_text()
s = (
    s[: s.index("   --  Optional measured inputs")]
    if "   --  Optional measured inputs" in s
    else s[: s.index("private")]
)
s += (
    SPEC + "private\n"
    "   type Nominal_Value is record\n"
    "      Number : Real;\n      Available : Boolean;\n   end record;\n"
    "   package F is new Ricemath_Beams.Floats (Real);\n"
    "end Ricemath_Beams.Influence;\n"
)
p.write_text(s)
BODY = """   --  Forward derivatives in Ada keep every input in each branch together.
   type Jet is record
      V : Real;
      G : Gradient_Vector;
   end record;
   function "+" (A, B : Jet) return Jet is
     ((A.V + B.V, A.G + B.G));
"""
# Ada arrays have no arithmetic operators: explicit vector loops.
BODY = """   type Jet is record
      V : Real;
      G : Gradient_Vector;
   end record;
"""
for op, value, derivative in (
    ("+", "A.V + B.V", "A.G (J) + B.G (J)"),
    ("-", "A.V - B.V", "A.G (J) - B.G (J)"),
    ("*", "A.V * B.V", "A.G (J) * B.V + A.V * B.G (J)"),
    ("/", "A.V / B.V", "(A.G (J) - R.V * B.G (J)) / B.V"),
):
    BODY += f"""   function "{op}" (A, B : Jet) return Jet is
      R : Jet := ({value}, [others => 0.0]);
   begin
      for J in R.G'Range loop
         R.G (J) := {derivative};
      end loop;
      return R;
   end "{op}";
"""
BODY += """   function Native_Gradient (Op : Kind; Args : Gradient_Vector)
      return Gradient_Vector
   is
      type Jet_Array is array (Positive range 1 .. 5) of Jet;
      Inputs : Jet_Array;
      L, X, A, E, I, U, V, Xi, D, Y : Jet;
      One : constant Jet := (1.0, [others => 0.0]);
      Two : constant Jet := (2.0, [others => 0.0]);
      Three : constant Jet := (3.0, [others => 0.0]);
      Six : constant Jet := (6.0, [others => 0.0]);
      Zero : constant Jet := (0.0, [others => 0.0]);
   begin
      for J in Inputs'Range loop
         Inputs (J) := (Args (J), [others => 0.0]);
         Inputs (J).G (J) := 1.0;
      end loop;
      L := Inputs (1);
      if Op in Reaction_A | Reaction_B then
         A := Inputs (2);
         Y := (if Op = Reaction_A then (L - A) / L else A / L);
         return Y.G;
      end if;
      X := Inputs (2);
      A := Inputs (3);
      E := Inputs (4);
      I := Inputs (5);
      case Op is
         when Shear =>
            Y := (if A.V <= X.V then Zero - A / L else (L - A) / L);
         when Moment =>
            Y := (if A.V <= X.V then A * ((L - X) / L)
                  else X * ((L - A) / L));
         when Deflection | Slope =>
            U := (if X.V < A.V then (L - A) / L else A / L);
            V := (if X.V < A.V then A / L else (L - A) / L);
            Xi := (if X.V < A.V then X / L else (L - X) / L);
            D := (if X.V < A.V then (A - X) / L else (X - A) / L);
            if Op = Deflection then
               Y := ((L / E) * (L / I) * L)
                 * ((Zero - U) * Xi * (D * (V + Xi) + Two * U * V) / Six);
            else
               Y := U * (V * (One + U) - Three * Xi * Xi) / Six;
               Y := ((L / E) * (L / I))
                 * (if X.V < A.V then Zero - Y else Y);
            end if;
         when Reaction_A | Reaction_B =>
            Y := Zero;
      end case;
      return Y.G;
   end Native_Gradient;

   type Detail is record
      Code, Flags : Interfaces.C.int;
      Expected, Found, Index : Interfaces.Integer_64;
      Expected_Value, Found_Value : Interfaces.C.double;
      Field : Interfaces.C.char_array (1 .. 32);
      Reason : Interfaces.C.char_array (1 .. 128);
   end record
     with Convention => C;
   type Notes is array (Positive range 1 .. 1) of Interfaces.C.int
     with Convention => C;
"""
for suf, ctype in (("D", "double"), ("S", "C_float")):
    BODY += f"""   type Values_{suf} is array (Positive range <>) of Interfaces.C.{ctype}
     with Convention => C;
"""
    for name in ARGS:
        cname = (
            "rm_beams_influence_"
            + name.lower()
            + ("_f32" if suf == "S" else "")
            + "_propagate"
        )
        BODY += f"""   function C_{name}_{suf}
     (V, U, Corr, Ov, Ou, Note, Grad, Fault : System.Address)
      return Interfaces.C.int
     with Import, Convention => C, External_Name => "{cname}";
   pragma Weak_External (C_{name}_{suf});
"""
BODY += """   function C_Note_Text (Note : Interfaces.C.int)
      return Interfaces.C.Strings.chars_ptr
     with Import, Convention => C, External_Name => "rm_beams_note_text";
   pragma Weak_External (C_Note_Text);
   function Value (Item : Uncertain_Result) return Real is
   begin
      if not Item.Success or else not Item.Nominal.Available then
         raise Unavailable_Error with Image (Item);
      end if;
      return Item.Nominal.Number;
   end Value;
   function Image (Item : Uncertain_Result) return String is
   begin
      if not Item.Success then
         return Error_Text (Item.Fault);
      end if;
      return Interfaces.C.Strings.Value
        (C_Note_Text (Interfaces.C.int (Item.Note)))
        & (if Item.Note = 0 then "" else ": " & Item.Note_Input.all);
   end Image;
   type Measured_Array is array (Positive range <>) of Measured;
   function Propagate
     (Op : Kind; Inputs : Measured_Array; Nominal : Result;
      Correlation : Correlation_Matrix) return Uncertain_Result
   is
      use type Interfaces.C.int;
      use type System.Address;
      Count : constant Positive := Inputs'Length;
      Fault : aliased Detail;
      Note : aliased Notes;
      Status : Interfaces.C.int;
      type Name_Array is array (Positive range 1 .. 5) of Text;
      Names : constant Name_Array :=
        (if Op in Reaction_A | Reaction_B
         then [N.Span'Access, N.Load_X'Access, N.E'Access, N.I'Access, N.X'Access]
         else [N.Span'Access, N.Section'Access, N.Load_X'Access, N.E'Access, N.I'Access]);
      Args : Gradient_Vector := [others => 1.0];
      Gradient : Gradient_Vector := [others => 0.0];
      Deviation : Real;
      Std_Name : aliased constant String := "std_dev";
      Corr_Name : aliased constant String := "corr";
      Uncertain_Reason : aliased constant String := "invalid uncertainty";
      --  Error text uses static library storage, never a local aliased string.
   begin
      for Input of Inputs loop
         if not F.Is_Finite (Input.Std_Dev) or else Input.Std_Dev < 0.0 then
            return (False, Invalid (Std_Text'Access, Bad_Uncertainty'Access));
         end if;
      end loop;
      for Coefficient of Correlation loop
         if not F.Is_Finite (Coefficient) then
            return (False, Invalid (Corr_Text'Access, Bad_Uncertainty'Access));
         end if;
      end loop;
      if (if Real'Size > 32 then C_Reaction_A_D'Address else C_Reaction_A_S'Address)
        = System.Null_Address
      then
         return (False, No_Value_Error (C_Required_Text'Access));
      end if;
      if not Nominal.Success then
         return (False, Nominal.Fault);
      end if;
      if (Correlation'Length (1) /= 0 or else Correlation'Length (2) /= 0)
        and then (Correlation'Length (1) /= Count
                  or else Correlation'Length (2) /= Count)
      then
         return (False, Invalid (Corr_Text'Access, Bad_Uncertainty'Access));
      end if;
"""
# Remove local aliased constants replaced static at package body scope.
BODY = BODY.replace(
    '      Std_Name : aliased constant String := "std_dev";\n'
    '      Corr_Name : aliased constant String := "corr";\n'
    '      Uncertain_Reason : aliased constant String := "invalid uncertainty";\n'
    "",
    "",
)
for suf, ctype in (("D", "double"), ("S", "C_float")):
    BODY += "      if Real'Size > 32 then\n" if suf == "D" else "      else\n"
    BODY += f"""         declare
            V, U : aliased Values_{suf} (1 .. Count);
            Corr : aliased Values_{suf} (1 .. Count * Count);
            Ov, Ou : aliased Values_{suf} (1 .. 1);
            Grad : aliased Values_{suf} (1 .. Count);
         begin
            for J in 1 .. Count loop
               V (J) := Interfaces.C.{ctype} (Inputs (J).Value);
               U (J) := Interfaces.C.{ctype} (Inputs (J).Std_Dev);
               Args (J) := Inputs (J).Value;
               for K in 1 .. Count loop
                  Corr ((J - 1) * Count + K) :=
                    (if Correlation'Length (1) = 0
                     then (if J = K then 1.0 else 0.0)
                     else Interfaces.C.{ctype}
                       (Correlation (Correlation'First (1) + J - 1,
                                     Correlation'First (2) + K - 1)));
               end loop;
            end loop;
            case Op is
"""
    for name in ARGS:
        BODY += f"""               when {name} =>
                  Status := C_{name}_{suf}
                    (V'Address, U'Address, Corr'Address, Ov'Address,
                     Ou'Address, Note'Address, Grad'Address, Fault'Address);
"""
    BODY += """            end case;
            if Status = 0 then
               Deviation := Real (Ou (1));
               for J in 1 .. Count loop
                  Gradient (J) := Real (Grad (J));
               end loop;
            end if;
         end;
"""
BODY += """      end if;
      if Status /= 0 then
         if Status mod 256 = 1 then
            return (False, Invalid
              ((if Interfaces.C.To_Ada (Fault.Field, Trim_Nul => True) = "std_dev"
                then Std_Text'Access else Corr_Text'Access), Bad_Uncertainty'Access));
         end if;
         return (False, No_Value_Error (Unavailable_Text'Access));
      end if;
      --  At a seam C compares complete side gradients and rescales the winner.
      --  Else derivatives are evaluated in Ada in the caller's real type.
      if Note (1) = 0 then
         Gradient := Native_Gradient (Op, Args);
      end if;
      return (True, (Nominal.Value, Note (1) mod 256 /= 2),
              Deviation, Gradient, Integer (Note (1)),
              Names (if Note (1) = 0 then 1 else Integer (Note (1) / 256)));
   end Propagate;
"""
for name, args in ARGS.items():
    BODY += f"""   function Influence_{name}
     ({", ".join(args)} : Measured;
      Correlation : Correlation_Matrix := [1 .. 0 => [1 .. 0 => 0.0]])
      return Uncertain_Result
   is (Propagate ({name}, [{", ".join(args)}],
       Influence_{name}
         ({", ".join(a + ".Value" for a in args)}), Correlation));
"""
p = ROOT / "ada/src/ricemath_beams-influence.adb"
s = p.read_text()
marker = "   --  BEGIN GENERATED UNCERTAINTY"
if marker in s:
    s = s[: s.index(marker)] + "end Ricemath_Beams.Influence;\n"
if not s.startswith("with Interfaces;"):
    s = "with Interfaces;\nwith Interfaces.C.Strings;\nwith System;\n\n" + s
static = """   C_Required_Text : aliased constant String := "measured calls require the C library";
   Std_Text : aliased constant String := "std_dev";
   Corr_Text : aliased constant String := "corr";
   Bad_Uncertainty : aliased constant String := "invalid uncertainty";
   Unavailable_Text : aliased constant String := "uncertain output unavailable";
"""
cstart = BODY.index("   type Detail is record")
cend = BODY.index("   function Value (Item : Uncertain_Result)")
cdecl = BODY[cstart:cend]
BODY = BODY[:cstart] + BODY[cend:]
(ROOT / "ada/src/ricemath_beams-uncertain_c.ads").write_text(
    "with Interfaces.C.Strings;\nwith System;\n\nprivate package Ricemath_Beams.Uncertain_C is\n"
    + static
    + cdecl
    + "end Ricemath_Beams.Uncertain_C;\n"
)
s = s.replace(
    "with Interfaces;\nwith Interfaces.C.Strings;\nwith System;\n\n",
    "with Interfaces.C.Strings;\nwith Ricemath_Beams.Uncertain_C;\n\n",
)
s = s.replace("with System;\n", "").replace("with Interfaces;\n", "")
s = s.replace(
    "with Interfaces.C.Strings;\n", "", s.count("with Interfaces.C.Strings;\n") - 1
)
s = s.replace(
    "with Ricemath_Beams.Uncertain_C;\n",
    "",
    s.count("with Ricemath_Beams.Uncertain_C;\n") - 1,
)
s = s.replace(
    "end Ricemath_Beams.Influence;",
    marker
    + "\n   use Ricemath_Beams.Uncertain_C;\n"
    + BODY
    + "end Ricemath_Beams.Influence;",
)
s = "with System;\n" + s
p.write_text(s)
