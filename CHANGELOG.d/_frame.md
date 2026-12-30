- Package: Cargo.toml `include` lists `/benches/**`, so the crate holds its bench files; `tools/check_package_files.py` fails the gate when a bench, test or example of the manifest is not packed.
# Changelog

What is new for a user of each release. The date is the day that the release went to its registry.

## Not released

<!-- parts -->

## 0.2.0

- Perl: Alien::RiceMath 0.2.0 is on CPAN, and its manifest holds the archives of ricemath-beams, ricemath-diamond and ricemath-qinfo at v0.2.0.
- Perl: the CPAN workflow sets `PERL5LIB` and `PATH` to the `~/perl5` folder of cpanm, so the Perl modules it installs are found when the job is not root.
- Python: a wheel for Pyodide (`pyemscripten_2026_0_wasm32`, abi3), built by the `pyodide` job of the release workflow.
- Gate: a review (SKYBUILD_REVIEW_BASE set) runs only the gate steps of the languages its change touches, and the whole gate decides when a shorter step fails; the merge gate runs every step.
- Tests: the layout tests take the size and offset of f64 from its alignment (4 on 32-bit x86, 8 on 64-bit), and the linker choice of `capi/tests/soname.rs` is tested per architecture.
- Tests: the SONAME test compiles its C program with `-m32` on 32-bit x86, so the 64-bit `cc` of the i686 release job makes a 32-bit program.
- Tests: two test fixes for the release check (no library change). The wasm metadata test compares status names by text, not by literal address; the SONAME test runs only on the glibc target and uses the linker of `CARGO_TARGET_<TRIPLE>_LINKER`, then `CC`, then `cc`.

### Breaking changes

Compared with the 0.1.2 packages (tags `py-v0.1.2` and `c-v0.1.2`):

- Rust: `uncertain::Measured` is now the type of the shared ricemath number crate. Old: a struct with public fields, `m.value` and `m.std_dev`. New: private fields, read with `m.value()` and `m.std_dev()`. `Measured::new` no longer checks the value; each `_u` function still gives the same `UncertainError` for a value that is not finite.
- C, WebAssembly, Python, Go, Perl, MATLAB, Excel, Ada, R, Java, C# and Fortran: None.

### Changes

- Python: the Pyodide job in `.github/workflows/wheels.yml` sets `RUSTUP_TOOLCHAIN` to `1.93.0` and passes `{package}/tests` and `RICEMATH_BEAMS_RESULTS` inline in `test-command` (passed in GitHub run 52681196149).
- CI: the CPAN workflow `cpan.yml` installs `cpanminus` with apt in an `Install cpanm` step before each `cpanm` call, because the ubuntu-24.04 runner no longer has `cpanm`.

- R: the page r/README.md has an Install block that builds the C library with `cargo build --release --locked -p ricemath-beams-capi` and then runs `R CMD INSTALL r`, from a fresh clone. A testthat test runs the examples of the page in order.

- C: the shared library names itself, not the build folder, so a program that links with it on macOS or Linux finds it where it is installed. The release archives are checked for this name and run from a folder with no build folder.

- Licence: NOTICE holds the licence texts of the crates that the compiled packages contain (libm is MIT only). The wheel, the npm package and the C archive carry NOTICE, LICENSE-MIT and LICENSE-APACHE. The source package is built by `tools/python/build_sdist.sh`, which moves the licence copies out of python/ while maturin runs, so the release workflow builds it again.

- Rust: `whole_task::beam_check` gives the reactions, the largest shear, the extreme moment and deflection, the largest bending stress and the span ratio of one beam of eight standard cases in one record (`BeamCheck`). It is a calculation, not a design check. It is in the module `whole_task`, not in the crate root. C (`rm_beams_beam_check`), WebAssembly (`beamCheck`), Python (`beam_check`) and Java (`beamCheck`) have it too; C#, PHP, Swift and Kotlin name it with the reason on their pages.

- Package: the gate and `release-ci.yml` run `cargo test` in the unpacked crate package; tests that read repository files or start other programs (`benchmarks_doc`, `gate_image_files`, `python_extra_packages`, `platform_wheels_kinds`, `tests/uncertainty_docs.mjs`, `tests/bibliography`, `tests/sverif/`, `tests/c-archives/`) are left out of `include` and still run in `tools/gate.sh`.
- Rust API change, for release 0.2.0: `uncertain::Measured` is now the type of the shared ricemath number crate (`ricemath_core::measured::Measured`, dependency alias `num_core`), so a measured value goes between ricemath libraries with no conversion. Its fields are private: read them with `value()` and `std_dev()`. `Measured::new` gives the shared error and does not check the value; each `_u` function checks that the value is finite and gives the same `UncertainError` as before. `From<ricemath_core::measured::UncertainError>` is added for `UncertainError`, and `uncertain::Fraction` is exported for `Measured::from_fraction`. `Uncertain`, `Warning` and `UncertainError` stay local. No result, warning or error text changes; the C, wasm and Python packages do not change.
- Gate: `tools/check_core_snapshot.py` checks `vendor/generated/num-core/` against its SNAPSHOT file, with a self test.
- Gate: the Ada coding rules check (`gnatcheck`) now finds the tool in `$HOME/.local/opt/gnatcheck/gate-bin`, fails the gate on each non-zero exit and prints its findings; `ada/gnatcheck.rules` is written as `+RMetrics_Cyclomatic_Complexity:20`. `Search_Extremes` and `Propagate` are divided into private helpers, with no change of result.
- CI: the gate workflow runs on push only to `main`, `dev-*`, `release/**` and tags, and on pull requests; task branches no longer start a gate run per push, and a newer push cancels an older run except for tags and release branches.
- Notebook: `notebooks/first_steps.ipynb` is made from `notebooks/first_steps.md` by `tools/gen_notebook.py`; `tools/check_notebook.py` runs it with the gate package. Python README links it.
- Gate prerequisites: every child process of the check now has a one-minute time limit (was 3 to 10 seconds), so a busy computer no longer fails the check with ETIMEDOUT; a process stopped by the limit reports the limit and the command.
- Gate image: `r-cran-testthat` installed; `RUSTUP_TOOLCHAIN` pinned to the Rust of versions.env; `/opt/venv` packages visible to `/usr/bin/python3` through a `.pth` file; JavaScript tools at ESLint 9.39.5, typescript-eslint 8.74.0, Prettier 3.10.2, @types/node 22.20.7. `check-tools.sh` checks R testthat, pytest in a system-site venv, the Rust version and the thumbv7em target. The image was not built in this run.
- Ada, Excel (Office.js), Perl and Excel XLL: `loaded_reactions`, `loaded_at` and `loaded_extremes`; XLL `reactions`; the XLL `_U` forms of `reactions` and `extremes` are open.
- Kotlin: package `com.ricemath.beams.kotlin` over the Java package, with named and default arguments, tests for the C headers, the replay data, errors and the page in the gate, and the page `kotlin/README.md`.
- PHP: package `ricemath/beams` (`RiceMath\Beams`) over the C library with the PHP FFI, `tools/gen_php.py` for the C declarations, tests for the C headers, the replay data, errors, the loader and the page in the gate, and the page `php/README.md`.
- Visual Basic: example, test program and page `vb/README.md` for VB.NET over the C# assembly, with the test and the page example in the gate.
- Swift: package `RiceMathBeams` over the C library for Swift 6 on Linux, with tests for the C headers, the replay data, errors, four threads and the page in the gate, and the page `swift/README.md`.
- Gate image: Kotlin 2.5.0 (`kotlinc`), Swift (`swift`) and PHP with FFI (`php`, checked by `check-tools.sh`) are added.
- Gate image: workflow `gate-image` and `docker/gate/` build the shared tool image; `tests/gate_image_files.rs` checks its files.
- Ada: gate test `tools/check_ada_uncertain_coverage.py` fails when a C function with an uncertainty form has none in ada/ and no reason in its list. The beam-kind functions (reactions, at, extremes) are listed: Ada has no plain beam-kind call to overload.
- C archives: a build for Windows on ARM64, and x86-64-v3 and x86-64-v4 builds (no FMA) for Linux and Windows x86-64; ten archives in all.
- Excel XLL: `BEAMS.STIFFNESS_SOLVE` and `BEAMS.STIFFNESS_AT`, tested against tests/data/stiffness.tsv.
- Python: `influence_deflection`, `influence_slope` and `continuous_extremes` (with `_f32` forms), tested against tests/data.
- Perl: Alien::RiceMath manifest holds the five ricemath-beams archives of c-v0.1.2, so ten libraries are released.
- Perl: Alien::RiceMath installs nine C libraries (manifest hashes of eight more); Makefile.PL names IO::Socket::SSL 1.42 and
  Net::SSLeay 1.49 and ends with 0 on an unsupported platform.
- C#: measured overloads (`Measured`, `MeasuredBeam`, `Uncertain`) for beam reactions, response, extremes and the six
  influence lines, and `Propagate` methods with a correlation matrix. Plain calls do not change.

- Add optional measured influence overloads in Ada and measured influence and beam
  overloads in Fortran, with COBOL `-U` propagate calls, notes and oracle replay tests.
- Python: a source package, and wheels for every machine kind of release 0.2.0 (not of 0.1.2).
  Free-threaded wheels are Python 3.14t only. The pinned PyO3 does not support free-threaded Python
  before 3.14. A Pyodide wheel is not built yet; the reason is in the Python notes.
- Python: `wheels.yml` calls `platform-wheels.yml` for every machine kind, the source package and
  the free-threaded wheels. The publish job needs that call, and on a `py-v` tag it uploads every
  wheel and the source package.
  The test of the workflow files, `.github/workflows/platform-tests.test.mjs`, checks the call of `platform-wheels.yml`.

- COBOL: a user page, `cobol/README.md`, with the paragraphs for loaded, moving load and continuous beam functions.

- The sdist job of `wheels.yml` runs the import check with `../sdist-venv/bin/python` from `sdist-run`, so the job no longer stops there.
  A test in `tests/python_extra_packages.rs` checks this path in both workflow files.

- C ABI `_propagate` writes the full partial derivative to `out_grad` also for an input with std_dev 0;
  values and std_dev are unchanged. Tests compare with the gradient column of the reference table.

- Python and R scalar calls accept caller-owned measured numbers through the C propagation
  ABI, preserving shared sources, named limit warnings and per-field unavailable reasons.
  Plain calls keep their existing signatures and numeric paths; no dependency is added.

- JavaScript, Perl and MATLAB accept independent measured inputs under the existing function names,
  with gradients, near-limit warnings and unavailable-output reasons from the shared uncertainty core.
- Add Java overloads with the same names that take `Measured(value, stdDev)` inputs, with
  gradients, correlations, near_limit warnings and unavailable outputs. Plain Java calls
  stay unchanged.

- Add native Go `U` and `Propagate` uncertainty forms for six influence functions and ten
  beam types, with gradients, correlations, limit warnings and per-output seam errors.
  Plain Go calls and cgo stay unchanged.

- Add opt-in measured Rust influence calls and measured constructors, reactions, section
  responses, and extrema for nine beam types. Include exact derivatives, correlated
  propagation, input-limit warnings, and point-load seam handling. Eight remaining beam
  types are not yet supported by the uncertainty pilot.

- ARM64 uses NEON for influence batch functions with the `simd` feature. Each lane keeps the scalar result bits.

- C library (`capi/`): a static and a shared library with the header `capi/include/ricemath_beams.h`. Every public function is there in `f64` and `f32`. Build it from a checkout of this repository.
- Go module (`go/`): the same beam functions in Go. Build it from a checkout, as `docs/go.md` shows. `go get` does not work yet.
- Perl (`perl/`), MATLAB and Octave (`matlab/`) and Excel (`excel/`): the same beam functions through the C library or the WebAssembly module. Build them from a checkout.

## Rust `ricemath-beams` 0.1.2 and Python `pyrmathbeams` 0.1.2 (2026-12-14)

- New pages. Each function has a section with a description in plain words, its inputs with units and limits, its result, its errors and an example.
- No change to the functions or their results.
- JavaScript and TypeScript (npm) 0.1.2: 2026-12-24
- Go 0.1.2: 2026-12-17
- C library archives 0.1.2: 2026-12-24

## JavaScript and TypeScript `@ricemath/beams` 0.1.1 (2026-12-10)

- First release on npm. It runs the beam functions as a WebAssembly module, in Node and in the browser.
- Every function gives the same bits as the Rust library.

## Python `pyrmathbeams` 0.1.1 (2026-12-09)

- First release on PyPI. It calls the C library through `ctypes`.
- Includes a thread test, a checked example and the guide `docs/python.md`.

## Rust `ricemath-beams` 0.1.1 (2026-12-08)

- A new README for users of the crate: install, example and licence.
- No change to the functions or their results.

## Rust `ricemath-beams` 0.1.0 (2026-12-07)

- First release on crates.io.
- Shared API: `f32` and `f64` through the `Float` trait, checked inputs with one `Error` type, the types `Beam`, `ClosedFormExtremes`, `Response`, `Reactions`, `Extreme`, `Extremes`, `Load`, `Supports`, `MovingMoment`, `SpanLoad` and `SpanEnds`. The sign rules are the same in every function. The crate does not allocate, has no unsafe code and works with `no_std`.
- Simple spans: `SimplePoint`, `SimpleUniform`, `SimplePartialUniform`, `SimpleTriangular`, `SimpleCouple` and `SimpleEndMoments`.
- Cantilevers: `CantileverPoint`, `CantileverUniform`, `CantileverEndCouple`, `CantileverPartialUniform` and `CantileverTriangular`.
- Other supports: `FixedPoint`, `FixedUniform`, `ProppedPoint`, `ProppedUniform`, `OverhangPoint` and `OverhangUniform` (one right overhang).
- `LoadedBeam` adds point forces, couples and linear distributed loads on simple-simple, fixed-free, fixed-fixed and fixed-simple spans. `search_extremes` finds the largest values of a beam. Beam types with an exact form also give their largest values directly.
- Influence lines of a simple span: `influence_reaction_a`, `influence_reaction_b`, `influence_shear` and `influence_moment`. Moving axle trains: `moving_max_moment_at` and `moving_max_moment`.
- Continuous beams (three-moment equation): `continuous_span_ends` and `continuous_at`, with an even load and one point force on each span. Largest values of a continuous beam are not in this release.
- Results were checked against an 80-digit reference calculation and against exact rational statics.
