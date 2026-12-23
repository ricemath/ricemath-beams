# Platforms

The reusable workflow `.github/workflows/platform-tests.yml` tests a caller's
checkout. It has no secrets and grants only `contents: read`. Every external
action uses a full commit pin copied from an existing workflow in this repository.
It does not publish or tag. Each matrix has `fail-fast: false`, so one platform
failure does not cancel the remaining platforms.

| Job | Machines or targets | What it proves |
| --- | --- | --- |
| `native` | `ubuntu-24.04-arm`, `macos-15` (ARM), `macos-15-intel`, `windows-2025` (x86-64), `windows-11-arm` | Release workspace tests run on real Linux, macOS and Windows processors. The machine's C compiler links and runs the C smoke test against the static library. Windows uses MSVC for the runner architecture and the native system libraries reported by Rust. |
| `musl` | `ubuntu-24.04` (x86-64), `ubuntu-24.04-arm` (ARM64), each running an Alpine container | Release workspace tests and the C smoke test run against musl with the native processor and Alpine's C compiler. Checkout happens on the host because JavaScript actions need glibc. |
| `emulated` | `i686-unknown-linux-gnu`, `armv7-unknown-linux-gnueabihf`, `s390x-unknown-linux-gnu`, `riscv64gc-unknown-linux-gnu`, `powerpc64le-unknown-linux-gnu` | cross and QEMU run release tests of the root package only, covering 32-bit, big-endian and additional instruction sets. These jobs do not test foreign-language wrappers or the C smoke executable. |

Host workspace tests exclude the named WebAssembly member. These jobs do not
execute WebAssembly; the repository gate tests that wrapper separately. All Cargo
commands use the lockfile and at most two build jobs. The workflow fetches locked
dependencies on GitHub; the local gate remains offline. Alpine also installs its
C toolchain and cross downloads its target containers.

The Python sampling test checks repository tooling, rather than library results.
It prints `SKIPPED` with a reason if Python is missing. Tests that inspect tracked
repository lockfiles similarly skip if git is missing. An installed tool that
fails still fails its test. Library tests never skip for missing tools.

## Line endings

Git attributes are stored in `.github/.gitattributes` because the factory does
not retain new root files. Moving an attributes file into a folder alone limits
its scope to that folder. The workflow explicitly selects this file through
Git's `core.attributesFile` environment configuration, so its LF text rules and
binary exclusions apply throughout this repository. It also disables automatic
CRLF conversion before checkout on every runner. These settings apply only to
the workflow process; they do not write Git configuration files.

For local Git commands, select the same file explicitly from the repository root:

```sh
git -c core.attributesFile="$PWD/.github/.gitattributes" check-attr text eol -- src/lib.rs
```

Other repositories may copy `.github/.gitattributes` to use the same binary
exclusions. Without that optional file, the workflow still disables automatic
CRLF conversion and selects LF checkout endings.

## Call from another repository

Add a workflow like this in the caller's `.github/workflows/` folder. Replace
`<FULL_COMMIT_SHA>` with the reviewed **40-character** commit id containing this
workflow; do not use a moving branch or tag. The example deliberately leaves the
commit id unset until the owner's commit exists.

```yaml
name: platform-tests
on:
  push:
    tags: ['v*']
  workflow_dispatch:
permissions:
  contents: read
jobs:
  platforms:
    uses: ricemath/ricemath-beams/.github/workflows/platform-tests.yml@<FULL_COMMIT_SHA>
    with:
      crate-name: example-math
      c-library-package: example-math-capi
      wasm-package: example-math-wasm
      extra-args: --no-default-features
```

The three package inputs are required. `extra-args` defaults to an empty string
and accepts whitespace-separated Cargo test arguments, without shell quoting or
shell expressions. Arguments apply to every Rust test job, not to C builds.

The caller must provide a locked Cargo workspace, the named packages, a static C
library whose name is the C package name with hyphens replaced by underscores,
`capi/include/`, and `capi/tests/smoke.c`. The workflow always builds and runs that
smoke test; a missing smoke test fails the job.

This repository's `release-ci.yml` calls the local workflow at the same commit,
with only the version-tag `v*` and manual triggers. Regular `ci.yml` continues to
run the complete repository gate. Node's standard-library contract tests in
`.github/workflows/platform-tests.test.mjs` check the platform matrix, pins,
permissions, generic package inputs, release caller and this usage example.
Real runner results require a GitHub Actions run; local contract tests cannot
prove machine availability or cross-platform execution.

## Python wheels

The reusable workflow `.github/workflows/platform-wheels.yml` builds and tests the Python
wheels of a library. It grants only `contents: read`, does not publish and does not tag. Each
wheel is one artifact named `wheels-<platform>`. The caller keeps the publish job, because PyPI
checks the file that starts the upload. `wheels.yml` in this repository is the first caller.

| Platform | Build | Replay test of the installed wheel | State |
| --- | --- | --- | --- |
| `manylinux-x86_64` | `ubuntu-24.04`, manylinux container | clean venv on the runner | configured; awaiting CI |
| `manylinux-aarch64` | `ubuntu-24.04-arm`, manylinux container | clean venv on the runner | configured; awaiting CI |
| `macos-x86_64` | `macos-15-intel` | clean venv on the runner | configured; awaiting CI |
| `macos-arm64` | `macos-15` | clean venv on the runner | configured; awaiting CI |
| `windows-x86_64` | `windows-2022` | clean venv on the runner | configured; awaiting CI |
| `windows-arm64` | `windows-11-arm` | clean venv on the runner | configured; awaiting CI |
| `musllinux-x86_64` | `ubuntu-24.04`, `musllinux_1_2` | clean Alpine container | configured; awaiting CI |
| `musllinux-aarch64` | `ubuntu-24.04-arm`, `musllinux_1_2` | clean Alpine container | configured; awaiting CI |
| `manylinux-i686` | cross build, `i686-unknown-linux-gnu` | clean Debian container under QEMU | configured; awaiting CI |
| `manylinux-armv7` | cross build, `armv7-unknown-linux-gnueabihf` | clean Debian container under QEMU | configured; awaiting CI |
| `manylinux-s390x` | cross build, `s390x-unknown-linux-gnu` | clean Debian container under QEMU | configured; awaiting CI |
| `manylinux-riscv64` | cross build, `riscv64gc-unknown-linux-gnu` | clean Debian container under QEMU | configured; awaiting CI |
| `manylinux-ppc64le` | cross build, `powerpc64le-unknown-linux-gnu` | clean Debian container under QEMU | configured; awaiting CI |

Every test installs the wheel without dependencies in a clean environment and runs the replay
of the fixtures against the results of the native example. The replay compares bits.
These entries describe configured jobs, not successful builds. No run of these jobs has happened yet: the first GitHub run can show that the build tool or
PyPI does not take a platform. Then the platform moves to the list below with the reason.

### Left out

| Platform | Reason |
| --- | --- |
| Source package (sdist) | The owner deferred it to a dependent task. It needs a build backend that copies the Rust source of the library, of the C library and of the compiled module into the package, and a change of `python/pyproject.toml`. |
| Free-threaded Python (`cp313t`) | Needs a second wheel built without abi3, because abi3 does not exist for free-threaded builds. Not built in this row. |
| Pyodide (WebAssembly) | Needs the `wasm32-unknown-emscripten` target, a pinned Emscripten version and a build with `pyodide build`. The C library is not used there. Not built in this row. |

### Package kinds

The input `package-kind` selects the kind. The default is `maturin`: a PyO3 module built with
maturin and a replay test, as above. A caller that sets no new input needs no change.

The kind `ctypes` is for a pure Python package in `python/` that loads the C library with ctypes,
has its own build backend in `python/pyproject.toml` and has unittest tests. It runs the job
`ctypes` on the six native platforms of the table above, with the same pinned actions, and it
does not run maturin. Each job builds the C library with cargo (in a manylinux_2_28 container on
Linux), copies it to `python/<package>/_lib/`, builds the wheel with `python -m build`, sets the
platform tag with `python -m wheel tags`, installs the wheel in a clean virtual environment and
runs `test-command`. Inputs for this kind:

- `c-library-dir`: folder of the C library crate (default: the repository root).
- `test-command`: default `python -m unittest discover -s python/tests -v`. It runs from the
  repository root with the clean environment first on `PATH`.
- `replay-package` and `replay-results-variable` are still required inputs but this kind does not use them.

```yaml
    uses: ricemath/ricemath-beams/.github/workflows/platform-wheels.yml@<FULL_COMMIT_SHA>
    with:
      package-kind: ctypes
      python-package: czt
      c-library-package: czt-capi
      c-library-dir: capi
      library-stem: czt_capi
      replay-package: czt
      replay-results-variable: UNUSED
      test-command: python -m unittest discover -s python/tests
```

### Call from another repository

Use the reviewed **40-character** commit id of this workflow in place of `<FULL_COMMIT_SHA>`.
The caller needs `python/<package>/`, `python/tests/test_replay.py`, a replay example that prints
the fixture results, `LICENSE-MIT` and `LICENSE-APACHE`. Set `replay-results-variable` to the
environment variable that the replay test reads for its results file. All Cargo builds use at
most two jobs. The publish job stays in the caller.

```yaml
name: wheels
on:
  push:
    tags: ['py-v*']
permissions:
  contents: read
jobs:
  wheels:
    uses: ricemath/ricemath-beams/.github/workflows/platform-wheels.yml@<FULL_COMMIT_SHA>
    permissions:
      contents: read
    with:
      python-package: example_math
      c-library-package: example-math-capi
      replay-package: example-math-wasm
      replay-results-variable: EXAMPLE_MATH_RESULTS
      replay-example: fixture_results
      library-stem: example_math_capi
  publish:
    needs: [wheels]
    runs-on: ubuntu-24.04
    environment: pypi
    permissions:
      id-token: write
      contents: read
    steps:
      - uses: actions/download-artifact@<FULL_COMMIT_SHA>
        with:
          pattern: wheels-*
          merge-multiple: true
          path: dist
```
