# Python package

## Install

```sh
pip install pyrmathbeams
```

```python
import pyrmathbeams
```

The package needs CPython 3.11 or later.
It has no runtime dependency.
`.github/workflows/wheels.yml` calls `.github/workflows/platform-wheels.yml`, which builds and tests
wheels for every machine kind in the table of [python-wheels.md](python-wheels.md).
Those machine kinds are part of release 0.2.0, not of 0.1.2.

### Build from source

You must have cargo and maturin.
These commands are for Linux.
Run them in the root folder of the repository.

```sh
cargo build --release -p ricemath-beams-capi
mkdir -p python/pyrmathbeams/_lib
cp target/release/libricemath_beams_capi.so python/pyrmathbeams/_lib/
cp LICENSE-MIT LICENSE-APACHE python/
cd python
maturin build --release --out ../target/wheels
pip install ../target/wheels/pyrmathbeams-*.whl
```

On macOS, copy `libricemath_beams_capi.dylib`.
On Windows, copy `ricemath_beams_capi.dll`.

The wheel step of `tools/gate.sh` builds the wheel and installs it in a fresh virtual environment.
It checks that `pyrmathbeams._native_pyo3` is the module in use, and runs the replay.

## Package contents

The package `python/pyrmathbeams/` is an abi3 platform wheel with the name `pyrmathbeams`.
The wheel uses the compiled module `pyrmathbeams._native_pyo3` (pyo3, `python/pyo3/`).
It also holds the ctypes layer with the C library inside (`pyrmathbeams/_lib/`).

## Compiled module and ctypes layer

`import pyrmathbeams` imports the compiled module `pyrmathbeams._native_pyo3` when it is present, and uses
its functions for every name that it has. When it cannot be imported (for example a source checkout
with `PYTHONPATH=python`), the package uses the ctypes layer over the C library of `capi/` (see
[c-api.md](c-api.md)). The public names, the error classes, the fields and the messages are the same in
both cases: an error of the compiled module is raised as the class of the ctypes layer, with the same
fields. The numbers are the numbers of the Rust core in both cases.

Call overhead, ctypes vs pyo3: a ctypes call converts each argument and builds the result and detail
records in Python; the pyo3 module converts the arguments in compiled code. For a small function such
as `influence_moment`, the call through the compiled module takes less time than the call through
ctypes; the work of the Rust core is the same. The numbers measured on one machine are in the commit
message of the change that made the switch.

## Setup from the repository

The loader tries, in this order: `RICEMATH_BEAMS_LIB`, the library in `_lib/` next to `_native.py`
(an installed wheel), then `target/release/` of the repository, then the file of the compiled
module `pyrmathbeams._native_pyo3`.

1. Build the C library: `cargo build --release -p ricemath-beams-capi`. This makes
   `target/release/libricemath_beams_capi.so` (`.dylib` on macOS, `ricemath_beams_capi.dll` on Windows).
2. Make the package visible: `PYTHONPATH=python`.
3. To use another copy of the library, set `RICEMATH_BEAMS_LIB` to its path. When the library
   cannot be loaded, the import raises `LibraryNotFoundError` and names each location.

## API

Each function has an f64 form and an f32 form with the suffix `_f32`. The f32 form takes and gives
single precision values. The arguments are Python floats, integers and sequences. A function copies
its arguments, so a caller may change them after the call.

| Function (and `_f32`) | C function | Result |
|---|---|---|
| `influence_reaction_a`, `influence_reaction_a_f32` | `rm_beams_influence_reaction_a` | `float` |
| `influence_reaction_b`, `influence_reaction_b_f32` | `rm_beams_influence_reaction_b` | `float` |
| `influence_shear`, `influence_shear_f32` | `rm_beams_influence_shear` | `float` |
| `influence_moment`, `influence_moment_f32` | `rm_beams_influence_moment` | `float` |
| `influence_deflection`, `influence_deflection_f32` | `rm_beams_influence_deflection` | `float` |
| `influence_slope`, `influence_slope_f32` | `rm_beams_influence_slope` | `float` |
| `moving_max_moment_at`, `moving_max_moment_at_f32` | `rm_beams_moving_max_moment_at` | `MovingMoment` |
| `moving_max_moment`, `moving_max_moment_f32` | `rm_beams_moving_max_moment` | `MovingMoment` |
| `search_extremes`, `search_extremes_f32` | `rm_beams_search_extremes` | `Extremes` |
| `continuous_span_ends`, `continuous_span_ends_f32` | `rm_beams_continuous_span_ends` | tuple of `SpanEnds` |
| `continuous_at`, `continuous_at_f32` | `rm_beams_continuous_at` | `Response` |
| `continuous_extremes`, `continuous_extremes_f32` | `rm_beams_continuous_extremes` | tuple of `Extremes` |
| `stiffness_solve`, `stiffness_solve_f32` | `rm_beams_stiffness_solve` | tuple of `SpanSolution` |
| `stiffness_at`, `stiffness_at_f32` | `rm_beams_stiffness_at` | `Response` |

The scalar influence calls also accept `int` and `fractions.Fraction` through rounded
C forms. A float mixed with them uses checked double precision; `2**53 + 1` is
refused rather than silently rounded. All `numpy.float32` arguments select the
existing single precision call without importing numpy in the package.
See the [Number types section](../python/README.md#number-types) for examples and
structured-input exclusions. The suffix forms below explicitly select the input ABI:

| Ratio input | Integer input | Result |
|---|---|---|
<!-- @generated Python number API -->
| `influence_reaction_a_ratio` | `influence_reaction_a_i64` | rounded `float` |
| `influence_reaction_b_ratio` | `influence_reaction_b_i64` | rounded `float` |
| `influence_shear_ratio` | `influence_shear_i64` | rounded `float` |
| `influence_moment_ratio` | `influence_moment_i64` | rounded `float` |
| `influence_deflection_ratio` | `influence_deflection_i64` | rounded `float` |
| `influence_slope_ratio` | `influence_slope_i64` | rounded `float` |
<!-- end Python number API -->

Other public names:

| Name | Meaning |
|---|---|
| `BeamKind` | `IntEnum` of the 17 beam kinds, for the `beam` argument `(kind, values)` of `search_extremes` |
| `Extremes`, `MovingMoment`, `Reactions`, `Response`, `SpanEnds` | Frozen dataclasses of floats; the fields are those of the C structs |
| `BeamCase` | `IntEnum` of the cases of `beam_check` |
| `BeamCheck` | Frozen dataclass: `reactions`, `largest_shear`, `extremes`, `stress`, `span_ratio` |
| `beam_check`, `beam_check_f32` | Whole-beam check (`rm_beams_beam_check`); the load is by keyword: `a` and `p`, or `w` |
| `SpanLoad` | Frozen dataclass `length w p a` for one span of `continuous_span_ends` and `continuous_at` |
| `StiffnessSpan` | Frozen dataclass `length e i loads` for one span of the stiffness functions; a load is `(LoadKind, value, ...)` |
| `SpanSolution` | Result record of `stiffness_solve`: end forces, moments, deflections and slopes of one span |
| `LoadKind` | `IntEnum` `POINT`, `COUPLE`, `DISTRIBUTED` |
| `NodeSupport` | `IntEnum` `FREE`, `PINNED`, `FIXED`, one per node |
| `BeamsError` | Base class of every error of the C library |
| `InvalidInputError`, `LengthMismatchError` , `NullPointerError` | Subclasses of `BeamsError` and `ValueError` |
| `NoValueError` | Subclass of `BeamsError` and `ArithmeticError` |
| `PanicError`, `UnknownError` | Subclasses of `BeamsError` |
| `LibraryNotFoundError` | Subclass of `OSError`; the C library did not load |

An error has the fields `status` (the C status), `kind`, `kind_name`, `name` (the argument or core
field), `reason` and `position` (the 0-based C argument, or `None`). The fields `expected`, `found`,
`index`, `expected_value` and `found_value` exist only when the C library set them.

## Threads

The functions are safe to call from many threads. The C library has no state, each call makes its own
detail struct and result, and `ctypes` releases the interpreter lock during the foreign call.
`python/tests/test_threads.py` runs every fixture line 4 times in 8 threads and compares each outcome
with the serial run.

## Equal bits

A result has the bits of the Rust core. `python/tests/test_replay.py` replays every fixture line through
the package and compares values, status and field name with the native run, bit for bit. Errors keep
the class, the status and the detail of the C library.

## Example

The program is `python/examples/example.py`. It prints the lines of the C example. The pytest step of
the gate runs it and compares its output with the block below, and that block with the C example block
of [c-api.md](c-api.md). The package has no public name for the beam types and the loaded beam, so the
example calls those C exports through `pyrmathbeams._native`.

<!-- expected output of python/examples/example.py -->
```text
reactions 30 30
extremes 45 3 -0.0100446428571429 3
at -3.33333333333333 10 0.000165343915343915 -0.00228174603174603
at_f32 -3.33333 10 0.000165344 -0.00228175
loaded reactions 19.4074074074074 14.5925925925926 -20.8888888888889 -16.4444444444444
loaded extremes -20.8888888888889 0 -0.00130832882560196 2.82528716463913
moving 80 5 19
span 0 ends 0 -6 4.5 -7.5
span 1 ends -6 0 7.5 -4.5
status 257 invalid_input
error code 257 kind invalid_input position 0
error detail span: must be finite and greater than 0
```

## Numbers with uncertainty

Plain calls do not change. To carry a measurement through a scalar call, replace a number
with an object that has `nominal` and `std_dev` number attributes and supports arithmetic.
The package does not import or require `pyrmathuncertain`. If you use that package, the
calls are side by side below:

```python
import pyrmathbeams as beams
from pyrmathuncertain import Uncertain

plain = beams.influence_reaction_a(4.0, 2.0)
measured = beams.influence_reaction_a(4.0, Uncertain(2.0, 0.01))
```

Standard deviation has the unit of its input; zero marks an exact input.
The result keeps the caller's arithmetic and shared sources across calls.
The C library supplies the full gradient and checks limits and formula seams.
`NearLimitWarning` names the input when its two-standard-deviation interval reaches
a limit or a corner. A jump makes that output unavailable. An unavailable scalar
raises `BeamsError`; a record has `None` in that field and an `unavailable` map of reasons.
The map is shown when the record is printed. Invalid standard deviations name `std_dev`.

The four influence calls and `search_extremes` use the uncertainty forms of the C library.
Python has no public `reactions` or `at` call in this version; use influence
ordinates for a point-load response.
The beam kinds available there are simple point, uniform, triangular and end moments; cantilever
point, uniform, triangular and end couple; fixed uniform; and propped uniform.
End moments have no uncertain extremes.
Array inputs require plain numbers. A measured number in a batch array raises `TypeError`.

See [Numbers with an uncertainty](https://github.com/ricemath/ricemath-beams/blob/main/docs/guide/numbers-with-an-uncertainty.md) for plain and uncertain calls,
`near_limit` warnings, unavailable outputs and correlated inputs.
