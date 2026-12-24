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

- `released`: nine libraries with five archives each (c-v0.1.2): ricemath-aero-basic, ricemath-cheb,
  ricemath-fluid-compressible, ricemath-diamond, ricemath-lindblad, ricemath-nbody, ricemath-pauli,
  ricemath-qinfo and ricemath-viewfactor. The file `sources/ricemath-aero-basic-c-v0.1.2-SHA256SUMS.txt`
  keeps the release file of the first one.
- `not released`: **ricemath-beams has no `c-v` release** (checked 2026-12-22). It has no hash and
  nothing of it is installed until a release exists.

## Prerequisites

The download uses HTTP::Tiny over https, so the install needs IO::Socket::SSL 1.42 and Net::SSLeay 1.49.
On a platform with no archive, `perl Makefile.PL` prints `OS unsupported`, ends with exit code 0 and
writes no Makefile, unless `ALIEN_RICEMATH_ARCHIVES` is set.
