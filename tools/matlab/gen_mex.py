"""Generate MEX adapters and wrappers; --check, --list, or --list-skipped inspect them."""

import difflib
import re
import sys
from pathlib import Path
from typing import NamedTuple

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "matlab/generated"
COPYRIGHT = "Copyright (c) 2026 Kevin J. Rice"
UNITS = {
    "e": "force/length^2",
    "i": "length^4",
    "case_kind": "dimensionless (integer 0..7)",
    "load": "force for point cases, force/length for uniform cases",
}


class Export(NamedTuple):
    """A scalar export with its C output type and fields."""

    name: str
    inputs: list[str]
    output: str
    fields: list[str]
    params: tuple[str, ...] = ()
    mode: int = 0


def parse(text: str) -> tuple[list[Export], list[str]]:
    """Read scalar, beam, slice and caller-buffer signatures from the header."""
    structs = {
        alias: fields.replace(" ", "").split(",") + (["has_span_ratio"] if flag else [])
        for fields, flag, alias in re.findall(
            r"typedef struct \w+ \{ (?:double|float) ([\w, ]+);"
            r"( int32_t has_span_ratio;)? \} (\w+);",
            text,
        )
    }
    text = re.sub(r",\n\s+", ", ", text)  # a prototype may continue on a second line
    exports, skipped = [], []
    for name, params in re.findall(r"^int32_t rm_beams_(\w+)\((.*)\);$", text, re.MULTILINE):
        if name.endswith(("_ratio", "_i64")) and re.search(
            rf"\brm_beams_{name.rsplit('_', 1)[0]}\(", text
        ):
            # The forms of this language come with its own task.
            skipped.append("rm_beams_" + name)
            continue
        args = params.split(", ")
        if name == "error_kind":
            continue  # Decoding is internal; the gateway exposes errors as identifiers.
        inputs = [re.fullmatch(r"(?:double|float|int32_t) (\w+)", arg) for arg in args[:-2]]
        output = re.fullmatch(r"(\w+) \*out", args[-2]) if len(args) >= 2 else None
        if (
            not all(inputs)
            or not output
            or args[-1] != "rm_beams_error_detail *detail"
            or output[1] not in {"double", "float", *structs}
        ):
            if output and output[1] in structs:
                public = []
                for arg in args[:-2]:
                    typ, key = arg.rsplit(" ", 1)
                    key = key.lstrip("*")
                    if key in {
                        "count",
                        "n",
                        "axle_count",
                        "spacing_count",
                        "support_count",
                    }:
                        continue
                    if "stiffness_span" in typ:
                        public.extend(["spans", "supports", "loads"])
                        continue
                    if "stiffness" in name and key == "supports":
                        continue
                    public.extend(
                        ["length", "supports", "loads"] if "loaded_beam" in typ else [key]
                    )
                mode = (
                    2
                    if name.replace("_f32", "")
                    in {
                        "continuous_span_ends",
                        "continuous_extremes",
                        "stiffness_solve",
                    }
                    else 1
                )
                exports.append(
                    Export(
                        name,
                        public,
                        output[1],
                        structs[output[1]],
                        tuple(args[:-2]),
                        mode,
                    )
                )
            else:
                skipped.append("rm_beams_" + name)
        else:
            exports.append(
                Export(
                    name,
                    [m[1] for m in inputs if m],
                    output[1],
                    structs.get(output[1], []),
                )
            )
    return sorted(exports), skipped


def adapter(export: Export) -> str:
    """Render one precision-specific C call, writing results only on success."""
    name, inputs, output, fields, _, _ = export
    if export.mode:
        return array_adapter(export)
    scalar = "float" if name.endswith("_f32") else "double"
    args = ", ".join(
        f"(int32_t)integer_element(a[{n}], mxGetNumberOfElements(a[{n}]) == 1 ? 0 : k, 8)"
        if key == "case_kind"
        else f"({scalar})value_at(a[{n}], k)"
        for n, key in enumerate(inputs)
    )
    values = [f"r.{field}" for field in fields] or ["r"]
    stores = " ".join(f"o[{n}] = (double){v};" for n, v in enumerate(values))
    return (
        f"static int32_t call_{name}(const mxArray *const *a, size_t k, "
        f"double *o, rm_beams_error_detail *d) {{\n"
        f"    {output} r;\n    int32_t rc = rm_beams_{name}({args}, &r, d);\n"
        f"    if (rc == 0) {{ {stores} }}\n    return rc;\n}}\n"
    )


def array_adapter(export: Export) -> str:
    """Marshal typed slices and records, with buffer lengths from the C contract."""
    name, _, _, _, params, _ = export
    scalar = "float" if name.endswith("_f32") else "double"
    index, lines, args, cleanup = 0, ["    (void)k;"], [], []
    for param in params:
        typ, key = param.rsplit(" ", 1)
        pointer = key.startswith("*")
        key = key.lstrip("*")
        if "stiffness_span" in typ:
            lines.extend(stiffness_records(scalar, index))
            cleanup += ["mxFree(spans); mxFree(loads); mxFree(supports);"]
            args += ["spans"]
            index += 3
            continue
        if key == "supports" and "stiffness" in name:
            args.append("supports")
            continue
        if key in {"n", "count", "axle_count", "spacing_count", "support_count"}:
            args.append(
                {
                    "support_count": "supports_n",
                    "n": "spans_n",
                    "count": "couples_n",
                    "axle_count": "axles_n",
                    "spacing_count": "spacings_n",
                }[key]
            )
            continue
        a = f"a[{index}]"
        if "loaded_beam" in typ:
            load_type = "rm_beams_load_f32" if scalar == "float" else "rm_beams_load"
            lines.extend(
                record_array(
                    load_type,
                    "loads",
                    ["kind", "args[0]", "args[1]", "args[2]", "args[3]"],
                    index + 2,
                    scalar,
                )
            )
            lines.append(
                f"    {typ[6:]} beam = {{({scalar})scalar_value({a}), "
                f"(uint32_t)integer_value(a[{index + 1}], UINT32_MAX), loads, loads_n}};"
            )
            cleanup.append("mxFree(loads);")
            args.append("&beam")
            index += 3
            continue
        if pointer:
            ctype = typ.removeprefix("const ")
            if "span_load" in typ:
                members = ["length", "w", "p", "a"]
                lines.extend(record_array(ctype, key, members, index, scalar))
            elif "rm_beams_beam" in typ:
                lines.extend(
                    (
                        f"    require_size({a}, 5);",
                        (
                            f"    {ctype} beam = {{"
                            f"(uint32_t)integer_element({a}, 0, UINT32_MAX), {{0}}}};"
                        ),
                        (
                            f"    for (size_t q = 0; q < 4; q++) "
                            f"beam.args[q] = ({scalar})value_at({a}, q + 1);"
                        ),
                    )
                )
                args.append("&beam")
                index += 1
                continue
            else:
                lines.extend(
                    (
                        f"    size_t {key}_n = vector_size({a});",
                        f"    {ctype} *{key} = mxCalloc({key}_n + 1, sizeof *{key});",
                        (
                            f"    for (size_t q = 0; q < {key}_n; q++) "
                            f"{key}[q] = ({scalar})value_at({a}, q);"
                        ),
                    )
                )
            cleanup.append(f"mxFree({key});")
            args.append(key)
        else:
            value = (
                f"integer_value({a}, SIZE_MAX)"
                if typ == "size_t"
                else f"({scalar})scalar_value({a})"
            )
            args.append(value)
        index += 1
    return adapter_tail(export, lines, args, cleanup)


def adapter_tail(export: Export, lines: list[str], args: list[str], cleanup: list[str]) -> str:
    """Close a typed adapter: call the C function and copy the records out."""
    name, _, output, fields, _, mode = export
    count = "spans_n" if mode == 2 else "1"
    lines.extend(
        (
            f"    {output} r[{16 if mode == 2 else 1}];",
            f"    int32_t rc = rm_beams_{name}({', '.join(args)}, r, d);",
        )
    )
    stores = " ".join(
        f"o[q * {len(fields)} + {n}] = (double)r[q].{f};" for n, f in enumerate(fields)
    )
    lines.extend(
        (
            f"    if (rc == 0) {{ for (size_t q = 0; q < {count}; q++) {{ {stores} }} }}",
            "    " + " ".join(cleanup),
            "    return rc;",
        )
    )
    return (
        f"static int32_t call_{name}(const mxArray *const *a, size_t k, "
        f"double *o, rm_beams_error_detail *d) {{\n" + "\n".join(lines) + "\n}\n"
    )


def stiffness_records(scalar: str, index: int) -> list[str]:
    """Read span rows [length e i], node codes and load rows [span kind args(1:4)], zero-based."""
    load_type = "rm_beams_load_f32" if scalar == "float" else "rm_beams_load"
    span_type = "rm_beams_stiffness_span_f32" if scalar == "float" else "rm_beams_stiffness_span"
    a, b, c = (f"a[{index + n}]" for n in range(3))
    return [
        f"    size_t spans_n = matrix_rows({a}, 3, 16);",
        f"    size_t supports_n = vector_size({b});",
        (
            f"    size_t loads_n = mxGetNumberOfElements({c}) == 0 ? 0 : "
            f"matrix_rows({c}, 6, SIZE_MAX);"
        ),
        f"    {span_type} *spans = mxCalloc(spans_n + 1, sizeof *spans);",
        f"    {load_type} *loads = mxCalloc(loads_n + 1, sizeof *loads);",
        "    uint32_t *supports = mxCalloc(supports_n + 1, sizeof *supports);",
        "    for (size_t q = 0; q < supports_n; q++) {",
        f"        supports[q] = (uint32_t)integer_element({b}, q, UINT32_MAX);",
        "    }",
        "    size_t used = 0;",
        "    for (size_t q = 0; q < spans_n; q++) {",
        f"        spans[q].length = ({scalar})value_at({a}, q);",
        f"        spans[q].e = ({scalar})value_at({a}, q + spans_n);",
        f"        spans[q].i = ({scalar})value_at({a}, q + 2 * spans_n);",
        "        spans[q].loads = loads + used;",
        "        spans[q].count = 0;",
        "        for (size_t r = 0; r < loads_n; r++) {",
        f"            if (integer_element({c}, r, spans_n) != q) {{ continue; }}",
        f"            loads[used].kind = (uint32_t)integer_element({c}, r + loads_n, UINT32_MAX);",
        "            for (size_t m = 0; m < 4; m++) {",
        f"                loads[used].args[m] = ({scalar})value_at({c}, r + (2 + m) * loads_n);",
        "            }",
        "            used++;",
        "            spans[q].count++;",
        "        }",
        "    }",
    ]


def record_array(ctype: str, key: str, members: list[str], index: int, scalar: str) -> list[str]:
    """Read one C record per MATLAB matrix row, without aliasing C layouts."""
    a = f"a[{index}]"
    limit = 16 if key == "spans" else "SIZE_MAX"
    lines = [
        f"    size_t {key}_n = matrix_rows({a}, {len(members)}, {limit});",
        f"    {ctype} *{key} = mxCalloc({key}_n + 1, sizeof *{key});",
    ]
    stores = " ".join(
        f"{key}[q].{f} = "
        + (
            f"(uint32_t)integer_element({a}, q, UINT32_MAX);"
            if f == "kind"
            else f"({scalar})value_at({a}, q + {n} * {key}_n);"
        )
        for n, f in enumerate(members)
    )
    lines.append(f"    for (size_t q = 0; q < {key}_n; q++) {{ {stores} }}")
    return lines


def wrapper(name: str, inputs: list[str], fields: list[str]) -> str:
    """Render public help and the common gateway call, including metadata commands."""
    args = ", ".join(inputs)
    call = "".join(f", {arg}" for arg in inputs)
    help_inputs = "\n".join(
        f"%   {arg}: real array, units {UNITS.get(arg, 'length')}" for arg in inputs
    )
    if any(x in inputs for x in ("axles", "spans", "beam", "loads")):
        help_inputs += "\n%   axles, spacings, couples: real vectors; empty where C allows."
        help_inputs += "\n%   spans: N-by-4 [length w p a], 1 <= N <= 16; span index is zero-based."
        help_inputs += "\n%   stiffness: spans N-by-3 [length e i]; supports 1-by-(N+1) node codes"
        help_inputs += "\n%   (0 free, 1 pinned, 2 fixed); loads M-by-6 [span kind args(1:4)]."
        help_inputs += "\n%   beam: [kind args(1:4)]; loads: N-by-5 [kind args(1:4)]."
        help_inputs += "\n%   Other inputs are scalars; buffer result fields are column vectors."
    return f"""function [r, err] = {name}({args})
% {name.upper()}  C library {name.replace("_", " ")}.
%   r = ricemath.beams.{name}({args})
{help_inputs}
%   Scalars broadcast; shape and precision are kept. Any single input selects _f32.
%   Output: {", ".join(fields) or "value"} (C field names for structs).
%   Errors: ricemath:beams:<kind name> with C detail; argument for bad inputs.
%   {COPYRIGHT}
    if nargout > 1
        [r, err] = ricemath_beams_call('{name}'{call});
    else
        r = ricemath_beams_call('{name}'{call});
    end
end
"""


def generate(text: str) -> tuple[dict[Path, str], list[str], list[str]]:
    """Build the dispatch table and namespace files from the header."""
    exports, skipped = parse(text)
    bound = [e for e in exports if not e.name.endswith("_f32")]
    table = ["/* Generated by tools/matlab/gen_mex.py; do not edit. */\n"]
    table.extend(
        adapter(e).replace("(double)", "") if not e.name.endswith("_f32") else adapter(e)
        for e in exports
    )
    table.append("static const rm_mex_entry rm_mex_table[] = {\n")
    for name, inputs, _, fields, _, mode in bound:
        names = ", ".join(f'"{f}"' for f in fields) or "0"
        table.append(
            f'    {{"{name}", {len(inputs)}, {len(fields)}, {{{names}}}, '
            f"call_{name}, call_{name}_f32, {mode}}},\n"
        )
    commands = [Export(name, [], "", []) for name in ("version", "functions")]
    files = {
        OUT / "+ricemath/+beams" / f"{e.name}.m": wrapper(e.name, e.inputs, e.fields)
        for e in [*bound, *commands]
    }
    files[OUT / "ricemath_beams_mex_table.h"] = "".join(table) + "};\n"
    files[OUT / "miss_hit.cfg"] = "enable: false\n"
    return files, [e.name for e in bound], skipped


def uncertainty_table() -> str:
    """Generate precision adapters for the optional uncertainty ABI."""
    text = ["/* Generated by tools/matlab/gen_mex.py; do not edit. */\n"]
    rows = [
        ("reactions", True, 4, ["force_a", "force_b", "moment_a", "moment_b"]),
        ("at", True, 4, ["shear", "moment", "slope", "deflection"]),
        (
            "extremes",
            True,
            4,
            ["moment_value", "moment_x", "deflection_value", "deflection_x"],
        ),
    ]
    rows += [
        ("influence_" + name, False, 1, ["value"])
        for name in (
            "reaction_a",
            "reaction_b",
            "shear",
            "moment",
            "deflection",
            "slope",
        )
    ]
    for name, beam, count, _ in rows:
        for scalar, suffix in (("double", ""), ("float", "_f32")):
            text.append(
                f"static int32_t uncertain_{name}{suffix}(uint32_t kind, size_t n, "
                "const double *v, const double *u, double *ov, double *os, "
                "int32_t *on, double *og, rm_beams_error_detail *d) {\n"
            )
            if not beam:
                text.append("    (void)kind;\n")
            text.extend(
                (
                    (
                        f"    {scalar} a[6] = {{0}}, b[6] = {{0}}, x[4] = {{0}}, "
                        "y[4] = {0}, g[24] = {0};\n"
                    ),
                    (
                        f"    for (size_t k = 0; k < n; k++) {{ "
                        f"a[k] = ({scalar})v[k]; b[k] = ({scalar})u[k]; }}\n"
                    ),
                )
            )
            lead = "kind, " if beam else ""
            text.extend(
                (
                    (
                        f"    int32_t rc = rm_beams_{name}{suffix}_propagate("
                        f"{lead}a, b, NULL, x, y, on, g, d);\n"
                    ),
                    (
                        f"    if (rc == 0) {{ for (size_t k = 0; k < {count}; k++) {{ "
                        "ov[k] = x[k]; os[k] = y[k]; } "
                        f"for (size_t k = 0; k < {count} * n; k++) {{ og[k] = g[k]; }} }}\n"
                        "    return rc;\n}\n"
                    ),
                )
            )
    text.append("static const rm_uncertain_entry rm_uncertain_table[] = {\n")
    for name, beam, count, fields in rows:
        names = ", ".join(f'"{f}"' for f in fields)
        nin = (
            0
            if beam
            else 2
            if name.endswith(("reaction_a", "reaction_b"))
            else 5
            if name.endswith(("deflection", "slope"))
            else 3
        )
        text.append(
            f'    {{"{name}", {nin}, {count}, {{{names}}}, '
            f"uncertain_{name}, uncertain_{name}_f32}},\n"
        )
    return "".join(text) + "};\n"


def main(argv: list[str]) -> int:
    """Write generated files or check their contents without writing."""
    files, names, skipped = generate((ROOT / "capi/include/ricemath_beams.h").read_text())
    files[OUT / "ricemath_beams_uncertain_table.h"] = uncertainty_table()
    mode = argv[1:]
    if mode in (["--list"], ["--list-skipped"]):
        selected = names if mode == ["--list"] else skipped
        if selected:
            print("\n".join(selected))
        return 0
    if mode not in ([], ["--check"]):
        print(__doc__)
        return 2
    errors = []
    for path, content in files.items():
        if not mode:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(content)
        elif (old := path.read_text() if path.exists() else "") != content:
            errors.extend(
                difflib.unified_diff(
                    old.splitlines(),
                    content.splitlines(),
                    str(path),
                    "generated",
                    lineterm="",
                )
            )
    errors.extend(
        f"stale file: {p}" for p in sorted(OUT.rglob("*")) if p.is_file() and p not in files
    )
    print("\n".join(errors) if errors else "generated files match the C header")
    return int(bool(errors))


if __name__ == "__main__":
    sys.exit(main(sys.argv))
