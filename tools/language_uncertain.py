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


def update_region(path: str, label: str, content: str) -> None:
    """Replace one generated region, preserving native source outside it."""
    file = ROOT / path
    source = file.read_text()
    start = source.index("BEGIN GENERATED " + label)
    start = source.index("\n", start) + 1
    end = source.index("END GENERATED " + label, start)
    end = source.rfind("\n", start, end) + 1
    file.write_text(source[:start] + content + source[end:])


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
        f"  procedure({'scalar' if context.scalar else 'beam'}_{context.real}), &",
        f'    bind(c, name="{context.base}_propagate") :: {context.base}_propagate',
    ]


def _prototype(real: str, *, scalar: bool) -> list[str]:
    kind = "" if scalar else "kind, "
    name = ("scalar" if scalar else "beam") + "_" + real
    return [
        "  abstract interface",
        f"    function {name}({kind}value, std_dev, corr, ov, ou, note, grad, detail) &",
        "      bind(c) result(status)",
        "      import",
        *([] if scalar else ["      integer(c_int32_t), value :: kind"]),
        f"      real({real}), intent(in) :: value(*), std_dev(*)",
        "      type(c_ptr), value :: corr",
        f"      real({real}), intent(inout) :: ov(*), ou(*), grad(*)",
        "      integer(c_int32_t), intent(inout) :: note(*)",
        "      type(rm_beams_error_detail), intent(inout) :: detail",
        "      integer(c_int32_t) :: status",
        "    end function",
        "  end interface",
    ]


def _helper(suffix: str, real: str, measured: str) -> list[str]:
    """Share array marshalling, correlation validation and output conversion."""
    lines = f"""  function propagate{suffix}(op, kind, inputs, names, out, detail, &
      correlation) result(status)
    integer, intent(in) :: op
    integer(c_int32_t), intent(in) :: kind
    type({measured}), intent(in) :: inputs(:)
    character(len=*), intent(in) :: names(:)
    type(uncertain_value{suffix}), intent(inout) :: out(:)
    type(rm_beams_error_detail), intent(out), optional :: detail
    real({real}), intent(in), optional :: correlation(:,:)
    integer(c_int32_t) :: status
    type(rm_beams_error_detail) :: fault
    integer :: n, j
    real({real}) :: v(size(inputs)), u(size(inputs)), ov(size(out)), ou(size(out))
    real({real}) :: grad(size(inputs),size(out))
    real({real}), target :: matrix(size(inputs),size(inputs))
    integer(c_int32_t) :: note(size(out))
    type(c_ptr) :: corr
    n = size(inputs)
    v = inputs%value
    u = inputs%std_dev
    corr = c_null_ptr
    if (present(correlation)) then
      if (any(shape(correlation) /= [n,n])) then
        fault = rm_beams_error_detail(0,0,0,0,0,0,0,c_null_char,c_null_char)
        fault%code = RM_BEAMS_INVALID_INPUT
        fault%field(1:4) = [character(c_char) :: 'c','o','r','r']
        fault%reason(1:5) = [character(c_char) :: 's','h','a','p','e']
        status = RM_BEAMS_INVALID_INPUT
        if (present(detail)) detail = fault
        return
      end if
      matrix = correlation
      corr = c_loc(matrix)
    end if
    select case(op)
""".splitlines()
    for op, name in enumerate([*OPS, *("influence_" + k for k in INFLUENCE)]):
        args = "kind, " if name in OPS else ""
        lines += [
            f"    case({op})",
            f"      status = rm_beams_{name}{suffix}_propagate( &",
            f"        {args}v, u, corr, ov, ou, note, grad, fault)",
        ]
    lines += """    end select
    if (present(detail)) detail = fault
    if (status /= RM_BEAMS_OK) return
    do j = 1, size(out)
      out(j)%value = ov(j)
      out(j)%std_dev = ou(j)
      out(j)%note = note(j)
      out(j)%input_name = names(max(1,int(note(j)/256)))
      out(j)%gradient = 0
      out(j)%gradient(1:n) = grad(:,j)
    end do
  end function""".splitlines()
    return lines


def generate_fortran() -> None:
    """Write overload declarations and implementations for both C real types."""
    declarations = ["! Generated by tools/language_uncertain.py; do not edit."]
    bodies = ["! Generated by tools/language_uncertain.py; do not edit."]

    for suffix, real, measured in (
        ("", "c_double", "measured"),
        ("_f32", "c_float", "measured_f32"),
    ):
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
        declarations += _prototype(real, scalar=True) + _prototype(real, scalar=False)
        for op, fields in FIELDS.items():
            declarations += [
                f"  type :: uncertain_{op}{suffix}",
                f"    type(uncertain_value{suffix}) :: " + ", ".join(fields),
                "  end type",
            ]
        for name, args in [(f"influence_{k}", v) for k, v in INFLUENCE.items()] + list(
            OPS.items()
        ):
            base = f"rm_beams_{name}{suffix}"
            scalar = name.startswith("influence")
            proc = base + "_measured"
            _interface(
                Context(
                    base=base,
                    declarations=declarations,
                    proc=proc,
                    real=real,
                    scalar=scalar,
                )
            )
            all_args = args if scalar else ["beam", *args]
            fields = [None] if scalar else FIELDS[name]
            outtype = (
                f"uncertain_value{suffix}" if scalar else f"uncertain_{name}{suffix}"
            )
            bodies += [
                f"  function {proc}("
                + ", ".join([*all_args, "out", "detail", "correlation"])
                + ") result(status)",
                *(
                    []
                    if scalar
                    else [f"    type(measured_beam{suffix}), intent(in) :: beam"]
                ),
                *(
                    [f"    type({measured}), intent(in) :: " + ", ".join(args)]
                    if args
                    else []
                ),
                f"    type({outtype}), intent(inout) :: out",
                "    type(rm_beams_error_detail), intent(inout), optional :: detail",
                f"    real({real}), intent(in), optional :: correlation(:,:)",
                "    integer(c_int32_t) :: status",
                f"    type(uncertain_value{suffix}) :: results({len(fields)})",
            ]
            if scalar:
                inputs = "[" + ", ".join(args) + "]"
                names = (
                    "[character(len=16) :: " + ", ".join(repr(a) for a in args) + "]"
                )
                kind = "0_c_int32_t"
            else:
                bodies += [
                    "    integer :: n",
                    "    character(len=16) :: names(7)",
                    "    names = [character(len=16) :: 'span','w','','','','','']",
                    "    n = 2",
                    "    select case(beam%kind)",
                    "    case(0,6)",
                    "      n = 3",
                    "      names(2:3) = [character(len=16) :: 'a','p']",
                    "    case(5)",
                    "      n = 3",
                    "      names(2:3) = [character(len=16) :: 'moment_a','moment_b']",
                    "    case(8)",
                    "      names(2) = 'm'",
                    "    end select",
                    "    if (beam%kind >= 6 .and. beam%kind <= 10) names(1) = 'length'",
                ]
                bodies += [f"    names(n+{j}) = '{a}'" for j, a in enumerate(args, 1)]
                inputs = (
                    "[beam%args(1:n)" + (", " + ", ".join(args) if args else "") + "]"
                )
                names = f"names(1:n+{len(args)})"
                kind = "beam%kind"
            op = (
                list(OPS).index(name)
                if not scalar
                else 3 + list(INFLUENCE).index(name.removeprefix("influence_"))
            )
            bodies += [
                f"    status = propagate{suffix}({op}, {kind}, {inputs}, &",
                f"      {names}, results, detail, correlation)",
                "    if (status /= RM_BEAMS_OK) return",
            ]
            bodies += [
                f"    out{('%' + field) if field else ''} = results({j})"
                for j, field in enumerate(fields, 1)
            ]
            bodies += [f"  end function {proc}"]
        bodies += _helper(suffix, real, measured)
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
    for suffix in ("", "_f32"):
        bodies += [
            f"  function note_value_text{suffix}(item) result(text)",
            f"    type(uncertain_value{suffix}), intent(in) :: item",
            "    character(len=:), allocatable :: text",
            "    text = note_code_text(item%note)",
            "    if (item%note /= 0) text = text // ': ' // trim(item%input_name)",
            "  end function",
        ]
    for file, lines in (
        ("uncertain_declarations.inc", declarations),
        ("uncertain_procedures.inc", bodies),
    ):
        (ROOT / "fortran/src" / file).write_text("\n".join(lines) + "\n")
    path = ROOT / "fortran/src/ricemath_beams.f90"
    text = path.read_text()
    for name in list(OPS) + ["influence_" + k for k in INFLUENCE]:
        for suffix in ("", "_f32"):
            base = "rm_beams_" + name + suffix
            text = re.sub(
                r"(\bfunction\s+)" + base + r"\(", r"\1" + base + "_plain(", text
            )
            text = re.sub(
                r"(end function\s+)" + base + r"\b", r"\1" + base + "_plain", text
            )
    if "include 'uncertain_declarations.inc'" not in text:
        text = text.replace(
            "  interface\n",
            "  include 'uncertain_declarations.inc'\n\n  interface\n",
            1,
        )
        text = text.replace(
            "contains\n", "contains\n  include 'uncertain_procedures.inc'\n", 1
        )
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
        calls += [
            f"       {cob}.",
            f'           call static "rm_beams_{name}_propagate" using',
        ]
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
