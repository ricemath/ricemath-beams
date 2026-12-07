# Python package

## Status

The package `python/pyrmbeams/` goes to PyPI as `pyrmbeams`, a platform wheel with the C library
inside (`pyrmbeams/_lib/`). It needs Python 3.10 or later and the standard library only. The owner
does the first upload; `.github/workflows/wheels.yml` builds and tests the wheels, but it does not
publish them.

## Install

```sh
pip install pyrmbeams
```

```python
import pyrmbeams
```

To build the wheel from this repository (cargo is required):
`python3 -m pip wheel --no-deps -w target/wheels ./python`.

## Why ctypes

The package calls the C library of `capi/` (see [c-api.md](c-api.md)) through `ctypes`. It has no
compiled part of its own and no dependency, and the numbers are the numbers of the Rust core.

## Setup from the repository

The loader tries, in this order: `RICEMATH_BEAMS_LIB`, the library in `_lib/` next to `_native.py`
(an installed wheel), then `target/release/` of the repository.

1. Build the C library: `cargo build --release -p ricemath-beams-capi`. This makes
   `target/release/libricemath_beams_capi.so` (`.dylib` on macOS, `ricemath_beams_capi.dll` on Windows).
2. Make the package visible: `PYTHONPATH=python`.
3. To use another copy of the library, set `RICEMATH_BEAMS_LIB` to its path. When the library
   cannot be loaded, the import raises `LibraryNotFoundError` and names all three locations.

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
| `moving_max_moment_at`, `moving_max_moment_at_f32` | `rm_beams_moving_max_moment_at` | `MovingMoment` |
| `moving_max_moment`, `moving_max_moment_f32` | `rm_beams_moving_max_moment` | `MovingMoment` |
| `search_extremes`, `search_extremes_f32` | `rm_beams_search_extremes` | `Extremes` |
| `continuous_span_ends`, `continuous_span_ends_f32` | `rm_beams_continuous_span_ends` | tuple of `SpanEnds` |
| `continuous_at`, `continuous_at_f32` | `rm_beams_continuous_at` | `Response` |

Other public names:

| Name | Meaning |
|---|---|
| `BeamKind` | `IntEnum` of the 17 beam kinds, for the `beam` argument `(kind, values)` of `search_extremes` |
| `Extremes`, `MovingMoment`, `Reactions`, `Response`, `SpanEnds` | Frozen dataclasses of floats; the fields are those of the C structs |
| `SpanLoad` | Frozen dataclass `length w p a` for one span of `continuous_span_ends` and `continuous_at` |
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
example calls those C exports through `pyrmbeams._native`.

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
