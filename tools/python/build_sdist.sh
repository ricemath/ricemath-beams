#!/usr/bin/env bash
# Build the Python source package (sdist) with maturin.
#
# maturin takes LICENSE-MIT, LICENSE-APACHE and NOTICE from the root crate and stops when python/
# holds copies of them ("File .../LICENSE-MIT was already added"). So the copies in python/ are
# moved out before maturin runs and put back on EXIT, also after a failure.
#
# Usage: tools/python/build_sdist.sh OUT_FOLDER     (MATURIN overrides the maturin command)
set -euo pipefail

if [ "$#" -ne 1 ] || [ -z "$1" ]; then
  echo "usage: tools/python/build_sdist.sh OUT_FOLDER" >&2
  exit 2
fi

root="$(cd "$(dirname "$0")/../.." && pwd)"
mkdir -p "$1"
out="$(cd "$1" && pwd)"
licences=(LICENSE-MIT LICENSE-APACHE NOTICE)
hold="$(mktemp -d)"

restore() {
  for f in "${licences[@]}"; do
    if [ -e "$hold/$f" ]; then
      mv -f "$hold/$f" "$root/python/$f"
    fi
  done
  rm -rf "$hold"
}
trap restore EXIT

for f in "${licences[@]}"; do
  if [ -e "$root/python/$f" ]; then
    mv -f "$root/python/$f" "$hold/$f"
  fi
done

cd "$root/python"
${MATURIN:-maturin} sdist --out "$out"
