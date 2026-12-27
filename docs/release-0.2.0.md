# Release 0.2.0

Every package file says 0.2.0. Until the release, a user can install 0.1.2 only. The tests `tests/package_versions.rs` and `tools/check_versions.py` fail when two files differ.

## Order

Run the gate first: `tools/gate.sh` must end with `GATE GREEN`. Publish in this order; go to the next step only when the check of the step before passes.

1. Rust crate: tag `v0.2.0`, then `cargo publish` for `ricemath-beams`. The other registries do not need it, but the C archive and the other packages are built from the same commit.
2. C archives: tag `c-v0.2.0`; the workflow builds the five archives and the GitHub release.
3. Python: tag `py-v0.2.0`; the workflow builds the wheels and the source package and uploads `pyrmathbeams` to PyPI.
4. npm: tag `wasm-v0.2.0`; the workflow publishes the WebAssembly package from `wasm/js`.
5. Go: tag `go/v0.2.0` (the module `ricemath.com/beams`).
6. Maven Central (Java): the workflow `maven.yml` with tag `v0.2.0`.
7. Perl, MATLAB, Excel, Ada, R, C# and Fortran: publish each with its own page in `docs/` after steps 1 to 3 pass.

The owner pushes the tags and runs the publish commands. A task of the factory does none of this.

## Check after the release

- Rust: `cargo add ricemath-beams@0.2.0` in a new project builds.
- C: download each archive and run the check of `tests/c-archives/`; `rm_beams_version()` returns `0.2.0`.
- Python: `pip install pyrmathbeams==0.2.0` in a new virtual environment; `import pyrmathbeams` works and `pip show pyrmathbeams` says 0.2.0.
- npm: `npm view <package> version` says 0.2.0, and a new project imports it.
- Go: `go get ricemath.com/beams@v0.2.0` and `beams.Version` is `0.2.0`.
- Java: the version is on Maven Central; the other packages: install each and read its version.

## When one registry fails after another has the version

A published version cannot be replaced. Do not move a tag and do not delete a published version.

1. Stop. Do not publish the next registry.
2. Write down which registries have 0.2.0 and which do not.
3. If the failure is outside the package (a credential, a network error), fix it and run the same step again for the same tag; a step that finds the version already there does nothing.
4. If the package itself is wrong, yank the bad version where the registry allows it (`cargo yank`, `pip` yank on PyPI, `npm deprecate`), fix the code, and release 0.2.1 in all registries, so that all packages share one version.
5. Tell the users in `CHANGELOG.md` which registry had 0.2.0 only.
