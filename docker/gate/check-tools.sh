#!/bin/sh
# Print one version line for each tool a library gate needs; exit 1 and name every missing tool.
missing=""
check() {
  tool="$1"
  shift
  if command -v "$tool" >/dev/null 2>&1; then
    v=$("$tool" "$@" 2>&1 | head -n 1) || true
    printf '%s: %s\n' "$tool" "$v"
  else
    missing="$missing $tool"
  fi
}
for t in git curl unzip make file python3 gcc g++ gfortran clang clang-tidy cppcheck mvn perl cpanm xmllint; do
  check "$t" --version
done
check javac -version
check dotnet --version
check R --version
check octave --version
check mkoctfile --version
check cobc --version
check gprbuild --version
check gnatprove --version
check gnatformat --version
check alr --version
check fpm --version
check cargo --version
check rustfmt --version
check cargo-clippy --version
check go version
check gofumpt --version
check goimports -h
check staticcheck -version
check golangci-lint --version
check node --version
check eslint --version
check prettier --version
check tsc --version
check ruff --version
check maturin --version
check perlcritic --version
check perltidy --version
check mh_lint --version
check mh_style --version
check kotlinc -version
check swift --version
check php --version
check wine --version
check qemu-aarch64 --version
check aarch64-linux-gnu-gcc --version
check x86_64-w64-mingw32-gcc --version
if ! php -r 'exit(extension_loaded("ffi") && version_compare(PHP_VERSION, "8.2.0", ">=") ? 0 : 1);' >/dev/null 2>&1; then
  missing="$missing php-ffi"
fi
# R must load testthat (the R step of the gates).
if command -v Rscript >/dev/null 2>&1; then
  Rscript -e 'library(testthat)' >/dev/null 2>&1 || missing="$missing testthat"
else
  missing="$missing testthat"
fi
# A venv made with --system-site-packages from python3 must run pytest (the Python step of the gates).
if command -v python3 >/dev/null 2>&1; then
  tmp=$(mktemp -d 2>/dev/null) || tmp=""
  if [ -z "$tmp" ] || ! { python3 -m venv --system-site-packages "$tmp/env" >/dev/null 2>&1 \
      && "$tmp/env/bin/python" -m pytest --version >/dev/null 2>&1; }; then
    missing="$missing pytest"
  fi
  [ -n "$tmp" ] && rm -rf "$tmp"
else
  missing="$missing pytest"
fi
# Rust: rustc and RUSTUP_TOOLCHAIN must both have the version named in versions.env.
ENV_FILE="${VERSIONS_ENV:-/opt/versions.env}"
rust_want=""
if [ -r "$ENV_FILE" ]; then
  rust_want=$(sed -n 's/^RUST_VERSION=//p' "$ENV_FILE")
fi
rust_have=""
if command -v rustc >/dev/null 2>&1; then
  set -- $(rustc --version 2>/dev/null)
  rust_have="$2"
fi
if [ -z "$rust_want" ] || [ "$rust_have" != "$rust_want" ] || [ "${RUSTUP_TOOLCHAIN:-}" != "$rust_want" ]; then
  missing="$missing rust-version"
fi
# The cross target of the Rust steps.
if ! { command -v rustup >/dev/null 2>&1 && rustup target list --installed 2>/dev/null | grep -qx thumbv7em-none-eabihf; }; then
  missing="$missing thumbv7em-none-eabihf"
fi
if [ -n "$missing" ]; then
  echo "MISSING TOOLS:$missing" >&2
  exit 1
fi
echo "all tools present"
