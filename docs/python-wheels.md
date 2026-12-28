# pyrmathbeams wheels

## Wheels that the workflow builds

The workflow `.github/workflows/wheels.yml` calls `.github/workflows/platform-wheels.yml`.
That shared workflow builds one wheel on each machine kind below.
These machine kinds are part of release 0.2.0, not of 0.1.2.
It uses `PyO3/maturin-action`.
Each wheel is an abi3 wheel for Python 3.11 and later.
The Python tag is `cp311` and the ABI tag is `abi3`.

| Machine kind | Operating system | CPU | Runner |
|---|---|---|---|
| `manylinux-x86_64` | Linux | x86_64 | `ubuntu-24.04` |
| `manylinux-aarch64` | Linux | aarch64 | `ubuntu-24.04-arm` |
| `macos-x86_64` | macOS | x86_64 | `macos-15-intel` |
| `macos-arm64` | macOS | arm64 | `macos-15` |
| `windows-x86_64` | Windows | x86_64 | `windows-2022` |
| `windows-arm64` | Windows | arm64 | `windows-11-arm` |
| `musllinux-x86_64` | Linux (musl) | x86_64 | `ubuntu-24.04` |
| `musllinux-aarch64` | Linux (musl) | aarch64 | `ubuntu-24.04-arm` |
| `manylinux-i686` | Linux | i686 | cross build |
| `manylinux-armv7` | Linux | armv7 | cross build |
| `manylinux-s390x` | Linux | s390x | cross build |
| `manylinux-riscv64` | Linux | riscv64 | cross build |
| `manylinux-ppc64le` | Linux | ppc64le | cross build |

The workflow sets `manylinux: auto` for the glibc wheels.
The Linux glibc wheels have a manylinux2014 tag (`manylinux_2_17`), so they need glibc 2.17 or later.
The C library for Linux is built in the same container, in `before-script-linux`.
The musl wheels use `musllinux_1_2`.
The Alpine C library build sets `RUSTFLAGS="-C target-feature=-crt-static"`, so the build writes a shared library.
Free-threaded wheels are built for Python 3.14t only, on Linux x86_64, macOS arm64 and Windows x86_64.
The pinned PyO3 does not support free-threaded Python before 3.14.
A wheel with `py3-none` tags is not built.

## What is inside a wheel

- The compiled pyo3 module `pyrmathbeams/_native_pyo3` (a file with `abi3` in its name on Linux and macOS, `pyrmathbeams/_native_pyo3.pyd` on Windows).
- The C library of `capi/` in `pyrmathbeams/_lib/`.
- The ctypes layer: `_native.py`, `_functions.py` and `_errors.py`.
- `__init__.py` and the stub files `__init__.pyi` and `_native_pyo3.pyi`.
- The marker file `py.typed`.
- The files `LICENSE-MIT` and `LICENSE-APACHE`.

`import pyrmathbeams` uses the compiled module.
It uses the ctypes layer when the compiled module cannot be imported.
`pyrmathbeams._BACKEND` is `"pyo3"` or `"ctypes"`.

## Dependencies

The package has no runtime dependency.
The `dependencies` list in `python/pyproject.toml` is empty.
The build needs `maturin` 1.9 or later and before 2.

## Source distribution

The shared workflow builds a source package, installs it from that file and runs the replay.
The source package holds `vendor/generated/num-core`, because `python/pyo3/Cargo.toml` names that crate.
`import pyrmathbeams` loads the C library from the compiled module when the package has no `_lib/` folder.
To build from source on a machine, see [python-install.md](python-install.md).

## How the workflow runs

`wheels.yml` starts on a tag that begins with `py-v` and on a manual start.
It calls `platform-wheels.yml` for every machine kind, the source package and the free-threaded wheels.
Each job builds the C library, builds the wheel and installs it in a fresh virtual environment.
It checks that `pyrmathbeams._BACKEND` is `pyo3`.
It runs `python/tests/test_replay.py` against the installed wheel.
The workflow keeps the wheels and the source package as workflow artifacts.
The job `publish` runs only on a `py-v` tag, and only when every build job is green.
It uploads every wheel and the source package to PyPI with trusted publishing.
It uses no secret.

## Shared workflow kinds

The shared workflow `platform-wheels.yml` has two kinds of package, set by `package-kind`:
`maturin` (default, as this page describes) and `ctypes` (a pure Python package with its own
build backend, built with `python -m build` and tested with unittest). See the section
"Package kinds" of [platforms.md](platforms.md) for the inputs and an example call.
