"""Regenerate marked dispatches; maintain test harnesses in their native language."""

from pathlib import Path

from language_uncertain import FIELDS, INFLUENCE, OPS

ROOT = Path(__file__).resolve().parents[1]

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


def update_region(path: str, label: str, content: str) -> None:
    """Replace one generated region, preserving native source outside it."""
    file = ROOT / path
    source = file.read_text()
    start = source.index("BEGIN GENERATED " + label)
    start = source.index("\n", start) + 1
    end = source.index("END GENERATED " + label, start)
    end = source.rfind("\n", start, end) + 1
    file.write_text(source[:start] + content + source[end:])


def generate() -> None:
    """Update dispatches without duplicating parsers and assertions."""
    text = ""
    for name, args in INFLUENCE.items():
        n = len(args)
        measured = ", ".join((f"m({j})" for j in range(1, n + 1)))
        plain = ", ".join((f"v({j})" for j in range(1, n + 1)))
        text += f"      case('influence_{name}')\n        status = rm_beams_influence_{name}({measured}, result, correlation=corr(1:n,1:n))\n        if (status /= 0) error stop 'measured influence'\n        status = rm_beams_influence_{name}({plain}, plain)\n"
    update_region("fortran/test/uncertain_reference.f90", "FORTRAN_0", text)
    text = ""
    for name, kind in KINDS.items():
        text += f"      case('{name}')\n        beam%kind = {kind}\n"
    update_region("fortran/test/uncertain_reference.f90", "FORTRAN_1", text)
    text = ""
    for op, args in OPS.items():
        obj, pobj = {
            "reactions": ("r", "pr"),
            "at": ("a", "pa"),
            "extremes": ("e", "pe"),
        }[op]
        extra = "".join((f", m(k+{j})" for j in range(1, len(args) + 1)))
        pextra = "".join((f", v(k+{j})" for j in range(1, len(args) + 1)))
        text += f"      case('{op}')\n        status = rm_beams_{op}(beam{extra}, {obj}, correlation=corr(1:n,1:n))\n        if (status /= 0) error stop 'measured beam'\n        status = rm_beams_{op}(pb{pextra}, {pobj})\n        select case(trim(field))\n"
        for field in FIELDS[op]:
            label = field.removesuffix("_value") if op == "extremes" else field
            text += f"      case('{label}')\n        result = {obj}%{field}\n        plain = {pobj}%{field}\n"
        text += "      case default\n        error stop 'unknown field'\n        end select\n"
    update_region("fortran/test/uncertain_reference.f90", "FORTRAN_2", text)
    text = ""
    for j, (name, args) in enumerate(INFLUENCE.items()):
        aname = "Influence_" + name.title()
        text += f"""               {("if" if j == 0 else "elsif")} Name = "influence_{name}" then\n"""
        margs = ", ".join((f"M ({k})" for k in range(1, len(args) + 1)))
        text += f"                  R := B.{aname} ({margs}, C);\n"
        vargs = ", ".join((f"V ({k})" for k in range(1, len(args) + 1)))
        text += f"                  P := B.{aname} ({vargs});\n"
    update_region("ada/tests/uncertain_reference.adb", "ADA_0", text)
    text = ""
    for name, args in INFLUENCE.items():
        text += f"""    when "influence_{name}"\n        call static "rm_beams_influence_{name}" using\n            by value {" ".join((f"rm-value-u({j})" for j in range(1, len(args) + 1)))}\n            by reference plain-output rm-beams-error-detail returning rm-status-u end-call\n        if rm-status-u not = 0 perform failed end-if\n        perform rm-beams-influence-{name.replace("_", "-")}-u\n"""
    update_region("cobol/tests/uncertain_reference.cob", "COBOL_0", text)
    text = ""
    for name, kind in KINDS.items():
        text += f'        when "{name}" move {kind} to rm-kind-u\n'
    update_region("cobol/tests/uncertain_reference.cob", "COBOL_1", text)
    text = ""
    for op, args in OPS.items():
        text += f'        when "{op}"\n            call static "rm_beams_{op}" using\n                by reference rm-beams-beam\n'
        if args:
            text += (
                "                by value "
                + " ".join(
                    (f"rm-value-u(arg-count + {j})" for j in range(1, len(args) + 1))
                )
                + "\n"
            )
        text += f"                by reference plain-output rm-beams-error-detail\n                returning rm-status-u end-call\n            if rm-status-u not = 0 perform failed end-if\n            perform rm-beams-{op}-u\n            evaluate function trim(field-name)\n"
        for j, field in enumerate(FIELDS[op], 1):
            label = field.removesuffix("_value") if op == "extremes" else field
            text += f'            when "{label}" move {j} to field-index\n'
        text += "            when other perform failed\n            end-evaluate\n"
    update_region("cobol/tests/uncertain_reference.cob", "COBOL_2", text)


if __name__ == "__main__":
    generate()
