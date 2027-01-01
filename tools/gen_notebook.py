"""Make notebooks/first_steps.ipynb from notebooks/first_steps.md (standard library only).

The Markdown file holds ordinary paragraphs and ```python fenced blocks. Each run of text becomes a
Markdown cell; each fenced block becomes a code cell. The code cells run one after the other in one
namespace. Their printed text and the value of a last expression are stored as outputs.
Lines that start with "%" are kept in the source but not run.

Usage:
  python3 tools/gen_notebook.py           write the notebook
  python3 tools/gen_notebook.py --check   fail when stored and generated notebook bytes differ

The code needs the package on the path (PYTHONPATH=python and RICEMATH_BEAMS_LIB set,
as in the gate).
"""

import ast
import builtins
import contextlib
import hashlib
import io
import json
import sys
from pathlib import Path
from types import FunctionType

ROOT = Path(__file__).resolve().parent.parent
SOURCE = ROOT / "notebooks" / "first_steps.md"
TARGET = ROOT / "notebooks" / "first_steps.ipynb"
FENCE = "```"


def parse(text: str) -> list[tuple[str, str]]:
    """Split the Markdown text into (kind, source) pairs; kind is 'markdown' or 'code'."""
    cells = []
    text_lines = []
    code_lines = None
    for line in text.splitlines():
        stripped = line.strip()
        if code_lines is None:
            if stripped == FENCE + "python":
                if any(item.strip() for item in text_lines):
                    cells.append(("markdown", "\n".join(text_lines).strip("\n")))
                text_lines = []
                code_lines = []
            else:
                text_lines.append(line)
        elif stripped == FENCE:
            cells.append(("code", "\n".join(code_lines)))
            code_lines = None
        else:
            code_lines.append(line)
    if code_lines is not None:
        raise SystemExit("gen_notebook: ERROR: unclosed code block in " + str(SOURCE))
    if any(item.strip() for item in text_lines):
        cells.append(("markdown", "\n".join(text_lines).strip("\n")))
    return cells


def run_source(source: str, namespace: dict) -> tuple[str, str | None]:
    """Run one code cell in the namespace. Return (printed text, repr of last value or None)."""
    lines = [line for line in source.split("\n") if not line.startswith("%")]
    tree = ast.parse("\n".join(lines))
    last = None
    if tree.body and isinstance(tree.body[-1], ast.Expr):
        final = tree.body.pop()
        if isinstance(final, ast.Expr):
            last = ast.Expression(final.value)
    buffer = io.StringIO()
    with contextlib.redirect_stdout(buffer):
        # Notebook cells are trusted repository code and deliberately share globals.
        # Module code runs with this same mapping for globals and locals.
        code = compile(tree, "<cell>", "exec")
        namespace.setdefault("__builtins__", builtins.__dict__)
        FunctionType(code, namespace)()
        value = None
        if last is not None:
            value = FunctionType(compile(last, "<cell>", "eval"), namespace)()
    return buffer.getvalue(), (None if value is None else repr(value))


def split_lines(text: str) -> list[str]:
    """Split text into the line list that nbformat stores (each line keeps its newline)."""
    return text.splitlines(keepends=True)


def cell_id(index: int, kind: str, source: str) -> str:
    """Return a stable id from the position and content for reproducible bytes."""
    return hashlib.sha256(f"{index}:{kind}:{source}".encode()).hexdigest()[:16]


def build(text: str) -> dict:
    """Return the notebook as a dict, with outputs from running the code cells."""
    namespace = {"__name__": "__notebook__"}
    cells = []
    count = 0
    for index, (kind, source) in enumerate(parse(text)):
        cell = {
            "cell_type": kind,
            "id": cell_id(index, kind, source),
            "metadata": {},
            "source": split_lines(source),
        }
        if kind == "code":
            count += 1
            stdout, value = run_source(source, namespace)
            outputs = []
            if stdout:
                outputs.append(
                    {"name": "stdout", "output_type": "stream", "text": split_lines(stdout)}
                )
            if value is not None:
                outputs.append(
                    {
                        "data": {"text/plain": split_lines(value)},
                        "execution_count": count,
                        "metadata": {},
                        "output_type": "execute_result",
                    }
                )
            cell["execution_count"] = count
            cell["outputs"] = outputs
        cells.append(cell)
    return {
        "cells": cells,
        "metadata": {
            "kernelspec": {"display_name": "Python 3", "language": "python", "name": "python3"},
            "language_info": {"name": "python"},
        },
        "nbformat": 4,
        "nbformat_minor": 5,
    }


def render(text: str) -> str:
    """Return the notebook file text."""
    return json.dumps(build(text), indent=1, ensure_ascii=False, sort_keys=True) + "\n"


def main(argv: list[str]) -> int:
    """Write or check the generated notebook and return an exit status."""
    rendered = render(SOURCE.read_text(encoding="utf-8"))
    if "--check" in argv:
        stored = TARGET.read_text(encoding="utf-8") if TARGET.exists() else ""
        if stored != rendered:
            print(
                "gen_notebook: ERROR: notebooks/first_steps.ipynb is not the generated notebook;"
                " run python3 tools/gen_notebook.py",
                file=sys.stderr,
            )
            return 1
        print("gen_notebook: notebook matches its source")
        return 0
    TARGET.write_text(rendered, encoding="utf-8")
    print("gen_notebook: wrote notebooks/first_steps.ipynb")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
