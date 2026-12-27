# pyrmathbeams: notes for Python users

## Number types

The standard functions take Python floats and integers.
They use double precision (f64).
The functions with the suffix `_f32` use single precision.
They take and return single precision values as Python floats.

```python
import pyrmathbeams as beams

print(beams.influence_moment(10.0, 4.0, 6.0))
print(beams.influence_moment(10, 4, 6))
print(beams.influence_moment_f32(10.0, 4.0, 6.0))
```

## Sequences and buffers

Sequence arguments accept a list, a tuple or an `array.array`.
The ctypes layer also accepts a `memoryview`.
The compiled module copies a C-contiguous buffer of the right float type.
It reads any other object item by item.
A function copies its arguments, so you can change them after the call.

```python
import array
import pyrmathbeams as beams

axles = array.array("d", [10.0, 10.0])
print(beams.moving_max_moment(10.0, axles, (2.0,)))
```

## NaN and infinity

An input that is NaN or infinite is not permitted.
The function raises `InvalidInputError`.
A result that is not finite raises `NoValueError`.

```python
import math
import pyrmathbeams as beams

try:
    beams.influence_moment(math.nan, 4.0, 6.0)
except beams.InvalidInputError as error:
    print(error)
```

## Errors

Every error of the calculation library is a `BeamsError`.
The class depends on the error kind of the C status.

| Rust error | Python class | Also a |
|---|---|---|
| `InvalidInput` | `InvalidInputError` | `ValueError` |
| `LengthMismatch` | `LengthMismatchError` | `ValueError` |
| `NoValue` | `NoValueError` | `ArithmeticError` |
| null pointer (C library) | `NullPointerError` | `ValueError` |
| internal failure (C library) | `PanicError` | none |
| any other kind | `UnknownError` | none |

`LibraryNotFoundError` is an `OSError`.
It is not a `BeamsError`.
An error has the fields `status`, `kind`, `kind_name`, `name`, `reason` and `position`.
`position` is the 0-based argument position, or `None`.
The fields `expected` and `found` exist only when the library sets them.

```python
import pyrmathbeams as beams

try:
    beams.moving_max_moment(10.0, [10.0, 10.0], [2.0, 3.0])
except beams.LengthMismatchError as error:
    print(error.name, error.expected, error.found)
```

## Keyword arguments

Every argument can be a keyword argument.
No argument has a default value.
The names are the names in the stub file `__init__.pyi`.

```python
import pyrmathbeams as beams

print(beams.influence_moment(span=10.0, section=4.0, load_x=6.0))
```

## Threads and the GIL

The compiled module runs the calculation of the Rust core without the GIL.
The ctypes layer releases the GIL during the call to the C library.
The C library has no state.
`python/tests/test_threads.py` runs every fixture line in 8 threads.
It compares each outcome with the serial run.

## Compiled module or ctypes layer

`import pyrmathbeams` uses the compiled module `pyrmathbeams._native_pyo3` when it can import it.
A source checkout has no compiled module, so it uses the ctypes layer.
The name `pyrmathbeams._BACKEND` shows the layer in use.
It is `"pyo3"` or `"ctypes"`.
The public names, error classes and fields are the same for both layers.

```python
import pyrmathbeams as beams

print(beams._BACKEND in ("pyo3", "ctypes"))
```

## Differences from the Rust API

- A Rust function returns `Result`. A Python function raises a `BeamsError`.
- The Rust functions are generic over the float type. Python has one `_f32` function for each function.
- `search_extremes` takes a beam as a tuple `(BeamKind, values)`.
- Spans for the continuous functions are `SpanLoad` objects or tuples `(length, w, p, a)`.
- Results are frozen dataclasses of floats: `Extremes`, `MovingMoment`, `Reactions`, `Response` and `SpanEnds`.
- `continuous_span_ends` returns a tuple of `SpanEnds`.

## Source package, free-threaded Python and Pyodide

- The source package (sdist) is built with `tools/python/build_sdist.sh`. The workflow installs it in a clean
  environment and runs the replay. The package names `ricemath-core` so the source package holds
  `vendor/generated/num-core`. With no `_lib/` folder, the loader uses the compiled module file.
- Free-threaded Python (cp314t) has no abi3. These wheels build with
  `--no-default-features --features free-threaded` on Linux x86_64, macOS arm64 and Windows x86_64.
  The pinned PyO3 does not support free-threaded Python before 3.14, so 3.13t is not built.
  The feature makes the module declare that it does not need the global lock. The workflow checks, after
  the install, that the lock stays off and that `python/tests/test_threads_four.py` (4 threads) passes.
  The default wheels keep abi3 and do not declare it.
- Pyodide is left out. Reason: a Pyodide wheel needs the `pyodide-build` tool, an Emscripten SDK of the
  exact version that the Pyodide release uses, and a pinned Rust nightly for `wasm32-unknown-emscripten`.
  None of the three is pinned in this repository, and the pinned versions could not be read in the run
  that wrote this note (no network). A guessed pin would not be a pin. Add the job when the three
  versions are read from the Pyodide release table and pinned.

## Uncertainty protocol

A measured object supplies numeric `nominal` and `std_dev` attributes and arithmetic.
Only after ordinary numeric conversion fails does the binding inspect those attributes.
For correlations the binding uses `a.covariance(b)` when present, or the already loaded
class module's `covariance(a, b)` or `covariance_matrix([a, b])`. It imports no caller package.
Reusing the same object always gives full correlation. The affine output is the C nominal
value plus the sum of each full-gradient coefficient times `(input - input.nominal)`.
This keeps shared sources in subsequent arithmetic. The same route serves both backends
and both precisions; plain calls retain their existing native calculation.
