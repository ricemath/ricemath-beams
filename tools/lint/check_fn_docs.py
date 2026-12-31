"""Check that every public function in src/**/*.rs has rustdoc sections.

Required: `# Usage`, `# Examples`, `# See also`, and `# Errors` when the
function returns a Result. Prints file:line and the missing sections.
Exit 1 when any section is missing. Standard library only.
"""
import re
import sys
from pathlib import Path

PUB_FN = re.compile(r"^\s*pub\s+(?:const\s+)?(?:unsafe\s+)?fn\s+(\w+)")
HEADING = re.compile(r"^\s*///\s*#\s+(.+?)\s*$")


def doc_block(lines: list[str], index: int) -> list[str]:
    """Return the /// lines above lines[index], skipping attributes."""
    out = []
    i = index - 1
    while i >= 0:
        text = lines[i].strip()
        if text.startswith("#["):
            i -= 1
        elif text.endswith("]"):
            # end of a multi-line attribute: skip up to its `#[` line
            while i >= 0 and not lines[i].strip().startswith("#["):
                i -= 1
            i -= 1
        elif text.startswith("///"):
            out.append(lines[i])
            i -= 1
        else:
            break
    return out


def signature(lines: list[str], index: int) -> str:
    """Return the signature text from `pub fn` up to the opening brace or semicolon."""
    parts = []
    for line in lines[index:index + 40]:
        parts.append(line)
        if "{" in line or line.rstrip().endswith(";"):
            break
    return " ".join(parts)


def check_file(path: Path) -> list[str]:
    """Return one problem line per public function with missing sections."""
    problems = []
    lines = path.read_text(encoding="utf-8").splitlines()
    in_tests = False
    for index, line in enumerate(lines):
        if re.match(r"^\s*#\[cfg\(test\)\]", line):
            in_tests = True
        if in_tests or not PUB_FN.match(line):
            continue
        headings = set()
        for doc in doc_block(lines, index):
            match = HEADING.match(doc)
            if match:
                headings.add(match.group(1))
        needed = ["Usage", "Examples", "See also"]
        sig = signature(lines, index)
        if re.search(r"->\s*(?:\w+::)*Result\b", sig):
            needed.insert(2, "Errors")
        missing = [name for name in needed if name not in headings]
        if missing:
            problems.append(f"{path}:{index + 1}: missing {', '.join('# ' + m for m in missing)}")
    return problems


def main() -> int:
    """Check every source file; return the exit code."""
    if len(sys.argv) > 1:
        root = Path(sys.argv[1]).resolve()
    else:
        root = Path(__file__).resolve().parent.parent.parent
    problems = []
    for path in sorted((root / "src").rglob("*.rs")):
        # The tool tools/gen_number_forms.py writes src/generated/ and its documentation.
        if path.parent.name == "generated":
            continue
        problems.extend(check_file(path))
    for problem in problems:
        print(problem.replace(str(root) + "/", ""))
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
