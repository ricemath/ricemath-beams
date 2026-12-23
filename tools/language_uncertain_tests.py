"""Emit binding tests from the generated oracle table; never transcribe its values."""

import re
from decimal import Decimal
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
KIND = {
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
FIELDS = {
    "reactions": ["force_a", "force_b", "moment_a", "moment_b"],
    "at": ["shear", "moment", "slope", "deflection"],
    "extremes": ["moment", "moment_x", "deflection", "deflection_x"],
}
rows = [
    line.split("\t")
    for line in (ROOT / "tests/data/uncertain_reference.tsv").read_text().splitlines()
    if not line.startswith("#")
]


def fnum(s: str) -> str:
    """Emit a Fortran double literal."""
    return s + "_c_double"


def anum(s: str) -> str:
    """Emit an Ada real literal."""
    return s if "." in s or "e" in s.lower() else s + ".0"


def _fortran_inputs(
    corr: list[str] | None,
    deviations: list[str],
    f: list[str],
    n: int,
    name: str,
    rownum: int,
    values: list[str],
) -> None:
    f += [f"  ! Reference row {rownum}: {name}", "  m = measured(0.0_c_double, 0.0_c_double)"]
    for j, (v, u) in enumerate(zip(values, deviations, strict=True), 1):
        f += [f"  m({j}) = measured({fnum(v)}, {fnum(u)})"]
    f += ["  corr = 0"]
    for j in range(n):
        f += [f"  corr({j + 1},{j + 1}) = 1"]
    if corr:
        for j in range(n):
            for k in range(n):
                f += [f"  corr({j + 1},{k + 1}) = {fnum(corr[j * n + k])}"]


def _fortran_checks(f: list[str], grads: list[str], n: int, rownum: int, std: str) -> None:
    f += [
        f"  if (status /= 0) error stop 'plain {rownum}'",
        "  if (transfer(result%value,0_c_int64_t) /= transfer(plain,0_c_int64_t)) &",
        f"    error stop 'bits {rownum}'",
        "  expected = 0",
    ]
    for j, g in enumerate(grads, 1):
        f += [f"  expected({j}) = {fnum(g)}"]
    f += [
        f"  do j=1,{n}",
        "    if (abs(result%gradient(j)-expected(j)) > &",
        "      1e-9_c_double*abs(expected(j)) + 64*epsilon(plain)*maxval(abs(expected))) &",
        f"      error stop 'gradient {rownum}'",
        "  end do",
        f"  if (abs(result%std_dev-{fnum(std)}) > &",
        f"    1e-9_c_double*abs({fnum(std)})+1e-45_c_double) &",
        f"    error stop 'std_dev {rownum}'",
    ]


def _cobol_row(
    cname: str,
    cob: list[str],
    corr: list[str] | None,
    deviations: list[str],
    field: str,
    grads: list[str],
    influence: bool,
    k: int,
    kind: int,
    n: int,
    name: str,
    op: str,
    rownum: int,
    std: str,
    values: list[str],
) -> None:
    cob += [
        f"move {rownum} to test-row",
        f"move {n} to input-count",
        "initialize rm-inputs-u rm-deviations-u",
        "initialize expected-gradient rm-correlation-u",
        "set rm-corr-pointer-u to null",
    ]
    for j, (v, u, g) in enumerate(zip(values, deviations, grads, strict=True), 1):
        cob += [
            f"move {v} to rm-value-u({j})",
            f"move {u} to rm-std-dev-u({j})",
            f"move {g} to eg({j})",
        ]
    cob += [f"move {std} to expected-std"]
    if corr:
        for j, c in enumerate(corr, 1):
            cob += [f"move {c} to rm-corr-u({j})"]
        cob += ["set rm-corr-pointer-u to address of rm-correlation-u"]
    if influence:
        cob += [
            f'call static "{cname}" using',
            "  by value " + " ".join(f"rm-value-u({j})" for j in range(1, n + 1)),
            "  by reference plain-output rm-beams-error-detail returning rm-status-u",
            "end-call",
            f"perform rm-beams-{name.replace('_', '-')}-u",
            "move 1 to field-index",
        ]
    else:
        cob += ["initialize rm-beams-beam", f"move {kind} to beam-kind rm-kind-u"]
        for j in range(1, k + 1):
            cob += [f"move rm-value-u({j}) to beam-arg({j})"]
        cob += [f'call static "{cname}" using', "  by reference rm-beams-beam"]
        if n > k:
            cob += ["  by value " + " ".join(f"rm-value-u({j})" for j in range(k + 1, n + 1))]
        cob += [
            "  by reference plain-output rm-beams-error-detail returning rm-status-u",
            "end-call",
            f"perform rm-beams-{op}-u",
            f"move {FIELDS[op].index(field) + 1} to field-index",
        ]
    cob += ["perform check-reference"]


def _influence(
    ada: list[str],
    cname: str,
    corr: list[str] | None,
    deviations: list[str],
    f: list[str],
    grads: list[str],
    n: int,
    name: str,
    rownum: int,
    std: str,
    values: list[str],
) -> None:
    args = ", ".join(f"m({j})" for j in range(1, n + 1))
    pargs = ", ".join(f"m({j})%value" for j in range(1, n + 1))
    f += [
        f"  status = {cname}({args}, result, correlation=corr(1:{n},1:{n}))",
        f"  if (status /= 0) error stop 'reference {rownum}'",
        f"  status = {cname}({pargs}, plain)",
    ]
    aname = "Influence_" + name.removeprefix("influence_").title()
    aargs = ", ".join(
        f"B.Measured'({anum(v)}, {anum(u)})" for v, u in zip(values, deviations, strict=True)
    )
    ada += [
        f"   --  Reference row {rownum}",
        f"   R := B.{aname}",
        f"     ({aargs}" + (");" if not corr else ","),
    ]
    if corr:
        ada += [
            "      ["
            + ",\n       ".join(
                "[" + ", ".join(anum(x) for x in corr[j * n : (j + 1) * n]) + "]" for j in range(n)
            )
            + "]);"
        ]
    ada += [
        f"   P := B.{aname} ({', '.join(map(anum, values))});",
        "   Check (["
        + ", ".join(map(anum, grads))
        + (", others => 0.0" if n < 5 else "")
        + f"], {anum(std)});",
    ]


def _beam(chunks: list[str], cname: str, f: list[str], n: int, rownum: int) -> None:
    kind = KIND[chunks[0]]
    op = chunks[1]
    field = chunks[2]
    k = 3 if kind in [0, 5, 6] else 2
    f += [
        f"  beam%kind = {kind}",
        "  beam%args = m(1:4)",
        "  pb%kind = beam%kind",
        "  pb%args = 0",
        f"  pb%args(1:{k}) = m(1:{k})%value",
    ]
    obj = {"reactions": "r", "at": "a", "extremes": "e"}[op]
    pobj = {"reactions": "pr", "at": "pa", "extremes": "pe"}[op]
    extra = ", ".join(f"m({j})" for j in range(k + 1, n + 1))
    pextra = ", ".join(f"m({j})%value" for j in range(k + 1, n + 1))
    f += [
        f"  status = {cname}(beam, "
        + (extra + ", " if extra else "")
        + f"{obj}, correlation=corr(1:{n},1:{n}))",
        f"  if (status /= 0) error stop 'reference {rownum}'",
    ]
    member = field + "_value" if op == "extremes" and field in ["moment", "deflection"] else field
    f += [
        f"  result = {obj}%{member}",
        f"  status = {cname}(pb, " + (pextra + ", " if pextra else "") + f"{pobj})",
        f"  plain = {pobj}%{member}",
    ]


def generate() -> None:
    """Write executable reference replays for each binding."""
    f = [
        "! Generated by tools/language_uncertain_tests.py from the oracle table.",
        "program uncertain_reference",
        "  use ricemath_beams",
        "  implicit none",
        "  type(measured) :: m(7)",
        "  type(measured_beam) :: beam",
        "  type(rm_beams_beam) :: pb",
        "  type(uncertain_value) :: result",
        "  type(uncertain_reactions) :: r",
        "  type(uncertain_at) :: a",
        "  type(uncertain_extremes) :: e",
        "  type(rm_beams_reactions_t) :: pr",
        "  type(rm_beams_response) :: pa",
        "  type(rm_beams_extremes_t) :: pe",
        "  real(c_double) :: plain, expected(7), corr(7,7)",
        "  integer(c_int32_t) :: status",
        "  integer :: j",
    ]
    ada = [
        "--  Generated by tools/language_uncertain_tests.py from the oracle table.",
        "with Ada.Text_IO;",
        "with Ricemath_Beams.Influence;",
        "with Ricemath_Beams.Floats;",
        "procedure Uncertain_Reference is",
        "   package B is new Ricemath_Beams.Influence (Long_Float);",
        "   package F is new Ricemath_Beams.Floats (Long_Float);",
        "   use type Interfaces.Unsigned_64;",
        "   R : B.Uncertain_Result;",
        "   P : B.Result;",
        "   procedure Check (Expected : B.Gradient_Vector; U : Long_Float) is",
        "   begin",
        "      pragma Assert (R.Success and then P.Success);",
        "      pragma Assert (F.To_Bits (B.Value (R)) = F.To_Bits (P.Value));",
        "      for J in Expected'Range loop",
        "         pragma Assert (abs (R.Gradient (J) - Expected (J))",
        "           <= 1.0E-9 * abs (Expected (J)) + 1.0E-45);",
        "      end loop;",
        "      pragma Assert (abs (R.Std_Dev - U) <= 1.0E-9 * abs (U) + 1.0E-45);",
        "   end Check;",
        "begin",
    ]
    ada.insert(1, "with Interfaces;")
    cob = [
        "       >>source format free",
        "*> Generated by tools/language_uncertain_tests.py from the oracle table.",
        "identification division.",
        "program-id. uncertain-reference.",
        "data division.",
        "working-storage section.",
        'copy "rm-types.cpy".',
        'copy "rm-uncertain.cpy".',
        "01 expected-gradient.",
        "  02 eg usage comp-2 occurs 7.",
        "01 expected-std usage comp-2.",
        "01 plain-output.",
        "  02 plain-value usage comp-2 occurs 4.",
        "01 test-j binary-long.",
        "01 input-count binary-long.",
        "01 field-index binary-long.",
        "01 grad-index binary-long.",
        "01 test-row binary-long.",
        "01 delta-value usage comp-2.",
        "01 tolerance-value usage comp-2.",
        "01 largest-gradient usage comp-2.",
        "01 note-text based pic x(256).",
        "procedure division.",
    ]

    for rownum, (name, vs, us, cs, gs, std) in enumerate(rows, 1):
        values = vs.split(",")
        deviations = us.split(",")
        grads = gs.split(",")
        n = len(values)
        influence = name.startswith("influence_")
        chunks = name.split(":")
        cname = "rm_beams_" + (name if influence else chunks[1])
        corr = None if cs == "none" else cs.split(",")
        kind = KIND.get(chunks[0], 0)
        op = chunks[1] if not influence else ""
        field = chunks[2] if not influence else ""
        k = 3 if kind in [0, 5, 6] else 2
        _fortran_inputs(corr, deviations, f, n, name, rownum, values)
        if influence:
            _influence(ada, cname, corr, deviations, f, grads, n, name, rownum, std, values)
        else:
            _beam(chunks, cname, f, n, rownum)
        _fortran_checks(f, grads, n, rownum, std)
        _cobol_row(
            cname,
            cob,
            corr,
            deviations,
            field,
            grads,
            influence,
            k,
            kind,
            n,
            name,
            op,
            rownum,
            std,
            values,
        )
    f += ['  print *, "Fortran uncertainty reference: 360 rows passed"', "end program"]
    ada += [
        '   Ada.Text_IO.Put_Line ("Ada uncertainty reference: 60 rows passed");',
        "end Uncertain_Reference;",
    ]
    cob += [
        'display "COBOL uncertainty reference: 360 rows passed"',
        "goback.",
        "check-reference.",
        "  if rm-status-u not = 0 perform failed end-if",
        "  if rm-out-value-u(field-index) not = plain-value(field-index) perform failed end-if",
        "  compute largest-gradient = 0",
        "  perform varying test-j from 1 by 1 until test-j > input-count",
        "    compute largest-gradient = function max(largest-gradient, function abs(eg(test-j)))",
        "  end-perform",
        "  perform varying test-j from 1 by 1 until test-j > input-count",
        "    compute grad-index = (field-index - 1) * input-count + test-j",
        "    compute delta-value = function abs(rm-gradient-u(grad-index) - eg(test-j))",
        "    compute tolerance-value = 0.000000001 * function abs(eg(test-j))",
        "       + 64 * 0.0000000000000002220446049250313 * largest-gradient",
        "    if delta-value > tolerance-value perform failed end-if",
        "  end-perform",
        "  compute delta-value = function abs(rm-out-std-dev-u(field-index) - expected-std)",
        "  compute tolerance-value = 0.000000001 * function abs(expected-std) + 1.0E-45",
        "  if delta-value > tolerance-value perform failed end-if.",
        "failed.",
        '  display "g " rm-gradient-u(grad-index) " expected g " eg(test-j)',
        '  display "reference failed: " test-row',
        '  display "status " rm-status-u " value " rm-out-value-u(field-index)',
        '    " plain " plain-value(field-index)',
        '  display "std " rm-out-std-dev-u(field-index) " expected " expected-std',
        '  display "gradient error " delta-value " tolerance " tolerance-value',
        "  move 1 to return-code",
        "  stop run.",
        'copy "rm-uncertain-calls.cpy".',
    ]
    (ROOT / "fortran/test/uncertain_reference.f90").write_text("\n".join(f) + "\n")
    (ROOT / "ada/tests/uncertain_reference.adb").write_text("\n".join(ada) + "\n")
    cobtext = "\n".join(cob) + "\n"
    cobtext = cobtext.replace('\n    " plain "', ' " plain "')
    cobtext = re.sub(r"(?m)^(\s*display .*?)(\.)?$", r"\1 end-display\2", cobtext)
    cobtext = re.sub(r"(?m)^(\s*compute .*?)(?=\n(?!       \+))", r"\1 end-compute", cobtext)
    cobtext = cobtext.replace(" * largest-gradient\n", " * largest-gradient end-compute\n")
    cobtext = re.sub(
        r"(?m)^move (-?[0-9.]+(?:[eE][-+]?[0-9]+)?) to ",
        lambda m: "move " + (format(Decimal(m[1]), ".25E") if len(m[1]) > 30 else m[1]) + " to ",
        cobtext,
    )
    (ROOT / "cobol/tests/uncertain_reference.cob").write_text(cobtext)


if __name__ == "__main__":
    generate()
