# Bibliography of the public functions

Every public function shows where its method comes from and how it works inside. A gap stays visible until
it is closed. `python3 -I tools/bibliography.py --check` (in `tools/gate.sh`) checks the files;
`--write` makes the generated ones: `works.bib`, `docs/pages/bibliography.md`, the `# References` part of each
rustdoc, the `**Sources:**` line in `docs/pages/functions.md` and the counts in `README.md`. Do not edit those by hand.

Source rule: see `AGENTS.md`, section 1 (owner decision of 2026-12-25). The check covers the modules in `SCOPE` of
`tools/bibliography.py`; add a module there when its entries are written.

## Files

- `works.toml`: one table for each work, `[brent1973]` (first author and year). Keys: `kind` (paper, book,
  standard, report, dataset, web, code), `authors` (list), `title`, `year`; when they exist `container`,
  `volume`, `issue`, `pages`, `publisher`, `edition`, `doi`, `url`; `checked` = where the data were checked and
  the date, or `"no"`.
- `functions.toml`: one table for each public function, `["name"]` or `["Type::method"]`; `["Type::*"]` covers
  the plain accessors of a type. Keys: `kind`; `method` = `docs/methods/<module>.md#<heading>`; `refs` = list of
  `{work, locator, read, via, role}`; `note`. `read` is `direct`, `via` (then `via` = the key of the work that was
  read) or `none`. `role` is formula, algorithm, constants, range or see-also.
- `kind` is published, textbook, derived (this repository derives it), definition (a definition or simple helper),
  algorithm, constants or same-as (a bulk, `_u`, `_into` or typed form; `of` = the plain function; no refs).
- `docs/methods/<module>.md`: one `## heading` for each function that is not same-as. It says what the function
  calculates, the equation with symbols and units, the steps the code does, the range and errors, and the source.
  A `definition` function has a `### Definition` part; a `derived` function has a `### Derivation` part.
- `docs/missing-citations.txt`: `name<TAB>reason` for each function that is not complete.
  `first-gaps.txt`: the names at the start; it only gets shorter.

## Complete

A function is complete when it is: definition or derived, with the definition or a full derivation from stated
starting equations in its section; or another kind with one ref that has a locator and `read` direct or via
(a `see-also` ref does not count); or same-as a complete function. Fitted coefficients cannot be derived.
A work that nobody read has `read: none` and `locator: "missing"`.

## What `--check` finds

A public function with no entry that is not in the gap list; a complete function in the gap list; a gap name
that is not in `first-gaps.txt`; a name that does not exist in `src/`; a ref to an unknown work; `via` or a
heading that is missing; a direct or via ref with no locator; a written file that differs from `--write`; a
spec citation with `work:` whose `read` says more than the register. Tests: `tests/bibliography/test_check.py`.
