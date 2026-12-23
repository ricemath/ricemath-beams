"""Regenerate marked dispatches; maintain test harnesses in their native language."""

from language_uncertain import FIELDS, INFLUENCE, OPS, update_region

KINDS = {
    "simple_point": 0,
    "simple_uniform": 1,
    "simple_triangular": 3,
    "simple_end_moments": 5,
    "cantilever_point": 6,
    "cantilever_uniform": 7,
    "cantilever_end_couple": 8,
    "cantilever_triangular": 10,
    "fixed_uniform": 12,
    "propped_uniform": 14,
}


def fortran() -> None:
    """Update Fortran overload and field dispatches."""
    text = ""
    for name, args in INFLUENCE.items():
        n = len(args)
        measured = ", ".join(f"m({j})" for j in range(1, n + 1))
        plain = ", ".join(f"v({j})" for j in range(1, n + 1))
        text += f"""      case('influence_{name}')
        status = rm_beams_influence_{name}({measured}, result, correlation=corr(1:n,1:n))
        if (status /= 0) error stop 'measured influence'
        status = rm_beams_influence_{name}({plain}, plain)
"""
    update_region("fortran/test/uncertain_reference.f90", "FORTRAN_0", text)
    text = ""
    for name, kind in KINDS.items():
        text += f"""      case('{name}')
        beam%kind = {kind}
"""
    update_region("fortran/test/uncertain_reference.f90", "FORTRAN_1", text)
    text = ""
    for op, args in OPS.items():
        obj, pobj = {
            "reactions": ("r", "pr"),
            "at": ("a", "pa"),
            "extremes": ("e", "pe"),
        }[op]
        extra = "".join(f", m(k+{j})" for j in range(1, len(args) + 1))
        pextra = "".join(f", v(k+{j})" for j in range(1, len(args) + 1))
        text += f"""      case('{op}')
        status = rm_beams_{op}(beam{extra}, {obj}, correlation=corr(1:n,1:n))
        if (status /= 0) error stop 'measured beam'
        status = rm_beams_{op}(pb{pextra}, {pobj})
        select case(trim(field))
"""
        for field in FIELDS[op]:
            label = field.removesuffix("_value") if op == "extremes" else field
            text += f"""      case('{label}')
        result = {obj}%{field}
        plain = {pobj}%{field}
"""
        text += """      case default
        error stop 'unknown field'
        end select
"""
    update_region("fortran/test/uncertain_reference.f90", "FORTRAN_2", text)


def ada() -> None:
    """Update Ada influence dispatches."""
    text = ""
    for j, (name, args) in enumerate(INFLUENCE.items()):
        aname = "Influence_" + name.title()
        text += f"""               {("if" if j == 0 else "elsif")} Name = "influence_{name}" then
"""
        margs = ", ".join(f"M ({k})" for k in range(1, len(args) + 1))
        text += f"""                  R := B.{aname} ({margs}, C);
"""
        vargs = ", ".join(f"V ({k})" for k in range(1, len(args) + 1))
        text += f"""                  P := B.{aname} ({vargs});
"""
    update_region("ada/tests/uncertain_reference.adb", "ADA_0", text)


def cobol() -> None:
    """Update COBOL operation and field dispatches."""
    text = ""
    for name, args in INFLUENCE.items():
        text += f"""    when "influence_{name}"
        call static "rm_beams_influence_{name}" using
            by value {" ".join(f"rm-value-u({j})" for j in range(1, len(args) + 1))}
            by reference plain-output rm-beams-error-detail returning rm-status-u end-call
        if rm-status-u not = 0 perform failed end-if
        perform rm-beams-influence-{name.replace("_", "-")}-u
"""
    update_region("cobol/tests/uncertain_reference.cob", "COBOL_0", text)
    text = ""
    for name, kind in KINDS.items():
        text += f"""        when "{name}" move {kind} to rm-kind-u
"""
    update_region("cobol/tests/uncertain_reference.cob", "COBOL_1", text)
    text = ""
    for op, args in OPS.items():
        text += f"""        when "{op}"
            call static "rm_beams_{op}" using
                by reference rm-beams-beam
"""
        if args:
            text += (
                "                by value "
                + " ".join(
                    f"rm-value-u(arg-count + {j})" for j in range(1, len(args) + 1)
                )
                + "\n"
            )
        text += f"""                by reference plain-output rm-beams-error-detail
                returning rm-status-u end-call
            if rm-status-u not = 0 perform failed end-if
            perform rm-beams-{op}-u
            evaluate function trim(field-name)
"""
        for j, field in enumerate(FIELDS[op], 1):
            label = field.removesuffix("_value") if op == "extremes" else field
            text += f"""            when "{label}" move {j} to field-index
"""
        text += """            when other perform failed
            end-evaluate
"""
    update_region("cobol/tests/uncertain_reference.cob", "COBOL_2", text)


if __name__ == "__main__":
    fortran()
    ada()
    cobol()
