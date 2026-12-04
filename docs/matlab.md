# MATLAB and Octave functions

## Status

The `ricemath.beams` namespace is not published on File Exchange or as an Octave package.
Build the C-library MEX gateway and generated functions from this checkout. Packages require
Octave >= 8.0.0 and a MEX built for the recipient's operating system, architecture and Octave ABI.
Use consistent units and the sign/endpoint rules in [c-api.md](c-api.md#sign-rules) and `PLAN.md` S1–S7.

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

`build_pkg(out_dir, mex_file)` returns `ricemath-beams-0.1.0.tar.gz` under an external `out_dir`.
It stages sources, generated namespace, MEX, DESCRIPTION, INDEX and both licences there, then cleans up.
It rejects paths inside the checkout. Python 3 supplies the generator's `--list` at build time only;
the installed functions use the statically linked C library. To remove the package:
`pkg('unload', 'ricemath-beams'); pkg('uninstall', '-local', 'ricemath-beams');`.
Tests isolate `pkg prefix` and `pkg local_list` in a temporary interpreter and directory.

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

Other hosts need their platform's static library and linker options. Build MATLAB and Octave MEX
binaries separately. MATLAB is not run by the gate (no licence); `checkcode` is an owner step (D54).

## API

Any `single` numeric input selects the `_f32` C export and single results; otherwise inputs and
results use `double`. Full real numeric/logical inputs are accepted, including integers;
complex/sparse inputs are rejected. Influence-call scalars broadcast; nonscalars need identical sizes.
Record/slice calls take scalar parameters. Results are structs of numeric fields: continuous fields
are N-by-1, other record fields 1-by-1. Span indices are **zero-based**.

Result keys: R = `force_a, force_b, moment_a, moment_b`; A = `shear, moment, slope, deflection`;
E = `moment_value, moment_x, deflection_value, deflection_x`; M = `value, section, front`;
S = `moment_left, moment_right, shear_left, shear_right`.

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

The gateway supplies C counts/buffers. `rm_beams_kind_name`, `rm_beams_status_name`,
`rm_beams_error_kind` and `rm_beams_error_kind_name` have no separate MATLAB wrapper.

- `beam`: five-entry `[kind arg1 arg2 arg3 arg4]`; kinds 0–16, arguments and unused zeros follow
  [the C beam table](c-api.md#beam-kinds).
- `loads`: N-by-5 rows, point `[0 a p 0 0]`, couple `[1 a m 0 0]`, distributed `[2 a1 a2 w1 w2]`.
  Empty: `zeros(0, 5)`. Supports: 0 simple-simple, 1 fixed-free, 2 fixed-fixed, 3 fixed-simple.
- `spans`: N-by-4 `[length w p a]`, 1–16 spans, shared `e, i`; `span` is a zero-based row, `x` local.
- `axles`, `spacings`, `couples`: row/column vectors. Axles are nonnegative, at least one;
  `numel(spacings) == numel(axles) - 1`. Empty spacings/couples: `[]`. Search needs all couple positions.
- Lengths, `e`, `i` are finite and positive; positions lie inside the beam, loads are finite.
  Units: length L, force F, `e` F/L², `i` L⁴, moments F·L, deflections L, slopes radians.

`r = ricemath.beams.at(beam, x, e, i)` throws core errors. The two-output form `[r, err] = ...`
returns `err = []` on success, or `r = []` and an error struct on failure; one failed array element
discards the entire result. Fields: `status` (C code), `kind_name`, `field`, `reason`, `message`;
optional `expected`, `found`, `index` (uint64), `expected_value`, `found_value` (double) appear only
when valid in [C detail](c-api.md#error-details).

Thrown identifiers have prefix `ricemath:beams:` and suffix `invalid_input`, `length_mismatch`,
`no_value`, `null_pointer`, `panic`, or `unknown_error`. Wrapper/gateway validation uses
`ricemath:beams:argument` (including malformed records and invalid kind/index codes), which throws
even with two outputs; the two-output form handles C outcomes only.

## Bits

Calls use the Rust core through C; `single` computes in f32, and square roots use `libm`.
C/Rust replay checks both precisions. MATLAB tests currently check selected bits and error details;
they do not consume the gate's `target/matlab/fixture_results.tsv` for full fixture replay.
Fixture values come only from `tools/oracle/` generators.

## Lint and tests

Run `tools/gate.sh` from the root; success ends with `GATE GREEN`. Its MATLAB steps check:

- `python3 -I tools/matlab/gen_mex.py --check` against the C header; never hand-edit generated files.
- `mh_style matlab`, `mh_lint matlab`, `mh_metric --ci matlab` when installed.
- Gateway C lint: GCC warnings as errors and analyzer, plus clang-tidy and cppcheck when available.
- The MEX build and every `matlab/tests/test_*.m` via `run_tests()`. `test_docs.m` checks example
  source, output (with line diagnostics), and function coverage; `test_pkg.m` builds, installs, loads,
  calls and uninstalls in temporary folders. `test_errors.m` checks core error codes/details.
- Native `fixture_results` generation; full MATLAB fixture replay remains a gap.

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
