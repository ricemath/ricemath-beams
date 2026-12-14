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
