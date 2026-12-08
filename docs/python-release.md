# Releasing the Python package pyrmathbeams

The workflow `.github/workflows/wheels.yml` builds the wheels and publishes them to PyPI when a tag
`py-v<version>` is pushed. It uses PyPI trusted publishing: no token and no secret is stored in the
repository.

The Python version follows the crate version: `version` in `python/pyproject.toml` is the same as
`version` in the root `Cargo.toml`. The first PyPI release is 0.1.1, the same as the crate, and its
tag is `py-v0.1.1`. The gate fails when the two versions differ (`tools/check_versions.py`).

## Release steps

1. Bump `version` in `python/pyproject.toml` to the new version (for example `0.1.1`).
2. Merge the change to the main branch.
3. Push the tag `py-v<version>` on the main branch (for example `py-v0.1.1`).
4. The workflow builds the wheels on each platform, checks that the version of `python/pyproject.toml`
   equals the tag, and publishes the wheels to PyPI.

The gate check `tools/check_wheels_publish.py` fails when a workflow file names either of the two
macOS runner labels that GitHub retired (the labels of macOS 13 and macOS 14). The wheels use
`macos-15-intel` and `macos-15`.

The tag `v*` belongs to the Rust crates and does not start this workflow.

## Trusted publisher (set up once, before the first tag)

On PyPI, add a trusted publisher to the project `pyrmathbeams` with these fields:

| Field       | Value           |
|-------------|-----------------|
| PyPI project | `pyrmathbeams` |
| Owner        | `ricemath`     |
| Repository   | `ricemath-beams` |
| Workflow     | `wheels.yml`   |
| Environment  | `pypi`         |
