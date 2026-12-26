# CI template

This repository holds its own full workflow files. No workflow calls a workflow of another repository.
The source files are in `docs/sources/ci-template/`.
They come from template commit `15fc77b485c44db343662499f8178473234f911f`.

## Values

Each workflow has an `env` block at the top. This library uses these values.

| Name | Value | Files |
| --- | --- | --- |
| `LIB_CRATE` | `ricemath-beams` | `release-ci.yml` |
| `LIB_CAPI_PACKAGE` | `ricemath-beams-capi` | all three |
| `LIB_CAPI_FILE` | `ricemath_beams_capi` | all three |
| `LIB_HEADER` | `ricemath_beams.h` | `c-release.yml` |
| `LIB_WASM_PACKAGE` | `ricemath-beams-wasm` | `release-ci.yml`, `wheels.yml` |
| `LIB_PYTHON_PACKAGE` | `pyrmathbeams` | `release-ci.yml`, `wheels.yml` |
| `LIB_REPLAY_EXAMPLE` | `fixture_results` | `wheels.yml` |

The `publish` job of `wheels.yml` keeps the previous job.
Its environment is `pypi`. Its package is `pyrmathbeams`.
The wheel tests use `python/tests/test_replay.py` and `RICEMATH_BEAMS_RESULTS`.
The replay example writes `fixture_results.tsv`.

## Layers a library may lack

- No C library: delete `c-release.yml` and the C steps of `release-ci.yml`.
- No wasm crate: remove the replay steps that use it in `wheels.yml`.
- No Python package: delete `wheels.yml`.

## Fixed rules

- Test the core crate from the unpacked `.crate` package on every system (jobs `native`, `musl` and `emulated`); `.github/cross.toml` sets the QEMU runner for `emulated`.
- Pin each action to a full commit id.
- Use portable compiler options.
- Use current macOS runners: `macos-15-intel` and `macos-15`.
- Keep LF line ends. The `GIT_CONFIG_*` values in `env` set `core.autocrlf` and `core.eol` before checkout.

## crates.io

`release.yml` publishes the crate by trusted publishing. It uses no stored token.
The job `check` runs the tests and a package check.
The job `publish-crate` runs only for a pushed `v*` tag.

Values for this library in the `env` block of `release.yml`:

- `LIB_CRATE_INDEX_PATH`: `ri/ce/ricemath-beams`.
- `LIB_TOOLCHAIN`: the pinned Rust toolchain.

The owner sets up trusted publishing:

1. Create the GitHub environment `crates-io` in the repository settings.
2. On crates.io, open the crate settings, then Trusted Publishing.
   Add this repository, `release.yml` and `crates-io`.
3. Push one `v*` tag. Check that the publish run passes.
4. Delete the repository secret `CARGO_REGISTRY_TOKEN` after that run passes.

## Shared wheel workflow

`.github/workflows/platform-wheels.yml` is a reusable workflow with two package kinds (`maturin`
and `ctypes`). See "Package kinds" in [platforms.md](platforms.md) for the inputs and an example.
