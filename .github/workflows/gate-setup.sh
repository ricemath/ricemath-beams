#!/usr/bin/env bash
# Install the gate prerequisites before running the offline gate.
set -euo pipefail
cd "$(dirname "$0")/../.."
sudo apt-get update
sudo apt-get install -y gnucobol build-essential qemu-user gcc-aarch64-linux-gnu clang-tidy cppcheck gcc-mingw-w64-x86-64 libffi-platypus-perl octave-dev libperl-critic-perl libtest2-suite-perl octave r-base r-cran-testthat cpanminus wine wine64 gfortran php-cli
FPM_VERSION=0.12.0
mkdir -p "$HOME/.local/bin"
curl -fsSL -o "$HOME/.local/bin/fpm" "https://github.com/fortran-lang/fpm/releases/download/v${FPM_VERSION}/fpm-${FPM_VERSION}-linux-x86_64-gcc-12"
chmod +x "$HOME/.local/bin/fpm"
KOTLIN_VERSION=2.5.0
KOTLIN_SHA256=eed3e0c994d7588d27f74e80c5623a97118006d78ed2c5bb756af97903815a27
curl -fsSL -o /tmp/kotlinc.zip "https://github.com/JetBrains/kotlin/releases/download/v${KOTLIN_VERSION}/kotlin-compiler-${KOTLIN_VERSION}.zip"
echo "${KOTLIN_SHA256}  /tmp/kotlinc.zip" | sha256sum -c -
unzip -q -o /tmp/kotlinc.zip -d "$HOME/.local"
ln -sf "$HOME/.local/kotlinc/bin/kotlinc" "$HOME/.local/bin/kotlinc"
rustup target add thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu aarch64-unknown-linux-gnu
sudo npm install --global typescript@5.9.3
python3 -m pip install --user --break-system-packages ruff==0.17.6 pytest==9.2.0 miss_hit==0.9.44 maturin==1.16.0
sudo cpanm --notest Perl::Tidy@20260826
go install mvdan.cc/gofumpt@v0.8.0
go install golang.org/x/tools/cmd/goimports@v0.31.0
go install honnef.co/go/tools/cmd/staticcheck@v0.8.2
go install github.com/golangci/golangci-lint/v2/cmd/golangci-lint@v2.15.0
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
npm install --prefix "$JS_TOOLS" --no-audit --no-fund --package-lock=false \
  @types/node@22.20.7 eslint@9.39.5 prettier@3.10.1 typescript-eslint@8.74.0 typescript@5.9.3
for lock in $(git ls-files '*Cargo.lock'); do
  folder=$(dirname "$lock")
  cargo fetch --locked --manifest-path "$folder/Cargo.toml"
done
