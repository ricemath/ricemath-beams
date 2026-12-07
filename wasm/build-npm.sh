#!/usr/bin/env bash
# Builds the files of the npm package @ricemath/beams into wasm/js/: the
# wasm32-unknown-unknown module as beams.wasm, and the licence files.
# These copies are git-ignored. Usage: wasm/build-npm.sh [extra cargo arguments]
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --locked --release --target wasm32-unknown-unknown --manifest-path wasm/Cargo.toml "$@"
cp target/wasm32-unknown-unknown/release/ricemath_beams_wasm.wasm wasm/js/beams.wasm
cp LICENSE-MIT LICENSE-APACHE NOTICE wasm/js/
echo "wasm/build-npm.sh: wrote wasm/js/beams.wasm, LICENSE-MIT, LICENSE-APACHE, NOTICE"
