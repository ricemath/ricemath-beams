"""Write the MEX gateway table and the ricemath.beams wrappers from capi/include/ricemath_beams.h.

Usage: gen_mex.py [--check | --list | --list-skipped]
No argument writes matlab/generated/. --check regenerates in memory and fails with a diff.
A function with a beam, slice, caller buffer or callback argument is skipped (later rows add them).
"""

import difflib
import re
import sys
from pathlib import Path
from typing import TypedDict


class Function(TypedDict):
    """Describe one scalar C export and its MATLAB adapter."""

    c: str
    base: str
    single: bool
    ins: list[str]
    fields: list[str]
    out: str


ROOT = Path(__file__).resolve().parents[2]
HEADER = ROOT / "capi" / "include" / "ricemath_beams.h"
OUT = ROOT / "matlab" / "generated"
COPYRIGHT = "Copyright (c) 2026 Kevin J. Rice"
SCALARS = ("double", "float")
UNITS = {
    "span": "length of the span (one length unit)",
    "section": "position of the section from the left end (same length unit)",
    "load_x": "position of the unit load from the left end (same length unit)",
    "e": "modulus of elasticity (force per area)",
    "i": "second moment of area (length^4)",
}
SUMMARY = {
    "reaction_a": "Influence ordinate of the reaction at support A",
    "reaction_b": "Influence ordinate of the reaction at support B",
    "shear": "Influence ordinate of the shear at a section",
    "moment": "Influence ordinate of the bending moment at a section",
    "deflection": "Influence ordinate of the deflection at a section",
    "slope": "Influence ordinate of the slope at a section",
}

PROTO = re.compile(r"^int32_t (rm_beams_\w+)\((.*)\);$", re.MULTILINE)
STRUCT = re.compile(r"typedef struct (\w+) \{([^{}]*)\} (\w+);")


def parse_structs(text: str) -> dict[str, list[str]]:
    """Return {typedef name: [field names]} for structs of scalar fields only."""
    found = {}
    for _, body, alias in STRUCT.findall(text):
        match = re.match(r"\s*(double|float) ([\w, ]+);\s*$", body)
        if match:
            found[alias] = [f.strip() for f in match.group(2).split(",")]
    return found


def classify(name: str, params: str, structs: dict[str, list[str]]) -> Function | None:
    """Return a function record, or None when the function is skipped."""
    args = [p.strip() for p in params.split(",")]
    if len(args) < 2 or not args[-1].startswith("rm_beams_error_detail *"):
        return None
    out = re.match(r"^(\w+) \*(\w+)$", args[-2])
    if (
        out is None
        or out.group(1) == "size_t"
        or out.group(1).startswith("rm_beams_beam")
    ):
        return None
    ins = []
    for arg in args[:-2]:
        scalar = re.match(r"^(?:double|float) (\w+)$", arg)
        if scalar is None:
            return None
        ins.append(scalar.group(1))
    fields = structs.get(out.group(1))
    if out.group(1) not in SCALARS and fields is None:
        return None
    single = name.endswith("_f32")
    base = name[: -len("_f32")] if single else name
    return {
        "c": name,
        "base": base,
        "single": single,
        "ins": ins,
        "fields": fields or [],
        "out": out.group(1),
    }


def parse(text: str) -> tuple[dict[str, dict[str, Function]], list[str]]:
    """Pair supported scalar exports by precision and list skipped exports."""
    structs = parse_structs(text)
    bound, skipped = {}, []
    for name, params in PROTO.findall(text):
        record = classify(name, params, structs)
        if record is None:
            skipped.append(name)
            continue
        entry = bound.setdefault(record["base"][len("rm_beams_") :], {})
        entry["f32" if record["single"] else "f64"] = record
    return bound, skipped


def call_function(short: str, record: Function) -> str:
    """C source of one adapter: doubles in, doubles out, the C export in between."""
    kind = "32" if record["single"] else "64"
    scalar = "float" if record["single"] else "double"
    ins = ", ".join(
        f"({scalar})a[{n}]" if record["single"] else f"a[{n}]"
        for n in range(len(record["ins"]))
    )
    head = (
        f"static int32_t call{kind}_{short}"
        "(const double *a, double *o, rm_beams_error_detail *d)"
    )
    if record["fields"]:
        ctype = record["out"]
        lines = [f"    {ctype} r;", f"    int32_t rc = {record['c']}({ins}, &r, d);"]
        lines.append("    if (rc == 0) {")
        for n, field in enumerate(record["fields"]):
            lines.append(f"        o[{n}] = (double)r.{field};")
        lines.append("    }")
        lines.append("    return rc;")
    else:
        lines = [
            f"    {scalar} r = 0;",
            f"    int32_t rc = {record['c']}({ins}, &r, d);",
        ]
        lines += [
            "    if (rc == 0) {",
            "        o[0] = (double)r;" if record["single"] else "        o[0] = r;",
            "    }",
            "    return rc;",
        ]
    return head + " {\n" + "\n".join(lines) + "\n}\n"


def table(bound: dict[str, dict[str, Function]]) -> str:
    """Render the C adapters and dispatch table."""
    out = [
        "/* Written by tools/matlab/gen_mex.py from capi/include/ricemath_beams.h. Do not edit. */",
        "",
    ]
    for short in sorted(bound):
        out.extend(call_function(short, bound[short][key]) for key in ("f64", "f32"))
    out.append("static const rm_mex_entry rm_mex_table[] = {")
    for short in sorted(bound):
        rec = bound[short]["f64"]
        fields = ", ".join(f'"{f}"' for f in rec["fields"]) or "0"
        out.append(
            f'    {{"{short}", {len(rec["ins"])}, {len(rec["fields"])}, '
            f"{{{fields}}}, call64_{short}, call32_{short}}},"
        )
    out += ["};", ""]
    return "\n".join(out)


def wrapper(short: str, record: Function) -> str:
    """Render a namespace wrapper with input, output, and error help."""
    ins = record["ins"]
    usage = f"r = ricemath.beams.{short}({', '.join(ins)})"
    lines = [
        f"function r = {short}({', '.join(ins)})",
        f"% {short.upper()}  {SUMMARY.get(short.removeprefix('influence_'), short)}.",
        f"%   {usage}",
        "%",
        "%   Inputs (real arrays; scalars broadcast; the input shape is kept):",
    ]
    lines.extend(f"%     {ident}  {UNITS.get(ident, 'value')}" for ident in ins)
    lines += [
        "%   Output:",
        "%     r  the ordinate, a double array; a single input gives single (the _f32 export)",
        "%   Errors:",
        "%     ricemath:beams:<kind name> with the error detail text of the C library, for",
        "%     example ricemath:beams:invalid_input; ricemath:beams:argument for a bad class.",
        "%",
        f"%   {COPYRIGHT}",
        f"    r = ricemath_beams_call('{short}'"
        + "".join(f", {i}" for i in ins)
        + ");",
        "end",
        "",
    ]
    return "\n".join(lines)


def command_wrapper(name: str, summary: str, usage: str) -> str:
    """Render a wrapper for a gateway metadata command."""
    return "\n".join(
        [
            f"function r = {name}()",
            f"% {name.upper()}  {summary}.",
            f"%   {usage}",
            "%",
            f"%   {COPYRIGHT}",
            f"    r = ricemath_beams_call('{name}');",
            "end",
            "",
        ]
    )


def generate(text: str) -> tuple[dict[Path, str], list[str], list[str]]:
    """Build generated file contents and export lists from the header text."""
    bound, skipped = parse(text)
    files = {OUT / "ricemath_beams_mex_table.h": table(bound)}
    files[OUT / "miss_hit.cfg"] = "enable: false\n"
    pkg = OUT / "+ricemath" / "+beams"
    for short in sorted(bound):
        files[pkg / f"{short}.m"] = wrapper(short, bound[short]["f64"])
    files[pkg / "version.m"] = command_wrapper(
        "version", "Version of the C library", "v = ricemath.beams.version()"
    )
    files[pkg / "functions.m"] = command_wrapper(
        "functions",
        "Names of the bound functions",
        "names = ricemath.beams.functions()",
    )
    return files, sorted(bound), skipped


def check_generated(files: dict[Path, str]) -> int:
    """Report differences and stale files without writing generated files."""
    bad = False
    for path, content in sorted(files.items()):
        old = path.read_text() if path.exists() else ""
        if old != content:
            bad = True
            diff = difflib.unified_diff(
                old.splitlines(), content.splitlines(), str(path), "generated", lineterm=""
            )
            print("\n".join(diff))
    for path in sorted(OUT.rglob("*")):
        if path.is_file() and path not in files:
            bad = True
            print(f"stale file: {path}")
    if bad:
        return 1
    print("generated files match the C header")
    return 0


def main(argv: list[str]) -> int:
    """Run generation, validation, or export listing selected by the command line."""
    text = HEADER.read_text()
    files, names, skipped = generate(text)
    mode = argv[1] if len(argv) > 1 else ""
    if mode == "--list":
        print("\n".join(names))
    elif mode == "--list-skipped":
        print("\n".join(skipped))
    elif mode == "--check":
        return check_generated(files)
    elif mode == "":
        for path, content in files.items():
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(content)
    else:
        print(__doc__)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
