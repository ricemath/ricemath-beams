"""Generate Fortran overloads and COBOL calls from the frozen C uncertainty ABI."""

import dataclasses
import re
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
INFLUENCE = {
    "reaction_a": ["span", "load_x"],
    "reaction_b": ["span", "load_x"],
    "shear": ["span", "section", "load_x"],
    "moment": ["span", "section", "load_x"],
    "deflection": ["span", "section", "load_x", "e", "i"],
    "slope": ["span", "section", "load_x", "e", "i"],
}
OPS = {"reactions": [], "at": ["x", "e", "i"], "extremes": ["e", "i"]}
FIELDS = {
    "reactions": ["force_a", "force_b", "moment_a", "moment_b"],
    "at": ["shear", "moment", "slope", "deflection"],
    "extremes": ["moment_value", "moment_x", "deflection_value", "deflection_x"],
}


@dataclass(kw_only=True)
class Context:
    """Values for one emitted binding or reference row."""

    args: list[str] = dataclasses.field(default_factory=list)
    base: str = ""
    bodies: list[str] = dataclasses.field(default_factory=list)
    declarations: list[str] = dataclasses.field(default_factory=list)
    name: str = ""
    proc: str = ""
    real: str = ""
    scalar: bool = False


def _interface(context: Context) -> None:
    context.declarations += [
        f"  interface {context.base}",
        f"    procedure :: {context.base}_plain",
        f"    module procedure {context.proc}",
        "  end interface",
        "  interface",
        f"    function {context.base}_propagate( &",
    ]
    context.declarations += [
        "      value, std_dev, corr, ov, ou, note, grad, detail) &"
        if context.scalar
        else "      kind, value, std_dev, corr, ov, ou, note, grad, detail) &",
        f'      bind(c, name="{context.base}_propagate") result(status)',
        "      import",
    ]
    if not context.scalar:
        context.declarations += ["      integer(c_int32_t), value :: kind"]
    context.declarations += [
        f"      real({context.real}), intent(in) :: value(*), std_dev(*)",
        "      type(c_ptr), value :: corr",
        f"      real({context.real}), intent(inout) :: ov(*), ou(*), grad(*)",
        "      integer(c_int32_t), intent(inout) :: note(*)",
        "      type(rm_beams_error_detail), intent(inout) :: detail",
        "      integer(c_int32_t) :: status",
        "    end function",
        "  end interface",
    ]


def _inputs(context: Context) -> None:
    if context.scalar:
        context.bodies += [f"    n = {len(context.args)}", "    names = ''"]
        for j, a in enumerate(context.args, 1):
            context.bodies += [f"    names({j}) = '{a}'"]
        for j, a in enumerate(context.args, 1):
            context.bodies += [f"    v({j}) = {a}%value", f"    u({j}) = {a}%std_dev"]
    else:
        context.bodies += [
            "    names = [character(len=16) :: 'span', 'w', '', '', '', '', '']",
            "    if (beam%kind == 6 .or. beam%kind == 7 .or. &",
            "        beam%kind == 8 .or. beam%kind == 10) names(1) = 'length'",
            "    if (beam%kind == 0 .or. beam%kind == 6) &",
            "      names(2:3) = [character(len=16) :: 'a','p']",
            "    if (beam%kind == 5) &",
            "      names(2:3) = [character(len=16) :: 'moment_a','moment_b']",
            "    if (beam%kind == 8) names(2) = 'm'",
            "    select case (beam%kind)",
            "    case (0,5,6)",
            "      n = 3",
            "    case default",
            "      n = 2",
            "    end select",
            "    do j = 1, n",
            "      v(j) = beam%args(j)%value",
            "      u(j) = beam%args(j)%std_dev",
            "    end do",
        ]
        for j, a in enumerate(context.args, 1):
            context.bodies += [
                f"    names(n+{j}) = '{a}'",
                f"    v(n+{j}) = {a}%value",
                f"    u(n+{j}) = {a}%std_dev",
            ]
        context.bodies += [f"    n = n + {len(context.args)}"]


def _outputs(context: Context) -> None:
    if context.scalar:
        context.bodies += [
            "    out%value = ov(1)",
            "    out%std_dev = ou(1)",
            "    out%note = note(1)",
            "    out%input_name = names(max(1,int(note(1)/256)))",
            "    out%gradient = 0",
            "    out%gradient(1:n) = grad(1:n,1)",
        ]
    else:
        context.bodies += [
            "    block",
            f"      real({context.real}) :: flat(28)",
            "      flat = reshape(grad, [28])",
        ]
        for j, field in enumerate(FIELDS[context.name], 1):
            context.bodies += [
                f"      out%{field}%value = ov({j})",
                f"      out%{field}%std_dev = ou({j})",
                f"      out%{field}%note = note({j})",
                f"      out%{field}%input_name = names(max(1,int(note({j})/256)))",
                f"      out%{field}%gradient = 0",
                f"      out%{field}%gradient(1:n) = flat({j - 1}*n+1:{j}*n)",
            ]
        context.bodies += ["    end block"]


def generate_fortran() -> None:
    """Write overload declarations and implementations for both C real types."""
    declarations = ["! Generated by tools/language_uncertain.py; do not edit."]
    bodies = ["! Generated by tools/language_uncertain.py; do not edit."]

    for suffix, real, measured in [
        ("", "c_double", "measured"),
        ("_f32", "c_float", "measured_f32"),
    ]:
        declarations += [
            f"  type :: {measured}",
            f"    real({real}) :: value = 0, std_dev = 0",
            "  end type",
            f"  type :: uncertain_value{suffix}",
            f"    real({real}) :: value = 0, std_dev = 0",
            f"    real({real}) :: gradient(7) = 0",
            "    integer(c_int32_t) :: note = 0",
            "    character(len=16) :: input_name = ''",
            "  end type",
            f"  type :: measured_beam{suffix}",
            "    integer(c_int32_t) :: kind",
            f"    type({measured}) :: args(4)",
            "  end type",
        ]
        for op, fields in FIELDS.items():
            declarations += [
                f"  type :: uncertain_{op}{suffix}",
                f"    type(uncertain_value{suffix}) :: " + ", ".join(fields),
                "  end type",
            ]
        for name, args in [(f"influence_{k}", v) for k, v in INFLUENCE.items()] + list(OPS.items()):
            base = f"rm_beams_{name}{suffix}"
            scalar = name.startswith("influence")
            proc = base + "_measured"
            _interface(
                Context(base=base, declarations=declarations, proc=proc, real=real, scalar=scalar)
            )
            all_args = args if scalar else ["beam", *args]
            bodies += [
                f"  function {proc}("
                + ", ".join([*all_args, "out", "detail", "correlation"])
                + ") result(status)"
            ]
            if not scalar:
                bodies += [f"    type(measured_beam{suffix}), intent(in) :: beam"]
            bodies += [f"    type({measured}), intent(in) :: " + ", ".join(args)] if args else []
            outtype = f"uncertain_value{suffix}" if scalar else f"uncertain_{name}{suffix}"
            bodies += [
                f"    type({outtype}), intent(inout) :: out",
                "    type(rm_beams_error_detail), intent(inout), optional :: detail",
                f"    real({real}), intent(in), optional, target :: correlation(:,:)",
                "    integer(c_int32_t) :: status",
                "    type(rm_beams_error_detail) :: fault",
                f"    real({real}) :: v(7), u(7), ov(4), ou(4), grad(7,4)",
                "    integer(c_int32_t) :: note(4)",
                ("    integer :: n" if scalar else "    integer :: n, j"),
                "    type(c_ptr) :: corr",
                "    character(len=16) :: names(7)",
            ]
            _inputs(Context(args=args, bodies=bodies, scalar=scalar))
            bodies += [
                "    corr = c_null_ptr",
                "    if (present(correlation)) then",
                "      if (any(shape(correlation) /= [n,n])) then",
                "        fault%code = RM_BEAMS_INVALID_INPUT",
                "        fault%set = 0",
                "        fault%expected = 0",
                "        fault%found = 0",
                "        fault%index = 0",
                "        fault%expected_value = 0",
                "        fault%found_value = 0",
                "        fault%field = c_null_char",
                "        fault%reason = c_null_char",
                "        fault%field(1:4) = [character(c_char) :: 'c','o','r','r']",
                "        fault%reason(1:5) = [character(c_char) :: 's','h','a','p','e']",
                "        status = RM_BEAMS_INVALID_INPUT",
                "        if (present(detail)) detail = fault",
                "        return",
                "      end if",
                "    end if",
                "    block",
                f"      real({real}), target :: matrix(n,n)",
                "      if (present(correlation)) then",
                "        matrix = correlation",
                "        corr = c_loc(matrix)",
                "      end if",
                f"      status = {base}_propagate( &",
                ("        " if scalar else "        beam%kind, ")
                + "v, u, corr, ov, ou, note, grad, fault)",
                "    end block",
                "    if (present(detail)) detail = fault",
                "    if (status /= RM_BEAMS_OK) return",
            ]
            _outputs(Context(bodies=bodies, name=name, real=real, scalar=scalar))
            bodies += [f"  end function {proc}"]
    declarations += [
        "  interface",
        "    function rm_beams_note_text(note) bind(c) result(ptr)",
        "      import",
        "      integer(c_int32_t), value :: note",
        "      type(c_ptr) :: ptr",
        "    end function",
        "  end interface",
    ]
    bodies += [
        "  function note_code_text(note) result(text)",
        "    integer(c_int32_t), intent(in) :: note",
        "    character(len=:), allocatable :: text",
        "    text = rm_beams_text(rm_beams_note_text(note))",
        "  end function",
    ]
    declarations += [
        "  interface note_text",
        "    module procedure note_code_text, note_value_text, note_value_text_f32",
        "  end interface",
    ]
    for suffix in ["", "_f32"]:
        bodies += [
            f"  function note_value_text{suffix}(item) result(text)",
            f"    type(uncertain_value{suffix}), intent(in) :: item",
            "    character(len=:), allocatable :: text",
            "    text = note_code_text(item%note)",
            "    if (item%note /= 0) text = text // ': ' // trim(item%input_name)",
            "  end function",
        ]
    for file, lines in [
        ("uncertain_declarations.inc", declarations),
        ("uncertain_procedures.inc", bodies),
    ]:
        (ROOT / "fortran/src" / file).write_text("\n".join(lines) + "\n")
    path = ROOT / "fortran/src/ricemath_beams.f90"
    text = path.read_text()
    for name in list(OPS) + ["influence_" + k for k in INFLUENCE]:
        for suffix in ["", "_f32"]:
            base = "rm_beams_" + name + suffix
            text = re.sub(r"(\bfunction\s+)" + base + r"\(", r"\1" + base + "_plain(", text)
            text = re.sub(r"(end function\s+)" + base + r"\b", r"\1" + base + "_plain", text)
    if "include 'uncertain_declarations.inc'" not in text:
        text = text.replace(
            "  interface\n", "  include 'uncertain_declarations.inc'\n\n  interface\n", 1
        )
        text = text.replace("contains\n", "contains\n  include 'uncertain_procedures.inc'\n", 1)
    path.write_text(text)


def generate_cobol() -> None:
    """Write COBOL storage and paragraphs for the array ABI."""
    types = [
        "      *> Generated by tools/language_uncertain.py; do not edit.",
        "       01 rm-inputs-u.",
        "          05 rm-value-u usage comp-2 occurs 7.",
        "       01 rm-deviations-u.",
        "          05 rm-std-dev-u usage comp-2 occurs 7.",
        "       01 rm-correlation-u.",
        "          05 rm-corr-u usage comp-2 occurs 49.",
        "       01 rm-corr-pointer-u usage pointer value null.",
        "       01 rm-kind-u usage binary-long unsigned.",
        "       01 rm-output-values-u.",
        "          05 rm-out-value-u usage comp-2 occurs 4.",
        "       01 rm-output-deviations-u.",
        "          05 rm-out-std-dev-u usage comp-2 occurs 4.",
        "       01 rm-output-notes-u.",
        "          05 rm-note-u usage binary-long signed occurs 4.",
        "       01 rm-output-gradients-u.",
        "          05 rm-gradient-u usage comp-2 occurs 28.",
        "       01 rm-status-u usage binary-long signed.",
        "       01 rm-note-pointer-u usage pointer.",
    ]
    calls = ["      *> Generated by tools/language_uncertain.py; do not edit."]
    for name in list(OPS) + ["influence_" + k for k in INFLUENCE]:
        cob = "rm-beams-" + name.replace("_", "-") + "-u"
        calls += [f"       {cob}.", f'           call static "rm_beams_{name}_propagate" using']
        if name in OPS:
            calls += ["               by value rm-kind-u"]
        calls += [
            "               by reference rm-inputs-u rm-deviations-u",
            "               by value rm-corr-pointer-u",
            "               by reference rm-output-values-u",
            "                   rm-output-deviations-u rm-output-notes-u",
            "                   rm-output-gradients-u rm-beams-error-detail",
            "               returning rm-status-u",
            "           end-call.",
        ]
    calls += [
        "       rm-beams-note-text-u.",
        '           call static "rm_beams_note_text" using',
        "               by value rm-note-u(1)",
        "               returning rm-note-pointer-u",
        "           end-call.",
    ]
    (ROOT / "cobol/copy/rm-uncertain.cpy").write_text("\n".join(types) + "\n")
    (ROOT / "cobol/copy/rm-uncertain-calls.cpy").write_text("\n".join(calls) + "\n")


if __name__ == "__main__":
    generate_fortran()
    generate_cobol()
