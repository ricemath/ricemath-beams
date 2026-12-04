# MATLAB and Octave functions

## Status

The `ricemath.beams` namespace is not published. There is no File Exchange upload or public
Octave package. Use this checkout to build one MEX gateway over the C library, plus the generated
MATLAB functions. The Octave package requires Octave 8.0.0 or later. The package includes a binary
MEX: build it for the recipient's operating system, architecture and Octave ABI.

The functions use one consistent caller-chosen unit system. Positions start at the left end;
positive applied forces act downward, positive couples act clockwise, positive reactions act
upward, positive bending moments sag, and positive deflections point upward. Slopes are positive
counterclockwise. The full sign rules and endpoint conventions are in [c-api.md](c-api.md#sign-rules)
and `PLAN.md`, S1 to S7.

## Build with Octave

From the repository root on Linux, with Cargo, a C compiler, Octave and `mkoctfile` installed:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-beams-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_beams_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_beams_mex.mex
```

In Octave, from that same directory, expose the source checkout:

```octave
root = pwd();
addpath(fullfile(root, 'matlab/src'), fullfile(root, 'matlab/generated'), ...
        fullfile(root, 'target/matlab'));
r = ricemath.beams.influence_reaction_a(8, 2);
assert(r == 0.75);
```

To build and install a local package instead, use a new Octave session without those source paths:

```octave
root = pwd();
addpath(fullfile(root, 'matlab/pkg'));
archive = build_pkg(tempname(), fullfile(root, 'target/matlab/ricemath_beams_mex.mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-beams');
r = ricemath.beams.influence_reaction_a(8, 2);
```

`build_pkg(out_dir, mex_file)` returns `ricemath-beams-0.1.0.tar.gz` under `out_dir`.
It stages the sources, generated namespace, supplied MEX, DESCRIPTION, generated INDEX and both
licences in a temporary subdirectory there, removes that staging directory on exit, and never
writes into the repository. `out_dir` must be outside the checkout. Python 3 is needed at build time
for the generator's `--list`; it is not needed by the installed functions. The C library is linked
statically into the MEX. To remove the installed package use
`pkg('unload', 'ricemath-beams'); pkg('uninstall', '-local', 'ricemath-beams');`.

The package test uses a separate interpreter, temporary `pkg prefix` directories and a temporary
`pkg local_list`, so it does not alter the user's installed packages.

## Build with MATLAB

Build the C static library for the MATLAB host first. On Linux, with a configured MATLAB C compiler,
create `target/matlab` and run this command from the repository root in MATLAB:

```matlab
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_beams_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', '-output', 'ricemath_beams_mex');
addpath(fullfile(pwd, 'matlab/src'), fullfile(pwd, 'matlab/generated'), ...
        fullfile(pwd, 'target/matlab'));
```

Use the platform's static library name and linker options on other systems. An Octave MEX binary
is not a MATLAB MEX binary. The gate does not run MATLAB: no MATLAB licence is available.
MATLAB `checkcode` is an owner step (D54), separate from the Octave and miss_hit checks.

## API

All computing calls below also map to the C export with `_f32` appended when **any** numeric input
is `single`. Otherwise inputs are converted to `double`. Numeric results and struct result fields
keep the selected precision. Full real numeric and logical inputs are accepted by the wrapper;
complex and sparse inputs are rejected. Integer and logical inputs are converted to double.

For scalar-only influence calls, scalars broadcast and all nonscalar inputs must have identical
sizes; outputs keep that size. Calls with beam records or slices take scalar numeric parameters
and the record/vector inputs described below. Continuous result fields are N-by-1 column vectors;
other record calls return 1-by-1 result fields. Results are structs of numeric fields, not arrays
of structs. MATLAB span indices, like C span indices, are **zero-based**.

In the table, `R` means `force_a, force_b, moment_a, moment_b`; `A` means
`shear, moment, slope, deflection`; `E` means
`moment_value, moment_x, deflection_value, deflection_x`; `M` means `value, section, front`;
`S` means `moment_left, moment_right, shear_left, shear_right`.

| C export (also `_f32` for computing calls) | MATLAB call with arguments | Result fields |
|---|---|---|
| `rm_beams_reactions` | `ricemath.beams.reactions(beam)` | R |
| `rm_beams_at` | `ricemath.beams.at(beam, x, e, i)` | A |
| `rm_beams_extremes` | `ricemath.beams.extremes(beam, e, i)` | E |
| `rm_beams_search_extremes` | `ricemath.beams.search_extremes(beam, e, i, couples)` | E |
| `rm_beams_loaded_reactions` | `ricemath.beams.loaded_reactions(length, supports, loads)` | R |
| `rm_beams_loaded_at` | `ricemath.beams.loaded_at(length, supports, loads, x, e, i)` | A |
| `rm_beams_loaded_extremes` | `ricemath.beams.loaded_extremes(length, supports, loads, e, i)` | E |
| `rm_beams_influence_reaction_a` | `ricemath.beams.influence_reaction_a(span, load_x)` | numeric value |
| `rm_beams_influence_reaction_b` | `ricemath.beams.influence_reaction_b(span, load_x)` | numeric value |
| `rm_beams_influence_shear` | `ricemath.beams.influence_shear(span, section, load_x)` | numeric value |
| `rm_beams_influence_moment` | `ricemath.beams.influence_moment(span, section, load_x)` | numeric value |
| `rm_beams_influence_deflection` | `ricemath.beams.influence_deflection(span, section, load_x, e, i)` | numeric value |
| `rm_beams_influence_slope` | `ricemath.beams.influence_slope(span, section, load_x, e, i)` | numeric value |
| `rm_beams_moving_max_moment_at` | `ricemath.beams.moving_max_moment_at(span, section, axles, spacings)` | M |
| `rm_beams_moving_max_moment` | `ricemath.beams.moving_max_moment(span, axles, spacings)` | M |
| `rm_beams_continuous_span_ends` | `ricemath.beams.continuous_span_ends(spans)` | S (N rows) |
| `rm_beams_continuous_at` | `ricemath.beams.continuous_at(spans, span, x, e, i)` | A |
| `rm_beams_continuous_extremes` | `ricemath.beams.continuous_extremes(spans, e, i)` | E (N rows) |
| `rm_beams_version` | `ricemath.beams.version()` | version character vector |
| gateway dispatch table (no C export) | `ricemath.beams.functions()` | column cell array of computing function names |

`rm_beams_kind_name`, `rm_beams_status_name`, `rm_beams_error_kind` and
`rm_beams_error_kind_name` have no separate MATLAB wrapper. The namespace reports errors as below.
Vector counts and output buffers of the C API are supplied by the gateway.

- `beam` is `[kind arg1 arg2 arg3 arg4]`, a vector of exactly five entries. Kind codes 0 to 16,
  constructor argument order, and unused zero entries follow [the C beam table](c-api.md#beam-kinds).
- `loads` is N-by-5, each row `[kind arg1 arg2 arg3 arg4]`: kind 0 is point `[0 a p 0 0]`,
  kind 1 is couple `[1 a m 0 0]`, kind 2 is distributed `[2 a1 a2 w1 w2]`.
  Use `zeros(0, 5)` for no loads. `supports` is 0 (simple-simple), 1 (fixed-free),
  2 (fixed-fixed), or 3 (fixed-simple).
- `spans` is N-by-4 `[length w p a]`, with 1 to 16 spans; `span` selects a zero-based row.
  `x` is local to that span. All spans have the same stiffness `e, i`.
- `axles`, `spacings` and `couples` are row or column vectors. Axle forces are nonnegative;
  there is at least one axle, and `numel(spacings) == numel(axles) - 1`.
  Use `[]` for no spacings or couples. Explicit search needs every applied couple position.
- Beam lengths (`span` or `length`), `e`, and `i` must be finite and positive. The continuous
  `span` index is an integer from 0 to N - 1. Positions must lie within their beam.
  Forces and intensities must be finite. Units are length L, force F, `e` F/L² and `i` L⁴;
  moments use F·L, deflections L and slopes radians.

There are two output forms: `r = ricemath.beams.at(beam, x, e, i)` throws a core error;
`[r, err] = ricemath.beams.at(beam, x, e, i)` returns `err = []` on success, or `r = []`
and the complete error on failure. For arrays, any failed element discards the entire result.
The error struct has `status` (the encoded C code), `kind_name`, `field`, `reason`, and `message`.
The optional fields `expected`, `found`, `index` (uint64), `expected_value`, `found_value` (double)
exist only when the C detail marks them valid. See [C error details](c-api.md#error-details).

Thrown identifiers are `ricemath:beams:invalid_input`, `ricemath:beams:length_mismatch`,
`ricemath:beams:no_value`, `ricemath:beams:null_pointer`, `ricemath:beams:panic`, and
`ricemath:beams:unknown_error`. Wrapper/gateway argument errors use `ricemath:beams:argument`
and throw even with two requested outputs. These include malformed record sizes and invalid kind
or index codes. The two-output form catches C outcomes, not MATLAB argument validation errors.

## Bits

The wrapper performs no beam calculations. Each operation calls the Rust core through the C ABI;
`single` selects the f32 calculation, rather than rounding an f64 result. The core square root uses
`libm`. The C/Rust fixture replay checks the native computations for both precisions. The current MATLAB
tests check selected exact bits and core error details; they do not yet replay every fixture row.
The gate generates `target/matlab/fixture_results.tsv`, but the current MATLAB tests do not consume
it. The fixture values come only from the generators under `tools/oracle/`.

## Lint and tests

Run `tools/gate.sh` from the root; success ends with `GATE GREEN`. Its MATLAB steps check:

- `python3 -I tools/matlab/gen_mex.py --check` against the C header; never hand-edit generated files.
- `mh_style matlab`, `mh_lint matlab`, `mh_metric --ci matlab` when installed.
- Gateway C lint: GCC warnings as errors and analyzer, plus clang-tidy and cppcheck when available.
- The `mkoctfile --mex` build above and every `matlab/tests/test_*.m` via `run_tests()`.
  `test_docs.m` compares this example's source and each output line, reports the changed line,
  and checks every generator `--list` function is documented. `test_pkg.m` builds, installs,
  loads, calls, unloads and uninstalls a temporary package with cleanup on failure.
- Native fixture results from the gate's `fixture_results` example. `test_errors.m` checks core
  error codes and detail fields in both precisions; full MATLAB fixture replay remains a gap.

For the Octave test step alone, after building the MEX:

```sh
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-beams-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_BEAMS_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
```

Lint exceptions require a reason, using only
`%| pragma Justify(mh_metric, "<metric>", "<reason>");` or
`% mh:ignore_style -- <reason>`. The generated namespace is written by `tools/matlab/gen_mex.py`.

## Example

The script is `matlab/examples/example.m`. With the bindings on the path, run it with
`eval(fileread('matlab/examples/example.m'))` from the repository root.

```matlab
% EXAMPLE  Reactions, response, influence, moving loads, and a recoverable error.
% Copyright (c) 2026 Kevin J. Rice
beam = [1 6 10 0 0];
r = ricemath.beams.reactions(beam);
fprintf('reactions %.12g %.12g\n', r.force_a, r.force_b);
r = ricemath.beams.at(beam, 3, 210e6, 8e-5);
fprintf('midspan %.12g %.12g\n', r.moment, r.deflection);
r = ricemath.beams.influence_reaction_a(single(8), 2);
fprintf('influence single %.12g\n', r);
r = ricemath.beams.moving_max_moment_at(8, 4, [10 20], 2);
fprintf('moving %.12g %.12g %.12g\n', r.value, r.section, r.front);
r = ricemath.beams.continuous_span_ends([4 3 0 0; 4 3 0 0]);
fprintf('span ends %.12g %.12g\n', r.moment_right(1), r.moment_right(2));
[~, err] = ricemath.beams.influence_reaction_a(-1, 0);
fprintf('error %.12g %s %s\n', err.status, err.kind_name, err.field);
```

<!-- expected output of matlab/examples/example.m -->
```text
reactions 30 30
midspan 45 -0.0100446428571
influence single 0.75
moving 50 4 6
span ends -6 0
error 257 invalid_input span
```
