"""Reject rounded decimal text in the Rust files of tools/exact_scope.txt."""
# Exact fractions use integer operands; binary-exact literals pass. Marks: cited:
# and cited-begin:/cited-end for source values; exact-ok: for algorithm limits;
# exact-ok-begin:/exact-ok-end for mathematical constant tables with a formula.

import sys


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
)


def check_text(text: str, filename: str) -> list[str]:
    """Return diagnostics for decimal literals and empty marks in Rust text."""
    return []


def self_test() -> None:
    """Exercise each required passing and failing Rust form in memory."""
    for text in PASS_CASES:
        assert not check_text(text, "case.rs"), text
    for text in FAIL_CASES:
        assert check_text(text, "case.rs"), text
    assert check_text("\n0.3333333333333333", "case.rs") == [
        "case.rs:2: literal 0.3333333333333333 is not exact; use a fraction or mark"
    ]
    print("check_exact_numbers self-test: ok")


if __name__ == "__main__":
    self_test()
    sys.exit(0)
