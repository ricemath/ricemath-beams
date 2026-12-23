# pyrmathbeams wheels

## Wheels that the workflow builds

The workflow `.github/workflows/wheels.yml` builds one wheel on each platform below.
It uses `PyO3/maturin-action`.
Each wheel is an abi3 wheel for Python 3.11 and later.
The Python tag is `cp311` and the ABI tag is `abi3`.

| Operating system | CPU | Runner | Wheel platform tag |
|---|---|---|---|
| Linux | x86_64 | `ubuntu-24.04` | `manylinux_2_17_x86_64` |
| Linux | aarch64 | `ubuntu-24.04-arm` | `manylinux_2_17_aarch64` |
| macOS | x86_64 | `macos-15-intel` | `macosx_*_x86_64` |
| macOS | arm64 | `macos-15` | `macosx_*_arm64` |
| Windows | AMD64 | `windows-2022` | `win_amd64` |

The workflow sets `manylinux: auto`.
The Linux wheels have a manylinux2014 tag (`manylinux_2_17`), so they need glibc 2.17 or later.
The C library for Linux is built in the same container, in `before-script-linux`.
No musllinux wheel is built.
The workflow sets no minimum macOS version.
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

No workflow step builds a source distribution.
To build from source, see [python-install.md](python-install.md).

## How the workflow runs

The workflow starts on a tag that begins with `v` and on a manual start.
Each job builds the C library, builds the wheel and installs it in a fresh virtual environment.
It checks that `pyrmathbeams._BACKEND` is `pyo3`.
It runs `python/tests/test_replay.py` against the installed wheel.
The workflow keeps the wheels as workflow artifacts.
It has no upload step and uses no secret.

## Shared workflow kinds

The shared workflow `platform-wheels.yml` has two kinds of package, set by `package-kind`:
`maturin` (default, as this page describes) and `ctypes` (a pure Python package with its own
build backend, built with `python -m build` and tested with unittest). See the section
"Package kinds" of [platforms.md](platforms.md) for the inputs and an example call.
