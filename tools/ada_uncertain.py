"""Generate marked Ada overloads and C declarations; keep native math in Ada."""

from language_uncertain import update_region

ARGS = {
    "Reaction_A": ["Span", "Load_X"],
    "Reaction_B": ["Span", "Load_X"],
    "Shear": ["Span", "Section", "Load_X"],
    "Moment": ["Span", "Section", "Load_X"],
    "Deflection": ["Span", "Section", "Load_X", "E", "I"],
    "Slope": ["Span", "Section", "Load_X", "E", "I"],
}


def generate() -> None:
    """Update repetitive regions, preserving the native Ada implementation."""
    text = ""
    for name, args in ARGS.items():
        text += (
            f"   function Influence_{name}\n     ("
            + ", ".join(args)
            + """ : Measured;
          Correlation : Correlation_Matrix := [1 .. 0 => [1 .. 0 => 0.0]])
          return Uncertain_Result;
    """
        )
    update_region("ada/src/ricemath_beams-influence.ads", "ADA_BINDING_0", text)
    text = ""
    for op, value, derivative in (
        ("+", "A.V + B.V", "A.G (J) + B.G (J)"),
        ("-", "A.V - B.V", "A.G (J) - B.G (J)"),
        ("*", "A.V * B.V", "A.G (J) * B.V + A.V * B.G (J)"),
        ("/", "A.V / B.V", "(A.G (J) - R.V * B.G (J)) / B.V"),
    ):
        text += f"""   function "{op}" (A, B : Jet) return Jet is
          R : Jet := ({value}, [others => 0.0]);
       begin
          for J in R.G'Range loop
             R.G (J) := {derivative};
          end loop;
          return R;
       end "{op}";
    """
    update_region("ada/src/ricemath_beams-influence.adb", "ADA_BINDING_1", text)
    text = ""
    for suf, ctype in (("D", "double"), ("S", "C_float")):
        text += f"""   type Values_{suf} is array (Positive range <>) of Interfaces.C.{ctype}
         with Convention => C;
    """
        for name in ARGS:
            cname = (
                "rm_beams_influence_"
                + name.lower()
                + ("_f32" if suf == "S" else "")
                + "_propagate"
            )
            text += f"""   function C_{name}_{suf}
         (V, U, Corr, Ov, Ou, Note, Grad, Fault : System.Address)
          return Interfaces.C.int
         with Import, Convention => C, External_Name => "{cname}";
       pragma Weak_External (C_{name}_{suf});
    """
    update_region("ada/src/ricemath_beams-uncertain_c.ads", "ADA_BINDING_2", text)
    text = ""
    for suf, ctype in (("D", "double"), ("S", "C_float")):
        text += "      if Real'Size > 32 then\n" if suf == "D" else "      else\n"
        text += f"""         declare
                V, U : aliased Values_{suf} (1 .. Count);
                Corr : aliased Values_{suf} (1 .. Count * Count);
                Ov, Ou : aliased Values_{suf} (1 .. 1);
                Grad : aliased Values_{suf} (1 .. Count);
                Calls : constant array (Kind) of C_Function :=
                  [{", ".join("C_" + name + "_" + suf + "'Access" for name in ARGS)}];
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
    """
        text += """               Status := Calls (Op)
                 (V'Address, U'Address, Corr'Address, Ov'Address,
                  Ou'Address, Note'Address, Grad'Address, Fault'Address);
"""
        text += """                if Status = 0 then
                   Deviation := Real (Ou (1));
                   for J in 1 .. Count loop
                      Gradient (J) := Real (Grad (J));
                   end loop;
                end if;
             end;
    """
    update_region("ada/src/ricemath_beams-influence.adb", "ADA_BINDING_3", text)
    text = ""
    for name, args in ARGS.items():
        text += f"""   function Influence_{name}
         ({", ".join(args)} : Measured;
          Correlation : Correlation_Matrix := [1 .. 0 => [1 .. 0 => 0.0]])
          return Uncertain_Result
       is (Propagate ({name}, [{", ".join(args)}],
           Influence_{name}
             ({", ".join(a + ".Value" for a in args)}), Correlation));
    """
    update_region("ada/src/ricemath_beams-influence.adb", "ADA_BINDING_4", text)


if __name__ == "__main__":
    generate()
