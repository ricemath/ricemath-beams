# Exact numbers in Rust

The owner's rule of 2026-12-24 keeps exact numbers exact until the single rounding
into the float type. Exact numbers include integers, fractions of integers in a
formula, numbers defined by a standard, and mathematical constants. Measured,
fitted, and chosen values are treated separately.

 a. Write a fraction as two integers and one division in the float type:
    `1.0 / 3.0`, never `0.3333333333333333`.
 b. Combine exact factors before rounding: `(2/3) * (9/4)` becomes the single
    fraction `3/2`.
 c. Use the fewest roundings: for `1/q`, divide by the integer (`x / 3.0`);
    otherwise multiply by one constant.
 d. Use products or `powi` for integer exponents, `sqrt` for `1/2`, and `cbrt`
    for `1/3`. For another fixed `p/q`, use `pow` with one constant.
 e. Obtain mathematical constants from `core::f64::consts` or
    `core::f32::consts`, or write one constant with 17 significant digits and
    its exact formula in a comment. Keep every digit of a number defined by
    a standard.
 f. Write a power of ten as `1eN`, with `N` at least zero. Divide instead of
    using a negative power of ten: `x / 1e7`.
 g. Write measured, fitted, or chosen numbers as their source prints them,
    with the mark `cited` and the citation of their documentation.

## Check and marks

Run `python3 -I tools/check_exact_numbers.py --self-test` for the in-memory
regressions and `python3 -I tools/check_exact_numbers.py` for the scope check.
The gate runs both through `tools/gate.d/15-exact-numbers.sh`.

The checker reads the code before a line `#[cfg(test)]`. It ignores comments
(including nested block comments), strings, raw strings, and character literals.
Lifetimes remain code. Integer tokens, base-prefixed integers, tuple indexes,
ranges, and integer method calls are not decimal literals. Underscores and
float suffixes are removed when testing a decimal token's exact rational value.
Integers and fractions whose reduced denominator is a power of two pass.

Use these marks at the start of a `//` comment:

- `// cited: <source>` permits measured, fitted, or chosen values on that line.
- `// cited-begin: <source>` through `// cited-end` permits a region of such values.
- `// exact-ok: <reason>` permits only a tolerance or an algorithm limit on that
  line. It must never excuse a formula coefficient.
- `// exact-ok-begin: <reason>` through `// exact-ok-end` permits only a table of
  mathematical constants from rule e. The reason gives the formula or generator.

A colon mark without text is an error. A comment such as `// note: cited: x`
is not a mark. Review must check the meaning and source of each mark; the tool
checks its form. The tool checks decimal literals, rather than algebraically
proving every part of rules a to g.

Every rejected literal is reported as
`<file>:<line>: literal <literal> is not exact; use a fraction or mark`, and the
check exits with status 1. Missing scope files also fail the check. A successful
check prints `check_exact_numbers: ok`.

## Initial scope

`tools/exact_scope.txt` lists 29 passing, hand-written Rust source files, sorted
by path. The tracked `src/` tree has 31 Rust files; none is in a `generated`
folder or has a first comment saying a tool writes it. The two files below stay
outside the scope for later work. This change leaves their existing numbers
and all library results unchanged.

| Source outside scope | Refused literals | Current refusal |
|---|---:|---|
| `src/influence.rs` | 1 | `0.01` at line 372 |
| `src/uncertain/point.rs` | 1 | `0.01` at line 76 |

A task adding a source file with new functions adds its path to the scope.
Generated files stay outside this hand-written scope.
