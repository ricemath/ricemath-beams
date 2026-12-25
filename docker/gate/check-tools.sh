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
if [ -n "$missing" ]; then
  echo "MISSING TOOLS:$missing" >&2
  exit 1
fi
echo "all tools present"
