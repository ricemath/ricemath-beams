"""Generate JavaScript number forms from the checked inventory and existing declarations."""

import argparse
import csv
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
START = "// @generated number forms: tools/gen_wasm_number_forms.py"
END = "// end generated number forms"


def camel(name: str) -> str:
    """Use the established JavaScript spelling."""
    return re.sub(r"_([a-z])", lambda m: m[1].upper(), name)


def replace(text: str, content: str, anchor: str) -> str:
    """Replace one generated section, or insert it at its initial anchor."""
    section = START + "\n" + content + "\n" + END
    if START in text:
        return re.sub(re.escape(START) + r"[\s\S]*?" + re.escape(END), lambda _: section, text)
    return text.replace(anchor, section + "\n" + anchor, 1)


def generate() -> dict[Path, str]:
    """Build methods only for forms present in the inventory and the binding."""
    js_path = ROOT / "wasm/js/beams.js"
    ts_path = ROOT / "wasm/js/beams.d.ts"
    js, ts = js_path.read_text(), ts_path.read_text()
    declarations, methods = [], []
    with (ROOT / "docs/number-forms.tsv").open() as source:
        rows = list(csv.DictReader(source, delimiter="\t"))
    for row in rows:
        name = camel(row["function"])
        signature = re.search(rf"^  {name}\(([^\n]*)\): ([^;]+);", ts, re.MULTILINE)
        if not signature:
            if any(row[k] != "-" for k in ("f32", "ratio", "integer")):
                message = f"no JavaScript binding for {row['function']}"
                raise ValueError(message)
            continue
        for column, suffix in (("f32", "F32"), ("ratio", "Ratio"), ("integer", "I64")):
            if row[column] == "-":
                continue
            if column == "ratio" and row[column] != "rounded":
                message = "an exact form needs an exact ABI before it can be generated"
                raise ValueError(message)
            parameters = signature[1]
            if column != "f32":
                number_type = "bigint" if column == "integer" else "RatioInput"
                parameters = re.sub(r"\bnumber\b", number_type, parameters)
                parameters = parameters.replace(
                    "BeamCheckInput", f"ExactInputs<BeamCheckInput, {number_type}>"
                )
            declarations.append(f"  {name}{suffix}({parameters}): {signature[2]};")
            engine = "f32" if column == "f32" else "f64"
            mode = {"f32": "single", "ratio": "ratio", "integer": "integer"}[column]
            methods.append(
                f"    {name}{suffix}: (/** @type {{unknown[]}} */ ...args) => "
                f'numberForm({engine}.{name}, args, "{mode}"),'
            )
    assignments = "  for (const api of [f64, f32]) Object.assign(api, {\n"
    js = replace(js, assignments + "\n".join(methods) + "\n  });", "  return {\n    version,")
    anchor = "  call(name: string, what: What, args: ArrayLike<number>): Float64Array;"
    ts = replace(ts, "\n".join(declarations), anchor)
    return {js_path: js, ts_path: ts}


def main() -> int:
    """Write generated sections or report stale output."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    stale = []
    for path, content in generate().items():
        if args.check:
            if path.read_text() != content:
                stale.append(str(path.relative_to(ROOT)))
        else:
            path.write_text(content)
    for path in stale:
        print(f"stale generated number forms: {path}")
    return int(bool(stale))


if __name__ == "__main__":
    raise SystemExit(main())
