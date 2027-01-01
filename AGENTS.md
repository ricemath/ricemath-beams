# AGENTS.md: rules for every agent and person working in this repository

`CLAUDE.md` points here. Read `PLAN.md` first (scope, sign rules S1 to S7, design points B1 to B14, input
rules I1 to I7, rows).

## 1. Sources (provenance)

1. Read only the sources in `PROVENANCE.md` (today: textbook mechanics; mpmath, sympy and numpy for the
   oracle). To add a code source: check its licence, then add a row to `PROVENANCE.md` first.
2. **Source denylist. Do not read, run or copy:** the source of any other beam, frame or finite element
   library (`pycba` and all other GPL, AGPL or LGPL code included), Numerical Recipes (any edition, book code
   or text), the source of Boost. No design code text (Eurocode, AISC, ACI and others).
   Owner decision of 2026-12-25. Use only public academic papers, government publications, and open source works whose licence fits MIT OR Apache-2.0. Do not read or use a paid standard (ISO, IEC, ASTM and others), a draft or a copy of one, or code with a licence that conflicts with MIT or Apache-2.0. Trace each formula and number to a source that was read; a number from memory is not a source. A free paper gives us the formula, not the right to copy its text, tables or figures.
   A function whose only named source is a paid standard stays in the gap list with the reason "only a paid standard; closed by the owner's decision of 2026-12-25". Write "the formula is published in ...", never that a paper makes a work public domain.
3. Write the Rust code new from the checked form of the spec (`tools/oracle/formulas.py` holds each form).
4. Dependencies of the library: `libm` only (owner decision 2026-11-28). No other dependency, no
   dev-dependency and no other ricemath crate without the owner's approval. Tests may call `libm`.
   Owner exception 2026-12-25: the library may also depend on the shared number crate (alias `num_core`): the checked copy in `vendor/generated/num-core/`, written only by the factory import step, with `[patch.crates-io]` until version 0.1.3 is published, then its registry version. No other dependency.
5. Code and comments name no build box, no person other than the copyright holder and the authors of cited
   sources, and no development branch.

## 2. Fixture rule

1. Fixtures (`tests/fixtures/`) are made by `tools/oracle/gen_fixtures.py`. Never type a fixture value.
2. A row may not change `tests/fixtures/`, `tools/` or `tests/common/`. If a fixture looks wrong, do not
   "fix" the fixture to make a test pass: obey item 3.
3. If a correct implementation with the checked form of the spec cannot reach the tolerance of a row, do not
   change the fixture and do not loosen the check. Commit the rest, and write in the commit message the line
   `FIXTURE-TOLERANCE: <function> <what> case <n> <type>: error <e> eps*scale, k = <k>` for each such row.
4. `tests/fixtures/MANIFEST` holds the sha256 of each fixture file and of the three generator sources.
   `tools/check_fixtures.py` (standard library, in the gate) finds a hand edit.
5. A validation route must not call the code under test. Route O (mpmath, 80 digits), route S (exact piecewise
   integration with sympy rationals, which does not use the closed form) and route X (numpy finite
   differences, coarse) share no code with the crate. Route P (properties) is checked in the test files with
   the crate's own functions. There is no independent package route.
6. The fixture header names the generator, its version, the Python, mpmath, sympy and numpy versions, the date
   and the precision. The tolerances are defined in that header and in `tests/common/mod.rs`, not in a
   function test.
7. The generator needs mpmath, sympy and numpy. The gate does not run it and needs none of them.

## 3. One file set per row

1. A function row edits only its own module file (`src/<module>.rs`), creates its own test file
   (`tests/<module>.rs`, or the test file that its spec names) and edits its own spec files
   (`spec/<name>.yaml`). It adds nothing to `src/lib.rs`, `src/float.rs`, `src/input.rs`, `src/types.rs`,
   `src/singularity.rs`, `src/simple.rs`, `tests/common/`, `tools/`, `README.md`, `PLAN.md` or `Cargo.toml`.
2. The stub module doc gives the signatures to write. Keep them exactly.
3. When an item exists, set `status: implemented` in its spec. `tools/check_specs.py` checks this.
4. A row adds at most 800 lines outside `tests/fixtures/` and at most 3 new files. No `unsafe`, no new
   `allow` of a lint, no `todo!()`, no `unimplemented!()`. Exception: the crates `capi/` (the C library) and `wasm/` (the WebAssembly module) use `unsafe` only at the C boundary or the WebAssembly boundary, each time with a `// SAFETY:` comment. SIMD exception: only `src/simd/` uses `unsafe`, behind the feature `simd`, with one `expect(unsafe_code)` on `mod simd;` in `src/lib.rs`.
5. A row puts each new file in a folder (`src/`, `tests/`, `spec/`, `docs/`, `examples/`). A new file in the
   repository root is not saved by the factory. Every root file of release 0.1 is in the seed.
6. A file that `tools/gate.sh` compares (for example `docs/validation-report.json`) is committed by the row
   that makes it.
7. Start with the failing test. A new test must fail without the code of its row.

## 4. Citation rule

1. A citation has a source, a locator and a `read` value: `direct` (the author of the spec read it), `via`
   (taken from another source, named in `via`) or `none` (no source text was read).
2. Never write an equation number, page, section, DOI or locator that you did not read. A missing locator is
   written `missing`. A textbook that was not read is cited `read: none`.

3. A new public function comes with its entry in `docs/bibliography/functions.toml` and its method section in
   `docs/methods/`, or with a line in `docs/missing-citations.txt`. `python3 -I tools/bibliography.py --check`
   (in the gate) fails otherwise. Form: `docs/bibliography/README.md`.

## 5. Quality rules

1. Rust API Guidelines, `rustfmt`, `clippy` with warnings as errors, standard names and layout.
2. The crate is `no_std` without the default feature `std`. It allocates nothing. The square root goes through
   `libm` (through the `Float` trait), so results are bit-identical on every platform.
3. Keep the sign rules S1 to S7 of `PLAN.md` in every function. The crate has no units.
4. A closed-form type does not form `L^3`, `L^4` or `E * I` (design point B5, the f32 rule).
5. Every public item of a function module has a spec in `spec/` with the routes O, S and P (X for the beam
   types), all tested through `tests/common/mod.rs`.
6. `tools/gate.sh` must end with the line `GATE GREEN` before you hand work in. It runs cargo `--offline
   --locked` and needs only cargo and python3 (standard library).
7. Keep builds small and CPU-limited: `nice -n 10`, `-j 2` (the gate does this). Run no other project's tests.
8. Do not publish, push, or create remote repositories. The owner does the first publish.
9. The Go module `go/` ports the public API with the Go standard library only (no `require`, no `go.sum`); Go rows edit only `go/` (the document row also `docs/go.md` and `README.md`), may add up to 6 new files, keep the Go steps of `tools/gate.sh` green, write a lint exception only as `//nolint:<linter> // reason`, and write `T(x*y) + z` where a product feeds a sum.
10. The Perl dist `perl/` (Math::RiceMath::Beams) binds the C library with FFI::Platypus (its only runtime dependency; tests use Test2::V0); Perl rows edit only `perl/` (the document row also `docs/perl.md` and `README.md`), add at most 6 new files, keep the Perl steps of `tools/gate.sh` green, and write a lint exception only as `## no critic (Policy::Name) -- reason`.
11. The MATLAB/Octave functions (`ricemath.beams`) call the C library through one MEX gateway; `tools/matlab/gen_mex.py` writes `matlab/generated/` (never edit it by hand; a row that changes the C header reruns it); MATLAB rows edit only `matlab/` and that generator (the document row also `docs/matlab.md` and `README.md`), add at most 6 new files, keep the MATLAB steps of `tools/gate.sh` green, and write a lint exception only as `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style -- <reason>`.
12. The Excel add-in `excel/` holds Office.js custom functions over the wasm wrapper (erasable TypeScript, no runtime dependency, namespace `BEAMS`); Excel rows edit only `excel/` (the document row also `docs/excel.md` and `README.md`), add at most 6 new files, keep every file prettier clean and the Excel steps of `tools/gate.sh` green, never run `npm install` in the gate, and write a lint exception only as `// eslint-disable-next-line <rule> -- <reason>`.
13. The XLL `excel-xll/` is C over the static library of `capi/` with its own Excel C API declarations (`excel-xll/src/xll_abi.h`); never add, read or copy a Microsoft SDK file; XLL rows edit only `excel-xll/` (the document row also `docs/excel-xll.md` and `README.md`), add at most 6 new files, keep the XLL steps of `tools/gate.sh` green, and write a lint exception only as `// NOLINT(<check>): <reason>` or `// cppcheck-suppress <id> ; <reason>`.
14. The Ada crate `ada/` (`ricemath_beams`, Ada 2022, Alire) ports the public API over `type Real is digits <>`; an error is a value, not an exception; Ada rows edit only `ada/` (the document row also `docs/ada.md` and `README.md`), add at most 6 new files, keep the Ada steps of `tools/gate.sh` green (the gate holds all Ada steps; Ada rows do not edit it), and write a lint exception only as `pragma Warnings (Off, "<text>", Reason => "<reason>");` or `pragma Annotate (GNATcheck, Exempt_On, "<rule>", "<reason>");`.

15. The Java package `java/` binds the C library with the Java 22 Foreign Function and Memory API, no JNI or third-party dependency. Java rows edit only `java/`, their gate steps, this file-set item and the user pages they name. Java tests are plain main programs, run with native access enabled; strict javac and javadoc checks are required. The binding row may add at most 30 files.
16. The Kotlin package `kotlin/` (`com.ricemath.beams.kotlin`) is a thin layer over the Java package: no calculation and no own native call. Kotlin rows edit only `kotlin/`, their gate step, `docs/language-coverage.md` and the user pages they name. The tests are one `TestMain.kt` main program that takes the test name. A missing `kotlinc` is a gate error, not a skip.
17. The PHP package `php/` (`ricemath/beams`, namespace `RiceMath\Beams`) calls the C library through the PHP FFI. `php/src/declarations.h` is made by `tools/gen_php.py` from the two C headers; the gate runs it with `--check`. PHP rows edit only `php/`, `tools/gen_php.py`, their gate step, `docs/language-coverage.md` and the user pages they name. The tests are plain programs in `php/tests/` with exit code 1 on a failure. A missing `php` is a gate error, not a skip.
18. The Swift package `swift/` (`RiceMathBeams`, tools version 6.0, language mode 6, no dependency, no `unsafeFlags`) is a thin layer over the C library through the system library target `CRiceMathBeams`. Swift rows edit only `swift/`, their gate step, `docs/language-coverage.md`, the pages that show the Languages line and `tools/check_pages.py`, add at most 6 new files, and keep the Swift step of `tools/gate.sh` green. The build folder `swift/.build/` is never committed.
19. Visual Basic `vb/` has no own wrapper: `vb/example/` and `vb/tests/` call the C# assembly `RiceMath.Beams` (`csharp/src/RiceMath.Beams.csproj`) with `Option Strict On`. Visual Basic rows edit only `vb/`, their gate step, the pages and the page checks. The test is a plain program, no test package.

## 6. Where things are

| Path | Content |
|---|---|
| `PLAN.md` | Scope, sign rules, design points, input rules, rows, later work |
| `src/float.rs`, `src/input.rs`, `src/types.rs`, `src/singularity.rs` | The shared API (seed; rows do not edit) |
| `src/simple.rs` | `SimplePoint`, `SimpleUniform` (seed; the model for every row) |
| `src/<module>.rs` | One module per row; the stub doc names its row and signatures |
| `tests/common/mod.rs` | Fixture reader and replay helpers (seed; rows do not edit) |
| `tests/fixtures/` | Generated reference values and their MANIFEST |
| `tools/oracle/` | The fixture generator: `gen_fixtures.py`, the checked forms `formulas.py`, the exact solver `exact.py` |
| `spec/` | One spec per public item |
| `docs/` | Generated reports and the release checklist (made by rows) |
| `kotlin/` | The Kotlin package over `java/`, its `TestMain.kt` and its user page |
| `php/` | The PHP package over the C library (FFI), its `php/tests/` programs and its user page |
| `swift/` | The Swift package over the C library, its XCTest target in `swift/tests/RiceMathBeamsTests/` and its user page |
| `vb/` | Visual Basic example and test programs over the C# assembly, and its user page |

## C library error details

- The 30 computing functions take caller-owned `detail` last; null is allowed and preserves the code.
- `rm_beams_kind_name`, `rm_beams_status_name`, `rm_beams_version`, `rm_beams_error_kind` and `rm_beams_error_kind_name` have no detail argument.
- Convert errors to `Fault`; only `finish` materializes and writes detail, including zero detail on success.
- Finish computation, write `out` only on success, then write detail for every outcome.
- The code names the C argument; `field` preserves the core name before aliasing to `beam`.
- Keep no stored state; use one separate detail struct per call in progress, without overlap with another argument.

## One file for each writer

`tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`. After a merge conflict in
`tools/language_gaps.txt` or in this folder: take the version of the base (when the base does not have the
file, `git rm` it), then run the same command. Never join both sides: this brings back lines of finished
functions.

Many tasks run side by side, and two tasks never write the same file. The folder NAME.d/ makes the file NAME.EXT:
`python3 -I tools/parts.py --write` joins `_frame.EXT` and the parts. Run it before you read a joined file or run a tool alone.
Never commit a joined file and never change a `_frame` file: write your own part. WRITER is the name of your module or language;
a later task for the same module uses the last part of its own task name. A part that says the same key as the frame replaces it.

| For | Your file |
|---|---|
| a source that was read | `PROVENANCE.d/WRITER.KEY.md` (one table row) and `docs/bibliography/works.d/WRITER.KEY.toml` |
| a remark on the sources | `PROVENANCE.d/WRITER.md` |
| the change log | `CHANGELOG.d/WRITER.md` (lines that start with `- `) |
| the register of the functions | `docs/bibliography/functions.d/WRITER.toml` |
| a function with no source | `docs/missing-citations.d/WRITER.txt` (`name<TAB>reason`; `-name` removes a line of another file) |
| lint exceptions | `tools/lint/baseline.d/WRITER.txt` (`PATH COUNT`; `-PATH` removes a line) |
| a gate step | `tools/gate.d/NN-WRITER.sh` |
| the rules of a language folder | `AGENTS.md` in that folder |

A function cites only works of its own WRITER, of `seed` or of the frame. When another module has the source already, write your
own file with the same KEY; the join keeps one. src/lib.rs, Cargo.toml, Cargo.lock, README.md, the pages in docs/ and this file have no part: only a
task whose text names the file changes it, and two such tasks never run at the same time. A task for a new module needs a task
before it that adds the empty module to src/lib.rs.
After a merge of the base that stops in a joined file or in a `_frame` file: take the side of the base (a joined file is not in
git), and put the lines that your branch added into your own part. In src/MODULE.rs of your module take the side of your branch.
`cargo test --offline` must also pass in a fresh clone where `tools/parts.py --write` never ran. A Rust test that reads a joined file
gets the text at run time from `python3 -I tools/parts.py --show NAME` (std::process::Command, current_dir CARGO_MANIFEST_DIR); no
`include_str!` and no read_to_string of a joined file. A test that reads files outside of the package gets a line `"!/tests/NAME.rs"`
in `include` of Cargo.toml when it cannot pass in the package.
In the files of tools/exact_scope.txt an exact number is a fraction of two integers, never rounded decimal text; `tools/check_exact_numbers.py` stops the gate on each other decimal literal.
A task that adds a source file with new functions adds its path to tools/exact_scope.txt.

## Number forms

Each public function with real numbers has the forms `name` (`f64`), `name_f32`, `name_u` (measured numbers) and `name_ratio`
(integers of 32 and 64 bits and exact ratios). `tools/gen_number_forms.py --write MODULE` writes `name_f32` and `name_ratio` to
src/generated/ and the list to docs/number-forms/MODULE.tsv. Edit only the columns formula, example and reason of that list. Never
edit a generated file. When you change a public function, run `--write` for its module, then `--join` when
docs/number-forms.tsv exists.
