# Platforms

## Release CI: how to run

The workflow `.github/workflows/release-ci.yml` (name `release-ci`) runs only on a pushed tag `v*` or on a start by hand. Start it by hand with `gh workflow run release-ci.yml --ref <branch>` or from the Actions page.

Job `gate` runs on `ubuntu-latest`. It checks out the repository, installs the stable Rust toolchain with clippy and rustfmt and the targets `thumbv7em-none-eabihf` and `wasm32-unknown-unknown`, installs Node.js 22, runs `cargo fetch --locked`, and runs `tools/gate.sh`. The job passes when the last line of that run is `GATE GREEN`.

Job `native` runs on three runners, and one failure does not stop the others. The runners are `macos-latest` (Apple arm64), `windows-latest` (x86_64 MSVC) and `ubuntu-24.04-arm` (Linux aarch64). Each runner runs `cargo fetch --locked` and `cargo test --release --locked --workspace`. When `capi/tests/smoke.c` is in the tree, the job builds package `ricemath-beams-capi` and runs that C smoke test. Linux and macOS compile it with `cc -std=c99 -Wall -Wextra -Werror -pedantic`. Linux also links `-ldl` and `-lpthread`. Windows uses the MSVC compiler `cl` and the system libraries from the `native-static-libs:` line.

Job `emulated` runs on `ubuntu-latest`. It installs cross-rs and runs the tests under QEMU for `s390x-unknown-linux-gnu` (big-endian) and `riscv64gc-unknown-linux-gnu`. One target does not stop the other. The command is `cross test --release --locked --target` for each target.

The workflow does not publish the crate.

Runner minutes of macOS, Windows and arm runners count against the account in a private repository.

The result table of each run is added to this page by hand after the run.
