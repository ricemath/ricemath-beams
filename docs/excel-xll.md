# Excel XLL

The [Excel user guide](https://github.com/ricemath/ricemath-beams/blob/main/docs/excel.md) explains every function, its inputs, results and errors.

## Install

The XLL supports **64-bit Excel for Windows desktop only**. It is not published.
It is not signed and is never code-signed.
It registers the fourteen functions below.

## Build

Run from the repository root on a host with mingw-w64 (`x86_64-w64-mingw32-gcc`),
the Rust target `x86_64-pc-windows-gnu`, and Wine. The build commands are:

```sh
cargo build --offline --locked -j 2 --release --target x86_64-pc-windows-gnu -p ricemath-beams-capi
mkdir -p target/xll
XLL_CC=x86_64-w64-mingw32-gcc
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Icapi/include -Iexcel-xll/src"
NATIVE=$(cargo rustc --offline --locked -j 2 --release --target x86_64-pc-windows-gnu -p ricemath-beams-capi --crate-type staticlib -- --print native-static-libs 2>&1 | sed -n 's/.*native-static-libs: //p')
NATIVE=${NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
nice -n 10 "$XLL_CC" $XLL_FLAGS -static-libgcc -shared excel-xll/src/xll.c target/x86_64-pc-windows-gnu/release/libricemath_beams_capi.a $NATIVE -o target/xll/ricemath_beams.xll
nice -n 10 "$XLL_CC" $XLL_FLAGS -static-libgcc excel-xll/tests/harness.c target/x86_64-pc-windows-gnu/release/libricemath_beams_capi.a $NATIVE -o target/xll/harness.exe
```

## Install and unblock

1. Obtain the built `ricemath_beams.xll` and copy it to a trusted local folder.
2. Before adding a downloaded file, right-click the copied XLL in Windows Explorer,
   select **Properties**, tick **Unblock**, and select **Apply**, then **OK**.
   Unblock appears only when Windows has marked the file as downloaded.
3. In 64-bit Excel for Windows, open **File > Options > Add-ins**. In **Manage**,
   select **Excel Add-ins**, select **Go**, then **Browse** to the copied XLL.
   Enable its checkbox and select **OK**.
4. Enter a formula from the example below. Unload the Office.js route first if it
   registers the same names.

The add-in is never signed. Windows SmartScreen or Excel may warn about an
unsigned add-in. Unblock does not sign the file or establish its trustworthiness;
use only a build that you trust. Organisation policy can still block loading,
and these steps do not override that policy.

## Which route

Use the Office.js add-in where it is available for Excel on the web, Mac and Windows.
Use this XLL on Windows desktop when you want local computation without a web server;
its native calls avoid the web bridge overhead and suit large sheets. No comparative
performance benchmark is supplied.
Both routes use the names `BEAMS.<ID>`: **load only one route at a time** to avoid
conflicting function registrations.

## Metadata and whole-beam check

`BEAMS.KIND_NAME(0)` returns `simple_point`; a noninteger or unknown kind gives `#NUM!`.
`BEAMS.VERSION()` returns the version of the linked C library.
`BEAMS.BEAM_CHECK` takes the same seven numeric arguments as the Office.js route.
Cases 0/1 are simple supports, 2/3 cantilever, 4/5 fixed and 6/7 propped;
even codes select a point load and odd codes select a uniform load.
It returns force A, force B, moment A, moment B, largest shear, moment and its position,
deflection and its position, stress, span ratio and a ratio-presence flag.
The ratio cell is blank and the flag is 0 for zero deflection. Invalid inputs give `#NUM!`.

## Functions

Use one consistent length unit, denoted L (for example metres). All arguments are
numbers (or numeric ranges as described below), passed as C `double` (f64).
`span` must be finite and greater than zero;
`section` and `load_x` must be finite and in `[0, span]`, measured from left support A.
For influence functions, the force is a unit downward force at `load_x`.
Reactions are positive upward;
positive moment is sagging. At the force position, shear takes the right-side value.

| Excel name | Arguments in order (units) | C function | Result (units) |
|---|---|---|---|
| `BEAMS.KIND_NAME` | kind (integer 0 through 16) | `rm_beams_kind_name` | Beam-kind text |
| `BEAMS.VERSION` | none | `rm_beams_version` | Library version text |
| `BEAMS.BEAM_CHECK` | length, case_kind, a, load, e, i, extreme_fibre | `rm_beams_beam_check` | Twelve cells, in the order described below |
| `BEAMS.INFLUENCE_REACTION_A` | span (L), load_x (L) | `rm_beams_influence_reaction_a` | Left reaction per unit force (dimensionless) |
| `BEAMS.INFLUENCE_REACTION_B` | span (L), load_x (L) | `rm_beams_influence_reaction_b` | Right reaction per unit force (dimensionless) |
| `BEAMS.INFLUENCE_SHEAR` | span (L), section (L), load_x (L) | `rm_beams_influence_shear` | Shear per unit force (dimensionless) |
| `BEAMS.INFLUENCE_MOMENT` | span (L), section (L), load_x (L) | `rm_beams_influence_moment` | Moment per unit force (L) |
| `BEAMS.INFLUENCE_DEFLECTION` | span (L), section (L), load_x (L), e (F/L²), i (L⁴) | `rm_beams_influence_deflection` | Upward deflection per unit force (L/F) |
| `BEAMS.INFLUENCE_SLOPE` | span (L), section (L), load_x (L), e (F/L²), i (L⁴) | `rm_beams_influence_slope` | Counterclockwise slope per unit force (rad/F) |
| `BEAMS.MOVING_MAX_MOMENT_AT` | span (L), section (L), axles (F), spacings (L) | `rm_beams_moving_max_moment_at` | moment (F L), section (L), front (L) |
| `BEAMS.MOVING_MAX_MOMENT` | span (L), axles (F), spacings (L) | `rm_beams_moving_max_moment` | moment (F L), section (L), front (L) |
| `BEAMS.SEARCH_EXTREMES` | beam (kind, args[4]), e (F/L²), i (L⁴), couples (L) | `rm_beams_search_extremes` | moment (F L), position (L), upward deflection (L), position (L) |
| `BEAMS.CONTINUOUS_SPAN_ENDS` | spans (length (L), w (F/L), p (F), a (L), repeated) | `rm_beams_continuous_span_ends` | Per span: left/right moments (F L), left/right shears (F) |
| `BEAMS.CONTINUOUS_AT` | spans (as above), span (zero-based index), x (L), e (F/L²), i (L⁴) | `rm_beams_continuous_at` | shear (F), moment (F L), slope (rad), upward deflection (L) |
| `BEAMS.CONTINUOUS_EXTREMES` | spans (as above), e (F/L²), i (L⁴) | `rm_beams_continuous_extremes` | Per span: moment (F L), position (L), upward deflection (L), position (L) |
| `BEAMS.STIFFNESS_SOLVE` | spans (length (L), e (F/L²), i (L⁴), load count, then per load: kind, four arguments), supports (node codes) | `rm_beams_stiffness_solve` | Per span: force A, force B (F), moment A, moment B (F L), deflection A (L), slope A (rad), deflection B (L), slope B (rad) |
| `BEAMS.STIFFNESS_AT` | spans and supports (as above), span (zero-based index), x (L) | `rm_beams_stiffness_at` | shear (F), moment (F L), slope (rad), upward deflection (L) |
| `BEAMS.REACTIONS` | beam (kind, args[4]) | `rm_beams_reactions` | force A (F), force B (F), moment A (F L), moment B (F L) |
| `BEAMS.LOADED_REACTIONS` | length (L), supports (0 simple-simple, 1 fixed-free, 2 fixed-fixed, 3 fixed-simple), loads (kind and four arguments for each load) | `rm_beams_loaded_reactions` | force A (F), force B (F), moment A (F L), moment B (F L) |
| `BEAMS.LOADED_AT` | length, supports, loads (as above), x (L), e (F/L²), i (L⁴) | `rm_beams_loaded_at` | shear (F), moment (F L), slope (rad), upward deflection (L) |
| `BEAMS.LOADED_EXTREMES` | length, supports, loads (as above), e (F/L²), i (L⁴) | `rm_beams_loaded_extremes` | moment (F L), position (L), upward deflection (L), position (L) |

For a load F, multiply a reaction, shear or moment influence result by F to obtain
force or moment. Multiply deflection or slope influence by F to obtain displacement
or rotation. The first six UDFs take scalar numbers. All stiffness inputs `e` and `i`
must be finite and greater than zero.

Array arguments are numeric ranges, flattened in row order. Axles and spacings each
allow at most 256 cells; there must be one fewer spacing than axles. Axles are finite
and nonnegative, and spacings are finite and positive. The front is the first axle's
position; following axles trail it by the cumulative spacings.
A beam range has exactly five cells: kind followed by four constructor arguments
(unused arguments are ignored). Couples lists every applied couple position and
allows at most 256 cells. A spans range repeats four cells per span and allows at
most 16 spans. Array results occupy one row, in the order listed in the table;
continuous results concatenate the per-span groups.

Beam kind numbers for `SEARCH_EXTREMES` are: 0 SimplePoint, 1 SimpleUniform,
2 SimplePartialUniform, 3 SimpleTriangular, 4 SimpleCouple, 5 SimpleEndMoments,
6 CantileverPoint, 7 CantileverUniform, 8 CantileverEndCouple,
9 CantileverPartialUniform, 10 CantileverTriangular, 11 FixedPoint, 12 FixedUniform,
13 ProppedPoint, 14 ProppedUniform, 15 OverhangPoint and 16 OverhangUniform.
The [C API beam table](https://github.com/ricemath/ricemath-beams/blob/main/docs/c-api.md#beam-kinds) gives the constructor arguments and units.
No load-kind or support enum is an XLL input for the beam kinds above.

The stiffness functions take 1 to 16 spans in one range. Each span is its length, e, i and the number of loads, followed by five cells per load: the kind and four arguments.
Load kinds are 0 point (args: a, p), 1 couple (a, m) and 2 distributed (a1, a2, w1, w2); unused arguments are 0.
`supports` has one node code per node (spans + 1): 0 free, 1 pinned, 2 fixed. A span range holds at most 512 cells and 100 loads.
Results are one row: `STIFFNESS_SOLVE` gives 8 cells per span, `STIFFNESS_AT` gives 4 cells. A bad kind, node code, load count or span index gives `#NUM!`.
Example: `=BEAMS.STIFFNESS_AT({4,1,1,1,2,0,4,3,3; ...}, {1,1}, 0, 2)` returns shear, moment, slope and deflection at x = 2 in span 0. The reference rows of `tests/data/stiffness.tsv` are checked by the harness at a relative tolerance of 1e-12 of the largest reference value. The `_f32` and uncertainty forms are not offered: the XLL uses `double` only.

## Errors

The C error kinds are 0 success, 1 invalid input, 2 length mismatch, 3 no value,
4 null pointer, 5 panic and 6 unknown error. The XLL decodes the kind from the
C status before converting it to a cell error:

| Cell error | Excel enum number | Cause |
|---|---|---|
| `#NUM!` | `xlerrNum = 36` | Invalid numeric input (kind 1) or a nonfinite computed result (kind 3) |
| `#VALUE!` | `xlerrValue = 15` | Other C errors, including length mismatch, null pointer, panic or unknown error |

Excel performs argument conversion before calling a numeric UDF and can also return
its own cell errors. The UDFs do not expose the optional C error-detail struct.
A zero span is an example of `#NUM!`.

## The declarations

`excel-xll/src/xll_abi.h` contains the project's own minimal Excel C API declaration
text for the public interface. No Microsoft SDK file is in the tree or fetched by
the build. The declarations are covered by this repository's `MIT OR Apache-2.0`
licence; they are not redistributed SDK headers.

Compile-time size checks pin Windows x64 pointers to 8 bytes, `XLOPER12` to 32 bytes,
and its type field to byte offset 24. The harness additionally pins array row and
column offsets to 8 and 12, callback numbers (`xlfRegister = 149`, `xlFree = 16384`,
`xlGetName = 16393`, `xlCoerce = 16386`) and cell error numbers. `xltypeNum = 1`,
`xltypeStr = 2`, `xltypeErr = 16` and `xlretSuccess = 0` identify the scalar values
and callback success used here. These checks are specific to the Windows x64 ABI.

## Example

In Excel, enter each formula below with a leading `=`. The inputs use metres;
reaction and shear results are dimensionless, and the moment influence is in metres.
The three successful results exercise reaction, shear and moment influence; the
fourth call has an invalid zero span. All three belong to the influence module,
and provide a compact scalar example of this XLL.
The harness prints numbers with `%.12g` (12 significant digits).

<!-- expected output of the XLL harness example -->
```text
BEAMS.INFLUENCE_REACTION_A(9,3) = 0.666666666667
BEAMS.INFLUENCE_SHEAR(9,4,3) = -0.333333333333
BEAMS.INFLUENCE_MOMENT(9,4,3) = 1.66666666667
BEAMS.INFLUENCE_REACTION_A(0,3) = #NUM!
```

## Uncertainty

Existing formulas do not change. A cell holds one number, so the same function name
cannot also take a value and standard deviation from separate cells. Use the `_U`
name and append one standard deviation for each input, in the same order.
An empty standard deviation cell counts as zero (an exact input). Each result spills
one row with three cells: value, standard deviation, note. The note is empty unless
an input or formula seam is within two standard deviations of a limit; read every
`near_limit` warning, which names the input. Units are those of the plain input.
The nominal result has the same bits as the plain formula. The standard deviation
uses the complete gradient and independent input deviations; correlation is not
an argument of these worksheet functions.

| Plain formula | Formula with standard deviations |
|---|---|
| `=BEAMS.INFLUENCE_REACTION_A(4,2)` | `=BEAMS.INFLUENCE_REACTION_A_U(4,2,0.001,0.002)` |

The plain formula returns `0.5`. The `_U` formula returns a row containing `0.5`,
its standard deviation, and an empty note. Cell references can replace every number.
A negative, infinite or NaN deviation is refused with a reason naming `std_dev`.
A jump makes the single output unavailable and refuses the call; it never reports
a misleading standard deviation. Continuous corners keep the value with a warning.

| Function | Nominal inputs, followed by deviations in that order |
|---|---|
| `BEAMS.INFLUENCE_REACTION_A_U` | span, load_x, std_span, std_load_x |
| `BEAMS.INFLUENCE_REACTION_B_U` | span, load_x, std_span, std_load_x |
| `BEAMS.INFLUENCE_SHEAR_U` | span, section, load_x, std_span, std_section, std_load_x |
| `BEAMS.INFLUENCE_MOMENT_U` | span, section, load_x, std_span, std_section, std_load_x |
| `BEAMS.INFLUENCE_DEFLECTION_U` | span, section, load_x, e, i, std_span, std_section, std_load_x, std_e, std_i |
| `BEAMS.INFLUENCE_SLOPE_U` | span, section, load_x, e, i, std_span, std_section, std_load_x, std_e, std_i |

The XLL returns `#NUM!` in the first two cells of a refused call and the reason
in the note cell, since native Excel error cells cannot hold custom error text.

The core uncertain beam methods `reactions`, `at` and `extremes` have no existing
Excel worksheet names and are outside this row. This includes SimplePoint,
SimpleUniform, SimpleTriangular, SimpleEndMoments, CantileverPoint,
CantileverUniform, CantileverEndCouple, CantileverTriangular, FixedUniform and
ProppedUniform. Moving loads, search, continuous and stiffness functions have
no core uncertain API and retain their existing worksheet forms.

## Open items

The forms with an uncertainty `BEAMS.REACTIONS_U` and `BEAMS.EXTREMES_U` are not written yet. The C library has `rm_beams_reactions_u` and `rm_beams_extremes_u`. The same work also adds the shape for beam inputs with a standard deviation for each input.

## Technical notes

The complete project check is:

```sh
nice -n 10 tools/gate.sh
```

The XLL steps build the C static library offline with two cargo jobs, cross-build
`target/xll/ricemath_beams.xll` and `target/xll/harness.exe`, lint both translation
units, then run the harness. The final line must be `GATE GREEN`; the gate requires all declared tools and targets.
There is no signing step and no certificate placeholder.

### Lint and tests

GCC uses C11 and the full warning/analyser flags in the build block above, including
`-Werror` and `-fanalyzer`. The gate runs clang-tidy with `excel-xll/.clang-tidy`,
a Windows GNU target, and the MinGW system headers. It runs cppcheck with
`--platform=win64 --enable=warning,style,performance,portability --error-exitcode=1
--inline-suppr --std=c11 --quiet -D_WIN64`, and both project include directories.
A lint exception must use `// NOLINT(<check>): <reason>` or
`// cppcheck-suppress <id> ; <reason>`.

The gate's harness command is:

```sh
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_beams.xll target/xll/fixture_results.tsv tests/fixtures
```

The prefix stays in `target/xll/wine`; the DLL overrides disable Mono and HTML
components. The gate generates `target/xll/fixture_results.tsv` first. The current
harness checks the registered functions with its numeric and invalid-input
cases against the C API with bit equality. It also consumes the results file and
replays the registered f64 fixture rows with bit equality, reporting unregistered
f64 rows separately. The XLL accepts f64 inputs, so f32 rows are not replayed.
It also checks registration, callbacks and ABI facts without requiring Excel.
This does not replace an installation check in Excel.

`excel-xll/tests/docs.h` is included in `harness.c`, so it is compiled, linked and
linted by the existing gate commands. It requires a table row for every registered
Excel name and compares the example below against calls to the exported XLL UDFs.
The first differing line is printed with its expected and documented values.
The check also mutates each example line and the closing fence in memory to verify
that changes fail comparison. It reads `docs/excel-xll.md` relative to the repository
root; a missing document fails the check.
