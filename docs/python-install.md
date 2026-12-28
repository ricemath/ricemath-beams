# Install pyrmathbeams

## Install from PyPI

Run this command:

```sh
pip install pyrmathbeams
```

The package needs Python 3.11 or later.
It has no runtime dependency.
The wheel has the tag `cp311-abi3`.
One wheel works with Python 3.11 and with later versions on the same platform.

## Use a virtual environment

On Linux and macOS:

```sh
python3 -m venv .venv
. .venv/bin/activate
pip install pyrmathbeams
```

On Windows:

```bat
py -m venv .venv
.venv\Scripts\activate
pip install pyrmathbeams
```

## Check the install

Run this code.
It uses the example of the package README.

```python
import pyrmathbeams as beams

beam = (beams.BeamKind.SIMPLE_UNIFORM, (6.0, 10.0))
extremes = beams.search_extremes(beam, 210e6, 8.0e-5, [])
print(f"moment {extremes.moment_value:.4g} kN·m at {extremes.moment_x:.4g} m")
```

It prints this line:

```text
moment 45 kN·m at 3 m
```

## Build from source

Use this procedure when no wheel matches your platform.
The steps are for Linux.

1. Install the Rust version that `rust-toolchain.toml` names (1.100.1).
2. Install `maturin`.
3. Build the C library in the root folder of the repository:

   ```sh
   cargo build --release -p ricemath-beams-capi
   ```

4. Copy the C library and the licence files:

   ```sh
   mkdir -p python/pyrmathbeams/_lib
   cp target/release/libricemath_beams_capi.so python/pyrmathbeams/_lib/
   cp LICENSE-MIT LICENSE-APACHE python/
   ```

5. Build the wheel with the command of `tools/gate.sh`:

   ```sh
   cd python
   maturin build --offline --locked --release --interpreter python3 --auditwheel skip \
     --target-dir ../target/pyo3-wheel --out ../target/wheels
   ```

6. Install the wheel:

   ```sh
   pip install ../target/wheels/pyrmathbeams-*.whl
   ```

The option `--offline` stops network use.
Fetch the Rust crates before you run the command.
On macOS, copy `libricemath_beams_capi.dylib`.
On Windows, copy `ricemath_beams_capi.dll`.

## Use your own C library

The package loads a C library through `ctypes`.
It looks in this order:

1. The file that the environment variable `RICEMATH_BEAMS_LIB` names.
2. The folder `_lib/` next to `_native.py` (an installed wheel).
3. The folder `target/release/` of the repository.
4. The file of the compiled module `pyrmathbeams._native_pyo3`.

When `RICEMATH_BEAMS_LIB` is set, the package tries only that file.
Set it to the path of a library that you built:

```sh
RICEMATH_BEAMS_LIB=target/release/libricemath_beams_capi.so python3 -c "import pyrmathbeams"
```

## Error when no library is found

When no library loads, `import pyrmathbeams` raises `LibraryNotFoundError`.
The message names the value of `RICEMATH_BEAMS_LIB`, the wheel library, the repository library
and the compiled module.
It has this form:

```text
RICEMATH_BEAMS_LIB=None; wheel library: <path>; repository library: <path>; compiled module: <path>; <system error>
```

## Uninstall

Run this command:

```sh
pip uninstall pyrmathbeams
```
