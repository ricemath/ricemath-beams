"""Reject rounded decimal text in the Rust files of tools/exact_scope.txt."""
# Exact fractions use integer operands; binary-exact literals pass. Marks: cited:
# and cited-begin:/cited-end for source values; exact-ok: for algorithm limits;
# exact-ok-begin:/exact-ok-end for mathematical constant tables with a formula.

import re
import sys
from fractions import Fraction
from pathlib import Path

HIDDEN = re.compile(
    r"(?P<line>//[^\n]*)|(?P<block>/\*)|"
    r'(?P<raw>(?:br|cr|r)(?P<hash>\#*)".*?"(?P=hash))|'
    r'(?P<string>(?:b|c)?"(?:[^"\\]|\\[\s\S])*")|'
    r"(?P<char>b?'(?:[^'\\\n]|\\(?:x[0-9a-fA-F]{2}|u\{[0-9a-fA-F_]+\}|[^\n]))')",
    re.DOTALL,
)
NUMBER = re.compile(
    r"(?P<base>0(?:x[0-9a-fA-F_]+|o[0-7_]+|b[01_]+)(?:[iu](?:8|16|32|64|128|size))?)|"
    r"(?P<decimal>[0-9][0-9_]*(?:\.(?![.a-zA-Z_])[0-9_]*)?"
    r"(?:[eE][+-]?[0-9][0-9_]*)?(?:f(?:32|64)|[iu](?:8|16|32|64|128|size))?)|"
    r"(?P<identifier>[a-zA-Z_][a-zA-Z_0-9]*)"
)
MARK = re.compile(r"^(cited|exact-ok)(-begin)?:\s*(.*)$")
FLOAT_SUFFIX = re.compile(r"f(?:32|64)$")


PASS_CASES = (
    "1.0 / 3.0",
    "0.5 + 1.5 + 0.125 + 1e3 + 1e0 + 2.0e1",
    "0.1; // cited: Smith 1990",
    "// cited-begin: Smith 1990\n0.1\n0.2\n// cited-end",
    "1e-18; // exact-ok: stop limit",
    "// exact-ok-begin: formula 4/405\n0.3\n// exact-ok-end",
    "7; 0xFF; 0b1; 0o7; 1_000",
    "pair.0 + pair.1.0; 1..2; 1.max(2); 3u8",
    '"0.1"; // 0.1\n/* outer /* 0.1 */ 0.1 */ r#"0.3"#',
    "3f64 + 2_f32 + 1_000.5",
    "#[cfg(test)]\n0.3",
    "fn f<'a>(x: &'a f64) {}",
    "1usize + 2_isize + 3u128 + 4_i64",
    "0xFF_u8 + 0xdead_beef + 0b1_0u32 + 0o7usize",
    "0.125_f32 + 1_024f64 + 1. + 125e-3",
    "let value_0_1 = 1.0; pair . 0 + pair.1.0; 1..=2",
    'r##"0.1 " 0.3"##; br#"0.3"#; cr"0.1"',
    '\'1\'; b\'2\'; "0.1"; b"0.2"; c"0.3"',
    r"'\\' + '\'' + '\x31' + '\u{31}'",
    "// exact-ok-begin: generator X\n0.1\n0.3\n// exact-ok-end\n0.5",
    "/* 0.1 /* 0.2 /* 0.3 */ 0.4 */ 0.6 */ 0.5",
    "0.5; // cited: documentation\n0.125",
    '"// cited-begin:"; /* // exact-ok: */ 0.5',
)
FAIL_CASES = (
    "0.3333333333333333",
    "0.1_f64",
    "0.1f32",
    "1e-7",
    "2.5e-3",
    "3.1_41",
    "1_000.1",
    "1.1e0",
    "0.1; // cited:",
    "0.1; // exact-ok:",
    "// cited-begin:",
    "// cited-begin: Smith 1990\n0.2\n// cited-end\n0.1",
    "0.1; // note: cited: x",
    "// exact-ok-begin:",
    "// cited:   ",
    "1.0; // exact-ok:   ",
    "// exact-ok-begin: formula X\n0.3\n// exact-ok-end\n0.1",
    "0..0.1",
    "1.0e-7f64",
    '"// cited: source"; 0.1',
    "/* // cited-begin: source */ 0.1",
    'r#"\n#[cfg(test)]\n"#;\n0.1',
    "/*\n#[cfg(test)]\n*/\n0.1",
    "fn f<'a>(x: &'a f64) { let value = 0.1; }",
    "let c = ''x'; 0.1",
)


def block_end(text: str, start: int) -> int:
    """Find the end of a possibly nested block comment."""
    depth = 1
    position = start + 2
    while position < len(text) and depth:
        pair = text[position : position + 2]
        if pair == "/*":
            depth += 1
            position += 2
        elif pair == "*/":
            depth -= 1
            position += 2
        else:
            position += 1
    return position


def rust_code(text: str) -> tuple[str, dict[int, str]]:
    """Blank comments and literals while retaining line numbers and line comments."""
    comments: dict[int, str] = {}
    pieces: list[str] = []
    position = 0
    line = 1
    while found := HIDDEN.search(text, position):
        before = text[position : found.start()]
        pieces.append(before)
        line += before.count("\n")
        end = block_end(text, found.start()) if found.lastgroup == "block" else found.end()
        hidden = text[found.start() : end]
        if found.lastgroup == "line":
            comments[line] = hidden[2:].strip()
        pieces.append(re.sub(r"[^\n]", " ", hidden))
        line += hidden.count("\n")
        position = end
    pieces.append(text[position:])
    return "".join(pieces), comments


def decimal_literals(code: str) -> list[str]:
    """Return float tokens, excluding base integers and tuple field accesses."""
    literals = []
    for found in NUMBER.finditer(code):
        literal = found.group("decimal")
        if literal is None:
            continue
        prefix = code[: found.start()].rstrip()
        if prefix.endswith(".") and not prefix.endswith(".."):
            continue
        if re.search(r"[iu](?:8|16|32|64|128|size)$", literal):
            continue
        if FLOAT_SUFFIX.search(literal) or any(char in literal for char in ".eE"):
            literals.append(literal)
    return literals


def binary_exact(literal: str) -> bool:
    """Test the exact decimal rational's denominator without floating-point rounding."""
    value = FLOAT_SUFFIX.sub("", literal).replace("_", "")
    denominator = Fraction(value).denominator
    return denominator & (denominator - 1) == 0


def line_mark(comment: str, active: set[str]) -> tuple[bool, bool]:
    """Update marked regions; return whether the line is marked and the mark empty."""
    if comment in {"cited-end", "exact-ok-end"}:
        active.discard(comment.removesuffix("-end"))
    found = MARK.fullmatch(comment)
    if found is None:
        return bool(active), False
    kind, begin, reason = found.groups()
    if begin and reason.strip():
        active.add(kind)
    return bool(reason.strip()) or bool(active), not reason.strip()


def check_text(text: str, filename: str) -> list[str]:
    """Return diagnostics for decimal literals and empty marks in Rust text."""
    code, comments = rust_code(text)
    active: set[str] = set()
    errors = []
    for line, content in enumerate(code.splitlines(), 1):
        if content.strip() == "#[cfg(test)]":
            break
        marked, empty = line_mark(comments.get(line, ""), active)
        if empty:
            errors.append(f"{filename}:{line}: mark requires text after the colon")
        errors.extend(
            f"{filename}:{line}: literal {literal} is not exact; use a fraction or mark"
            for literal in decimal_literals(content)
            if not marked and not binary_exact(literal)
        )
    return errors


def self_test() -> None:
    """Exercise each required passing and failing Rust form in memory."""
    for text in PASS_CASES:
        assert not check_text(text, "case.rs"), text
    for text in FAIL_CASES:
        assert check_text(text, "case.rs"), text
    assert check_text("\n0.3333333333333333", "case.rs") == [
        "case.rs:2: literal 0.3333333333333333 is not exact; use a fraction or mark"
    ]
    assert check_text('/* outer\n /* nested */ */\n"text\n0.3";\n0.1', "case.rs") == [
        "case.rs:5: literal 0.1 is not exact; use a fraction or mark"
    ]
    print("check_exact_numbers self-test: ok")


def check_scope(root: Path) -> list[str]:
    """Check each nonempty scope entry, rejecting missing files."""
    errors = []
    scope = root / "tools/exact_scope.txt"
    for name in scope.read_text(encoding="utf-8").splitlines():
        if not name.strip():
            continue
        path = root / name
        if not path.is_file():
            errors.append(f"{name}: not a file")
            continue
        errors.extend(check_text(path.read_text(encoding="utf-8"), name))
    return errors


def main() -> int:
    """Run the in-memory tests or check paths relative to the repository root."""
    if sys.argv[1:] == ["--self-test"]:
        self_test()
        return 0
    if sys.argv[1:]:
        print("usage: check_exact_numbers.py [--self-test]", file=sys.stderr)
        return 1
    try:
        errors = check_scope(Path(__file__).resolve().parent.parent)
    except (OSError, UnicodeError) as error:
        print(f"check_exact_numbers: {error}", file=sys.stderr)
        return 1
    for error in errors:
        print(error, file=sys.stderr)
    if not errors:
        print("check_exact_numbers: ok")
    return int(bool(errors))


if __name__ == "__main__":
    sys.exit(main())
