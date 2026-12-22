# Alien::RiceMath

Installs the prebuilt C libraries of the ten ricemath modules, so that their Perl modules find the
library without a Rust build.

- `Alien::RiceMath->dynamic_libs` returns the full paths of every installed library.
- `Alien::RiceMath->library_for($stem)` returns the path of the library with that file stem, or nothing.

The install step finds the platform, downloads only the archives of that platform from the GitHub
release `c-v<version>` of each repository, checks each sha256 before it unpacks, and refuses a member
path that leaves the target folder. A wrong hash stops the install.

No network: put the archives in a folder and set `ALIEN_RICEMATH_ARCHIVES=<folder>`.

## Manifest

`share/manifest.tsv` lists, for each library, the release tag, the archive of each platform and its
sha256. Every hash was read from the file `SHA256SUMS.txt` of the release.

- `released`: ricemath-aero-basic (c-v0.1.2).
- `not released`: **ricemath-beams has no `c-v` release** (checked 2026-12-22). It has no hash and
  nothing of it is installed until a release exists.
- `pending input`: the other eight repositories. Their `SHA256SUMS.txt` is not read yet, so they have
  no hash. Nothing of them is installed until the manifest holds the hashes.
