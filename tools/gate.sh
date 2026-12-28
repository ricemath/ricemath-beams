#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
export PATH="$JS_TOOLS/node_modules/.bin:$HOME/.local/bin:$HOME/.cargo/bin:$HOME/.local/go/bin:$HOME/go/bin:$HOME/perl5/bin:$PATH:$HOME/.local/rlang/bin"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
cd "$(dirname "$0")/.."
export CARGO_NET_OFFLINE=true
J="-j 2"

step() { printf '\n== %s\n' "$*"; }

fail() { printf 'gate: ERROR: %s\n' "$*" >&2; exit 1; }
require_tool() { command -v "$1" >/dev/null 2>&1 || fail "required tool $1 is not installed"; }
require_target() {
  local installed
  installed=$(rustup target list --installed) || fail "cannot list installed Rust targets"
  case $'\n'"$installed"$'\n' in
    *$'\n'"$1"$'\n'*) ;;
    *) fail "required Rust target $1 is not installed (rustup target add $1)" ;;
  esac
}

for tool in R Rscript c++ cargo cc cobc clang-tidy cppcheck fpm g++ gcc gfortran go gofumpt goimports golangci-lint mh_lint mh_metric mh_style mkoctfile node octave perl perlcritic perltidy podchecker prove python3 qemu-aarch64 aarch64-linux-gnu-gcc ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc; do
  require_tool "$tool"
done
for target in thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu aarch64-unknown-linux-gnu; do
  require_target "$target"
done
perl -MFFI::Platypus -e1 2>/dev/null || fail "required Perl module FFI::Platypus is missing"
perl -MTest2::V0 -e1 2>/dev/null || fail "required Perl module Test2::V0 is missing"
Rscript -e 'library(testthat)' >/dev/null 2>&1 || fail "required R package testthat is missing"
python3 -c 'import pytest' 2>/dev/null || fail "required Python module pytest is missing"
for tool in eslint prettier; do require_tool "$tool"; done
for package in @types/node typescript-eslint; do
  [ -d "$JS_TOOLS/node_modules/$package" ] || fail "required JavaScript package $package is not installed"
done
cargo fmt --version >/dev/null 2>&1 || fail "required Rust component rustfmt is not installed"
cargo clippy --version >/dev/null 2>&1 || fail "required Rust component clippy is not installed"
bash java/run-tests.sh --check-tools
command -v dotnet >/dev/null 2>&1 || fail "required tool dotnet is not installed"

step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs .github/workflows/platform-tests.test.mjs

step "workflow actions are pinned by full commit hash"
node .github/workflows/gate-prerequisites.mjs --check-workflows


step "shared number crate: vendor/generated/num-core matches its SNAPSHOT"
python3 -I tools/check_core_snapshot.py --self-test
python3 -I tools/check_core_snapshot.py

step "action pins: no workflow names the missing pypa/gh-action-pypi-publish commit; every uses pin is a full hash"
python3 -I tools/check_action_pins.py --self-test
python3 -I tools/check_action_pins.py

step "wheels.yml: py-v* trigger, publish job with trusted publishing, pinned actions, no retired macOS runner"
python3 -I tools/check_wheels_publish.py --self-test
python3 -I tools/check_wheels_publish.py .github/workflows/wheels.yml

step "npm.yml: tag npm-v* publishes in environment npm, a manual run is a dry run, pinned actions"
python3 -I tools/check_npm_workflow.py --self-test
python3 -I tools/check_npm_workflow.py .github/workflows/npm.yml

step "version: python/pyproject.toml equals the root Cargo.toml"
python3 -I tools/check_versions.py
python3 -I tools/check_versions.py --self-test

step "user pages: plain words, Languages line, footer"
python3 -I tools/check_pages.py --self-test
python3 -I tools/check_pages.py

step "bibliography: every public function shows its sources and its method (standard-library check)"
python3 -I tests/bibliography/test_check.py
python3 -I tools/bibliography.py --check

step "third-party notices: NOTICE carries the licence texts of the compiled crates"
python3 -I tools/third_party_notices.py --check

step "npm package and C archive carry the same NOTICE as the root"
python3 -I - <<'PY_NOTICE'
from pathlib import Path

checks = {
    "wasm/build-npm.sh": "NOTICE",
    "wasm/js/package.json": '"NOTICE"',
    ".github/workflows/c-release.yml": 'cp LICENSE-MIT LICENSE-APACHE NOTICE "$package/"',
}
for name, needle in checks.items():
    if needle not in Path(name).read_text(encoding="utf-8"):
        raise SystemExit("gate: ERROR: " + name + " does not carry NOTICE")
PY_NOTICE

step "uncertainty documentation: plain-first criteria and complete function coverage"
node --test tests/uncertainty_docs.mjs

step "release files: CITATION.cff and .zenodo.json"
python3 -I - <<'PY_RELEASE'
import json
import re
from pathlib import Path


def require(condition, message):
    if not condition:
        raise SystemExit("gate: ERROR: release files: " + message)


# Check the seed's scalar CFF fields without a YAML dependency. Examine every
# occurrence, including owner identifiers nested under authors.
citation = Path("CITATION.cff").read_text(encoding="utf-8")
fields = {}
for line in citation.splitlines():
    match = re.fullmatch(r"\s*(?:-\s+)?([\w-]+):\s*(.*?)\s*", line)
    if not match:
        continue
    key, value = match.groups()
    if key in {"orcid", "doi", "date-released"}:
        require(value == '""', "CITATION.cff " + key + " must be blank")
    if line == line.lstrip():
        require(key not in fields, "CITATION.cff duplicate " + key)
        fields[key] = value

require(fields.get("cff-version") == "1.2.0", "CITATION.cff cff-version must be 1.2.0")
require(fields.get("license") == '"MIT OR Apache-2.0"', "CITATION.cff license must be MIT OR Apache-2.0")
title = fields.get("title", "")
if title.startswith('"'):
    title = json.loads(title)
elif title.startswith("'") and title.endswith("'"):
    title = title[1:-1].replace("''", "'")
require(bool(title.strip()), "CITATION.cff title is required")
zenodo = json.loads(Path(".zenodo.json").read_text(encoding="utf-8"))
require(isinstance(zenodo, dict), ".zenodo.json must be an object")
require(zenodo.get("title") == title, "titles must match")
require(zenodo.get("license") == "MIT OR Apache-2.0", ".zenodo.json license must be MIT OR Apache-2.0")
for key in ("doi", "publication_date"):
    require(zenodo.get(key) == "", ".zenodo.json " + key + " must be empty")
creators = zenodo.get("creators")
require(isinstance(creators, list) and bool(creators), ".zenodo.json creators must be a nonempty list")
for creator in creators:
    require(isinstance(creator, dict) and creator.get("orcid") == "", ".zenodo.json creator orcid must be empty")
PY_RELEASE

step "crates.io package: file list and size"
python3 -I - <<'PY_PACKAGE'
import os
import subprocess
import tarfile
import tempfile
from pathlib import Path

# Extra paths of the Cargo.toml include list that tests read; a name ending in "/" is a folder.
# Empty: the tests of the crate's functions read only files under src/ and tests/.
EXTRA = ()
ROOT_FILES = {
    "Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json", "README.md", "LICENSE-MIT",
    "LICENSE-APACHE", "NOTICE", "PROVENANCE.md", "CHANGELOG.md", "CITATION.cff",
}
REQUIRED = ("Cargo.toml", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs")
LIMIT = 5000000


def fail(message):
    raise SystemExit("gate: ERROR: crates.io package: " + message)


def allowed(path):
    if path in ROOT_FILES or path.startswith(("src/", "tests/", "examples/", "benches/")):
        return True
    return any(path == extra or (extra.endswith("/") and path.startswith(extra)) for extra in EXTRA)


try:
    result = subprocess.run(["cargo", "package", "--list", "--allow-dirty", "--offline"],
                            capture_output=True, text=True, check=False)
except OSError as error:
    fail("cannot run cargo package --list: " + str(error))
if result.returncode != 0:
    fail("cargo package --list failed with exit status " + str(result.returncode) + ": "
         + result.stderr.strip())
paths = [line.strip() for line in result.stdout.splitlines() if line.strip()]
for path in paths:
    if not allowed(path):
        fail("path not allowed in the package: " + path + " (Cargo.toml include list)")
for path in REQUIRED:
    if path not in paths:
        fail("required path missing from the package: " + path)
handle, archive = tempfile.mkstemp(suffix=".tar.gz")
os.close(handle)
try:
    with tarfile.open(archive, "w:gz") as tar:
        for path in paths:
            if Path(path).is_file():
                tar.add(path)
    size = os.path.getsize(archive)
finally:
    os.remove(archive)
if size > LIMIT:
    fail("archive is " + str(size) + " bytes, more than " + str(LIMIT))
print("crates.io package: " + str(len(paths)) + " files, archive " + str(size) + " bytes")
PY_PACKAGE

step "crates.io package: tests run from the unpacked package with no python3, node or git"
python3 -I - "$PWD" <<'PY_UNPACKED'
import glob
import os
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile

root = sys.argv[1]
def fail(message):
    raise SystemExit("gate: ERROR: unpacked package: " + message)

for old in glob.glob(os.path.join(root, "target", "package", "ricemath-beams-*.crate")):
    os.remove(old)
run = subprocess.run(["cargo", "package", "--no-verify", "--allow-dirty", "--offline"], cwd=root,
                     capture_output=True, text=True, check=False)
if run.returncode != 0:
    # Until ricemath-core 0.1.3 is on crates.io, cargo cannot resolve the packed manifest offline
    # (the path patch is not part of a package). Remove this branch when it is published.
    if ("failed to select a version for the requirement `ricemath-core" in run.stderr
            or "no matching package named `ricemath-core` found" in run.stderr):
        print("gate: unpacked package test SKIPPED: ricemath-core 0.1.3 is not on crates.io yet")
        raise SystemExit(0)
    fail("cargo package failed: " + run.stdout + run.stderr)
crates = glob.glob(os.path.join(root, "target", "package", "ricemath-beams-*.crate"))
if len(crates) != 1:
    fail("expected exactly one .crate file, found " + str(len(crates)))
work = tempfile.mkdtemp(prefix="gate-unpacked-")
try:
    with tarfile.open(crates[0], "r:gz") as tar:
        tar.extractall(work)
    dirs = glob.glob(os.path.join(work, "ricemath-beams-*"))
    if len(dirs) != 1:
        fail("the .crate file does not hold one folder")
    bindir = os.path.join(work, "bin")
    os.mkdir(bindir)
    for name in ("cargo", "rustc", "cc", "gcc", "ld", "as", "ar"):
        found = shutil.which(name)
        if found:
            os.symlink(found, os.path.join(bindir, name))
    for name in ("python3", "node", "git"):
        path = os.path.join(bindir, name)
        with open(path, "w") as handle:
            handle.write("#!/bin/sh\necho 'gate: " + name + " is not available in the package test' >&2\nexit 127\n")
        os.chmod(path, 0o755)
    env = dict(os.environ)
    env["PATH"] = bindir
    # Tests embed CARGO_MANIFEST_DIR, so their binaries must not outlive this extraction.
    env["CARGO_TARGET_DIR"] = os.path.join(work, "target")
    result = subprocess.run(["cargo", "test", "--offline", "-j", "2"], cwd=dirs[0], env=env,
                            capture_output=True, text=True, check=False)
    if result.returncode != 0:
        print(result.stdout)
        print(result.stderr)
        fail("cargo test failed in the unpacked package, exit status " + str(result.returncode))
    total = sum(int(n) for n in re.findall(r"test result: ok\. (\d+) passed", result.stdout))
    print("unpacked package: " + str(total) + " tests passed")
    if total == 0:
        fail("no test ran")
finally:
    shutil.rmtree(work, ignore_errors=True)
PY_UNPACKED

step "crates.io package: every bench, test and example of Cargo.toml is packed"
python3 -I tools/check_package_files.py --self-test
python3 -I tools/check_package_files.py

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "each public function has a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings


step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test

step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=""
if [ -d capi ]; then C_FILES=$(find capi -name '*.c' | sort); fi
if [ -z "$C_FILES" ]; then echo "SKIPPED: no C files"
else
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do
    echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -
    echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -
  done
  if [ -f capi/tests/smoke.c ]; then
    gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan
    target/release/lint-asan > /dev/null
  fi
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
  cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
fi

step "JavaScript lint v1"
JS_FILES=""
for directory in wasm js tools; do
  if [ -d "$directory" ]; then
    JS_FILES+="$(find "$directory" \( -name '*.js' -o -name '*.mjs' \) | sort)"$'\n'
  fi
done
if [ -z "${JS_FILES//[[:space:]]/}" ]; then echo "SKIPPED: no JavaScript files"
else
  for f in $JS_FILES; do node --check "$f"; done
fi
if [ -d wasm/js ] && [ -n "$(find wasm/js -name '*.js')" ]; then
  tsc -p tools/lint/tsconfig.lint.json
fi

step "Python: package name prefix is pyrmath"
a='py''rm'; b='PY''RM'
if git grep -n -I -P "${a}(?!ath)|${b}(?!ATH)" -- . ':!.git-msg' ':!docs/planning/'; then fail "old Python name prefix: rename to pyrmath"; fi

step "Python lint v1"
ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort)

step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "every public function has Usage, Examples, See also (and Errors) rustdoc sections"
python3 -I tools/lint/check_fn_docs.py

step "cargo test"
cargo test --offline --locked $J --workspace

step "SIMD: AVX2 dispatch and forced scalar return equal lane bits"
cargo clippy --offline --locked $J --all-targets --features simd -- -D warnings
cargo test --offline --locked $J --features simd
RICEMATH_BEAMS_FORCE_SCALAR=1 cargo test --offline --locked $J --features simd --test batch
cargo test --offline --locked $J --no-default-features --features simd

step "SIMD: ARM64 NEON lint and batch lane bits under QEMU"
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc
# Use the cross compiler's loader directory as the emulator's library root.
AARCH64_LOADER=$(aarch64-linux-gnu-gcc -print-file-name=ld-linux-aarch64.so.1)
AARCH64_ROOT=$(dirname "$(dirname "$AARCH64_LOADER")")
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER="qemu-aarch64 -L $AARCH64_ROOT"
cargo clippy --offline --locked $J --target aarch64-unknown-linux-gnu --all-targets --features simd -- -D warnings
cargo clippy --offline --locked $J --target aarch64-unknown-linux-gnu --all-targets --no-default-features --features simd -- -D warnings
cargo test --offline --locked $J --target aarch64-unknown-linux-gnu --features simd --test batch
cargo test --offline --locked $J --target aarch64-unknown-linux-gnu --no-default-features --features simd --test batch
RICEMATH_BEAMS_FORCE_SCALAR=1 cargo test --offline --locked $J --target aarch64-unknown-linux-gnu --features simd --test batch

step "validation report matches docs/validation-report.json"
cargo run --offline --locked $J --example validation_report -- target/validation-report.json
cmp docs/validation-report.json target/validation-report.json

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf

step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-beams-capi

step "Java Maven metadata: Central fields and Cargo version, no dependencies"
python3 -I - <<'PY_JAVA_POM'
from pathlib import Path
import tomllib
import xml.etree.ElementTree as ET

pom = ET.parse('java/pom.xml').getroot()
ns = {'m': 'http://maven.apache.org/POM/4.0.0'}
def value(path):
    return (pom.findtext('/'.join('m:' + part for part in path.split('/')), namespaces=ns) or '').strip()
assert value('groupId') == 'com.ricemath'
assert value('artifactId') == 'ricemath-beams'
assert value('version') == tomllib.loads(Path('Cargo.toml').read_text())['package']['version']
assert value('url') == 'https://ricemath.com'
for field in ('modelVersion', 'name', 'description', 'developers/developer/name', 'developers/developer/url',
              'scm/connection', 'scm/developerConnection', 'scm/url'):
    assert value(field), f'Missing Maven Central field: {field}'
licenses = pom.findall('m:licenses/m:license', ns)
assert {entry.findtext('m:name', namespaces=ns) for entry in licenses} == {'MIT', 'Apache-2.0'}
assert all(entry.findtext('m:url', namespaces=ns) for entry in licenses)
assert not pom.findall('.//m:dependency', ns), 'Java package must use no dependency'
plugins = {entry.findtext('m:artifactId', namespaces=ns): entry for entry in pom.findall('m:build/m:plugins/m:plugin', ns)}
for plugin, goal in (('maven-source-plugin', 'jar-no-fork'), ('maven-javadoc-plugin', 'jar')):
    assert plugins[plugin].findtext('m:version', namespaces=ns)
    assert goal in [node.text for node in plugins[plugin].findall('.//m:goal', ns)]
assert value('properties/maven.compiler.release') == '22'
print('Java Maven metadata: required fields, source and javadoc jars, version ' + value('version') + ' agree')
PY_JAVA_POM

step "Java: strict Java 22 compilation, documentation, header coverage, replay, errors, loader and four threads"
bash java/run-tests.sh
mkdir -p target/capi

step "Kotlin: tool check, Java sources, strict compilation, header coverage, replay, errors, page and its example"
command -v kotlinc >/dev/null 2>&1 || { echo "ERROR: required tool kotlinc is not installed"; exit 1; }
kotlin_lib="$(dirname "$(readlink -f "$(command -v kotlinc)")")/../lib"
[ -f "$kotlin_lib/kotlin-stdlib.jar" ] || fail "kotlin-stdlib.jar is not in $kotlin_lib"
kotlin_stdlib="$kotlin_lib/kotlin-stdlib.jar"
mkdir -p target/kotlin/java target/kotlin/classes target/kotlin/classes-test target/kotlin/example
javac -J-XX:ActiveProcessorCount=2 --release 22 -d target/kotlin/java java/src/main/java/com/ricemath/beams/*.java
kotlinc -Werror -jvm-target 22 -cp target/kotlin/java -d target/kotlin/classes kotlin/src/main/kotlin/com/ricemath/beams/kotlin/*.kt
kotlinc -Werror -jvm-target 22 -cp target/kotlin/java:target/kotlin/classes -d target/kotlin/classes-test kotlin/src/test/kotlin/*.kt
kotlin_run() {
  java -XX:ActiveProcessorCount=2 --enable-native-access=ALL-UNNAMED "-Dricemath.beams.lib=$PWD/target/release/libricemath_beams_capi.so" \
    -cp "target/kotlin/classes-test:target/kotlin/classes:target/kotlin/java:$kotlin_stdlib" "$@"
}
kotlin_run TestMainKt coverage
kotlin_run TestMainKt replay target/java/fixture_results.tsv
kotlin_run TestMainKt errors
kotlin_run TestMainKt page
awk '/^```kotlin$/ {block=1; next} block && /^```$/ {exit} block {print}' kotlin/README.md > target/kotlin/example/Example.kt
awk '/^```text$/ {block=1; next} block && /^```$/ {exit} block {print}' kotlin/README.md > target/kotlin/example/expected.txt
[ -s target/kotlin/example/Example.kt ] && [ -s target/kotlin/example/expected.txt ] || fail "the Kotlin page has no example or no output"
kotlinc -Werror -jvm-target 22 -cp target/kotlin/java:target/kotlin/classes -d target/kotlin/example/classes target/kotlin/example/Example.kt
java -XX:ActiveProcessorCount=2 --enable-native-access=ALL-UNNAMED "-Dricemath.beams.lib=$PWD/target/release/libricemath_beams_capi.so" \
  -cp "target/kotlin/example/classes:target/kotlin/classes:target/kotlin/java:$kotlin_stdlib" ExampleKt > target/kotlin/example/output.txt
diff -u target/kotlin/example/expected.txt target/kotlin/example/output.txt
printf 'Kotlin page: complete example output agrees\n'

step "PHP: tool check, declarations, syntax, header coverage, replay, errors, loader, page and its example"
command -v php >/dev/null 2>&1 || { echo "ERROR: required tool php is not installed"; exit 1; }
php -r 'exit(PHP_VERSION_ID >= 80200 ? 0 : 1);' || fail "PHP 8.2 or later is required"
php -r 'exit(extension_loaded("ffi") ? 0 : 1);' || fail "the PHP extension ffi is not loaded"
php_check=$(grep -m1 '^command -v php ' tools/gate.sh)
php_missing=$(env PATH=/nonexistent /bin/bash -c "$php_check" 2>&1 || true)
case "$php_missing" in *"required tool php"*) ;; *) fail "a PATH without php must stop with an error that names php" ;; esac
python3 -I tools/gen_php.py --check
for f in php/src/*.php php/tests/*.php; do php -l "$f" >/dev/null; done
mkdir -p target/php/example
php_run() {
  RICEMATH_BEAMS_LIB="$PWD/target/release/libricemath_beams_capi.so" php -d ffi.enable=1 "$@"
}
php_run php/tests/coverage.php
php_run php/tests/replay.php target/java/fixture_results.tsv
php_run php/tests/errors.php
php_run php/tests/loader.php
php_run php/tests/page.php
awk '/^```php$/ {block=1; next} block && /^```$/ {exit} block {print}' php/README.md > target/php/example/example.php
awk '/^```text$/ {block=1; next} block && /^```$/ {exit} block {print}' php/README.md > target/php/example/expected.txt
[ -s target/php/example/example.php ] && [ -s target/php/example/expected.txt ] || fail "the PHP page has no example or no output"
php_run target/php/example/example.php > target/php/example/output.txt
diff -u target/php/example/expected.txt target/php/example/output.txt
printf 'PHP page: complete example output agrees\n'

step "Swift: tool check, strict package tests, header coverage, replay, errors, four threads, page and its example"
command -v swift >/dev/null 2>&1 || { echo "ERROR: required tool swift is not installed"; exit 1; }
swift_check=$(grep -m1 '^command -v swift ' tools/gate.sh)
swift_missing=$(env PATH=/nonexistent /bin/bash -c "$swift_check" 2>&1 || true)
case "$swift_missing" in *"required tool swift"*) ;; *) fail "a PATH without swift must stop with an error that names swift" ;; esac
mkdir -p target/swift/example
swift_flags=(-Xswiftc -warnings-as-errors -Xlinker -L -Xlinker "$PWD/target/release" -Xlinker -rpath -Xlinker "$PWD/target/release")
swift test --package-path swift --scratch-path "$PWD/target/swift" "${swift_flags[@]}" > target/swift/test.log 2>&1 || { cat target/swift/test.log; fail "the Swift tests failed"; }
grep -E '^Swift (header coverage|replay):' target/swift/test.log
if grep -Eqi 'skipped' target/swift/test.log; then fail "the Swift tests skipped a test"; fi
grep -Eq 'Executed [1-9][0-9]* tests?, with 0 failures' target/swift/test.log || fail "the Swift tests executed no test"
awk '/^## Complete example/ {sec=1} sec && /^```swift$/ {block=1; next} block && /^```$/ {exit} block {print}' swift/README.md > target/swift/example/example.swift
awk '/^## Complete example/ {sec=1} sec && /^```text$/ {block=1; next} block && /^```$/ {exit} block {print}' swift/README.md > target/swift/example/expected.txt
[ -s target/swift/example/example.swift ] && [ -s target/swift/example/expected.txt ] || fail "the Swift page has no example or no output"
diff -u swift/Sources/RiceMathBeamsExample/main.swift target/swift/example/example.swift
swift run --package-path swift --scratch-path "$PWD/target/swift" "${swift_flags[@]}" RiceMathBeamsExample > target/swift/example/output.txt
diff -u target/swift/example/expected.txt target/swift/example/output.txt
printf 'Swift page: complete example program and output agree\n'

step "C#: build with no package source, format check, header coverage, replay, errors, loader and four threads"
command -v dotnet >/dev/null 2>&1 || fail "required tool dotnet is not installed"
mkdir -p target/csharp
dotnet build csharp/tests/RiceMath.Beams.Tests.csproj -c Release --nologo -v q -warnaserror
dotnet format csharp/tests/RiceMath.Beams.Tests.csproj --verify-no-changes --no-restore
dotnet format csharp/src/RiceMath.Beams.csproj --verify-no-changes --no-restore
cargo run --offline --locked -j 2 --quiet -p ricemath-beams-wasm --example fixture_results > target/csharp/fixture_results.tsv
RICEMATH_BEAMS_LIB="$PWD/target/release/libricemath_beams_capi.so" \
  dotnet target/csharp/bin/RiceMath.Beams.Tests/Release/RiceMath.Beams.Tests.dll \
  target/csharp/fixture_results.tsv capi/include/ricemath_beams.h csharp/README.md tests/data/uncertain_reference.tsv

step "C#: pack the NuGet package for this platform, check its metadata and version, replay from the package"
version=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)
case "$(uname -s)-$(uname -m)" in
  Linux-x86_64) rid=linux-x64; libfile=libricemath_beams_capi.so ;;
  Linux-aarch64) rid=linux-arm64; libfile=libricemath_beams_capi.so ;;
  Darwin-x86_64) rid=osx-x64; libfile=libricemath_beams_capi.dylib ;;
  Darwin-arm64) rid=osx-arm64; libfile=libricemath_beams_capi.dylib ;;
  *) fail "no NuGet runtime id for this platform" ;;
esac
rm -rf target/nuget target/nuget-native target/csharp/packages
mkdir -p "target/nuget-native/runtimes/$rid/native"
cp "target/release/$libfile" "target/nuget-native/runtimes/$rid/native/"
dotnet pack csharp/src/RiceMath.Beams.csproj -c Release --nologo -v q -warnaserror
python3 -I - "$version" "$rid" "$libfile" <<'PY_NUGET'
import sys
import xml.etree.ElementTree as ET
import zipfile

version, rid, libfile = sys.argv[1:4]
with zipfile.ZipFile('target/nuget/RiceMath.Beams.' + version + '.nupkg') as z:
    names = z.namelist()
    nuspec = next(n for n in names if n.endswith('.nuspec'))
    root = ET.fromstring(z.read(nuspec))
ns = {'n': root.tag.split('}')[0].strip('{')}
meta = root.find('n:metadata', ns)
def field(name):
    return meta.findtext('n:' + name, namespaces=ns)
assert field('id') == 'RiceMath.Beams'
assert field('version') == version, 'package version differs from Cargo.toml'
assert field('license') == 'MIT OR Apache-2.0'
assert field('readme') == 'README.md' and 'README.md' in names
assert field('projectUrl').rstrip('/') == 'https://ricemath.com'
assert meta.find('n:repository', ns).get('url') == 'https://github.com/ricemath/ricemath-beams'
assert meta.find('n:dependencies/n:group/n:dependency', ns) is None, 'package has a dependency'
assert 'runtimes/' + rid + '/native/' + libfile in names
print('NuGet package: metadata, readme, library and version ' + version + ' agree with Cargo.toml')
PY_NUGET
dotnet build csharp/package-test/RiceMath.Beams.PackageTests.csproj -c Release --nologo -v q -warnaserror -p:BeamsVersion="$version"
env -u RICEMATH_BEAMS_LIB dotnet target/csharp/bin/RiceMath.Beams.PackageTests/Release/RiceMath.Beams.PackageTests.dll \
  target/csharp/fixture_results.tsv capi/include/ricemath_beams.h csharp/README.md tests/data/uncertain_reference.tsv

step "Visual Basic: tool check, strict build with no package source, tests over the C# assembly, page and its example"
command -v dotnet >/dev/null 2>&1 || { echo "ERROR: required tool dotnet is not installed"; exit 1; }
vb_check=$(grep -m1 '^command -v dotnet .*echo "ERROR' tools/gate.sh)
vb_missing=$(env PATH=/nonexistent /bin/bash -c "$vb_check" 2>&1 || true)
case "$vb_missing" in *"required tool dotnet"*) ;; *) fail "a PATH without dotnet must stop with an error that names dotnet" ;; esac
mkdir -p target/vb/nosrc target/vb/example
for vb_project in vb/example/Example.vbproj vb/tests/RiceMath.Beams.Vb.Tests.vbproj; do
  dotnet restore "$vb_project" -p:RestoreSources="$PWD/target/vb/nosrc" --nologo -v q
  dotnet build "$vb_project" -c Release --nologo -v q -warnaserror --no-restore
done
export RICEMATH_BEAMS_LIB="$PWD/target/release/libricemath_beams_capi.so"
dotnet target/vb/bin/RiceMath.Beams.Vb.Tests/Release/RiceMath.Beams.Vb.Tests.dll \
  target/java/fixture_results.tsv capi/include vb/README.md tests/data/uncertain_reference.tsv
awk '/^```vb$/ {block=1; next} block && /^```$/ {exit} block {print}' vb/README.md > target/vb/example/Program.vb
awk '/^```text$/ {block=1; next} block && /^```$/ {exit} block {print}' vb/README.md > target/vb/example/expected.txt
[ -s target/vb/example/Program.vb ] && [ -s target/vb/example/expected.txt ] || fail "the Visual Basic page has no example or no output"
diff -u vb/example/Program.vb target/vb/example/Program.vb
dotnet target/vb/bin/Example/Release/Example.dll > target/vb/example/output.txt
diff -u target/vb/example/expected.txt target/vb/example/output.txt
unset RICEMATH_BEAMS_LIB
if grep -rn "Visual Basic (under construction)" --include=*.md --exclude-dir=target --exclude-dir=.git . >/dev/null 2>&1; then fail "a page calls Visual Basic under construction"; fi
printf 'Visual Basic page: complete example program and output agree\n'

step "Ada: each C function with an uncertainty form has one in ada/"
python3 -I tools/check_ada_uncertain_coverage.py --selftest
python3 -I tools/check_ada_uncertain_coverage.py

step "Ada page: names the packages that need the C library, and no page says it needs no C"
python3 -I tools/check_ada_c_claims.py --selftest
python3 -I tools/check_ada_c_claims.py

step "C library: header equals exports"
python3 -I tools/test_check_c_exports.py
python3 -I tools/check_c_exports.py target/release/libricemath_beams_capi.a capi/include/ricemath_beams.h capi/include/ricemath_beams_uncertain.h

step "C library: C99 smoke test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_beams_capi.a -ldl -lpthread -lm -o target/capi/smoke
target/capi/smoke

step "C library: uncertain header, C99 test and C++11 syntax"
cc -std=c99 -D_POSIX_C_SOURCE=200809L -Wall -Wextra -Werror -pedantic -I capi/include -I capi/tests capi/tests/uncertain.c target/release/libricemath_beams_capi.a -ldl -lpthread -lm -o target/capi/uncertain
target/capi/uncertain
printf '#include "second_measured.h"\n#include "ricemath_beams_uncertain.h"\n#include "second_measured.h"\n' | c++ -std=c++11 -Wall -Wextra -Werror -fsyntax-only -I capi/include -I capi/tests -x c++ -

step "C library: header is valid C++11"
printf '#include "ricemath_beams.h"\n' | c++ -std=c++11 -Wall -Wextra -Werror -fsyntax-only -I capi/include -x c++ -

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c target/release/libricemath_beams_capi.a -ldl -lpthread -lm -o target/capi/example
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c -L target/release -lricemath_beams_capi -lm -o target/capi/example-shared
awk '/^<!-- expected output of capi\/examples\/example.c -->$/ {m=1; next} m && /^```text$/ {b=1; next} b && /^```$/ {exit} b {print}' docs/c-api.md > target/capi/example.expected
test -s target/capi/example.expected
target/capi/example > target/capi/example.out
diff -u target/capi/example.expected target/capi/example.out
LD_LIBRARY_PATH=target/release target/capi/example-shared > target/capi/example-shared.out
diff -u target/capi/example.expected target/capi/example-shared.out

step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build (f64 and f32)"
cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-beams-wasm
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_beams_wasm.wasm target/wasm/ricemath_beams_wasm.wasm
node wasm/tests/check-types.mjs target/wasm/ricemath_beams_wasm.wasm
node wasm/tests/uncertain.mjs target/wasm/ricemath_beams_wasm.wasm
cargo run --offline --locked $J --quiet -p ricemath-beams-wasm --example fixture_results > target/wasm/fixture_results.tsv
node wasm/tests/replay.mjs target/wasm/ricemath_beams_wasm.wasm < target/wasm/fixture_results.tsv
node --test wasm/tests/readme.mjs
cargo run --offline --locked $J --quiet -p ricemath-beams-wasm --example stiffness_results | node wasm/tests/stiffness.mjs target/wasm/ricemath_beams_wasm.wasm
cargo run --offline --locked $J --quiet -p ricemath-beams-wasm --example beam_check_results | node wasm/tests/beam_check.mjs target/wasm/ricemath_beams_wasm.wasm

step "WebAssembly: example of docs/wasm.md, output as in the document"
node wasm/js/example.mjs target/wasm/ricemath_beams_wasm.wasm > target/wasm/example.actual
awk '/^<!-- expected output of wasm\/js\/example.mjs -->$/ {m=1; next} m && /^```text$/ {b=1; next} b && /^```$/ {exit} b {print}' docs/wasm.md > target/wasm/example.expected
test -s target/wasm/example.expected
diff -u target/wasm/example.expected target/wasm/example.actual

export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath
export RICEMATH_REPO_TESTS=1

step "Go: build, vet, standard library only (go/)"
test ! -e go/go.sum
! grep -q '^require' go/go.mod
(cd go && go build ./... && go vet -tags ricemath_capi ./...)
for f in go/testdata/fixtures/*; do
  cmp -s "$f" "tests/fixtures/$(basename "$f")" || fail "go fixture copy differs: $f and tests/fixtures/$(basename "$f")"
done

step "Go: gofumpt -l and goimports -l print nothing"
for tool in gofumpt goimports; do
  out=$("$tool" -l go)
  if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
done

step "Go: staticcheck and golangci-lint"
(cd go && staticcheck -tags ricemath_capi ./...)
(cd go && golangci-lint run --build-tags ricemath_capi ./...)

step "Go: tests with the race detector, benchmarks once"
(cd go && CGO_ENABLED=1 go test -tags ricemath_capi -race -count=1 ./... && CGO_ENABLED=1 go test -tags ricemath_capi -run '^$' -bench . -benchtime 1x ./...)

step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  (cd go && CGO_ENABLED=0 GOOS=${pair%/*} GOARCH=${pair#*/} go build ./...)
done
(cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)

step "Go: the module alone (a copy of go/ outside the repository)"
tmp=$(mktemp -d)
git archive --format=tar --output="$tmp/go.tar" HEAD go
tar -xf "$tmp/go.tar" -C "$tmp"
(cd "$tmp/go" && unset RICEMATH_REPO_TESTS && export CGO_ENABLED=0 \
  && test "$(go list -m)" = ricemath.com/beams \
  && go build ./... && go vet ./... && go test -count=1 ./... && go mod tidy -diff)
rm -rf "$tmp"

export RICEMATH_C_LIB="$PWD/target/release"
export RICEMATH_ADA_OBJ="$PWD/target/ada"
ADA_GPR_PATH="${GPR_PROJECT_PATH:+$GPR_PROJECT_PATH:}/usr/share/gpr"
step "Ada: version equals Cargo.toml, build with warnings as errors, AUnit tests (Float and Long_Float)"
if ! command -v gprbuild >/dev/null 2>&1; then echo "SKIPPED: gprbuild"
else
  cargo_version=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -n 1)
  grep -q "^version = \"$cargo_version\"" ada/alire.toml || fail "ada/alire.toml version differs from Cargo.toml"
  grep -q "Version : constant String := \"$cargo_version\"" ada/src/ricemath_beams.ads || fail "Ada Version differs from Cargo.toml"
  gprbuild -p -q -P ada/ricemath_beams.gpr
  if GPR_PROJECT_PATH="$ADA_GPR_PATH" gprbuild -p -q -P ada/tests/tests.gpr; then
    "$RICEMATH_ADA_OBJ/tests/uncertain_reference"
    "$RICEMATH_ADA_OBJ/tests/uncertain_edges"
    "$RICEMATH_ADA_OBJ/tests/plain_literals"
    "$RICEMATH_ADA_OBJ/tests/beam_example"
    "$RICEMATH_ADA_OBJ/tests/test_main" | tee target/ada/test.log
    ! grep -q "^FAIL\|^ERROR" target/ada/test.log || fail "Ada tests failed"
  else
    fail "Ada tests do not build (is AUnit installed?)"
  fi
fi
step "Ada: gnatformat --check"
if ! command -v gnatformat >/dev/null 2>&1; then echo "SKIPPED: gnatformat"
else
  gnatformat --check -P ada/ricemath_beams.gpr
  GPR_PROJECT_PATH="$ADA_GPR_PATH" gnatformat --check -P ada/tests/tests.gpr
fi
step "Ada: gnatcheck"
if [ -d "$HOME/.local/opt/gnatcheck/gate-bin" ]; then export PATH="$HOME/.local/opt/gnatcheck/gate-bin:$PATH"; fi
if ! command -v gnatcheck >/dev/null 2>&1; then echo "SKIPPED: gnatcheck"
else
  # gnatcheck reads the rule file relative to the project folder, so pass an absolute path.
  if ! gnatcheck -P ada/ricemath_beams.gpr -rules -from="$PWD/ada/gnatcheck.rules"; then
    # The findings are in gnatcheck.out in the object folder, not on the screen.
    cat "$RICEMATH_ADA_OBJ/lib/gnatcheck.out" 2>/dev/null || true
    fail "gnatcheck found a problem or failed (see the findings above)"
  fi
fi
step "Ada: gnatprove (level 2, silver) on the SPARK units"
if ! command -v gnatprove >/dev/null 2>&1; then echo "SKIPPED: gnatprove"
elif ! grep -rqE "SPARK_Mode *(=>|\\() *On" ada/src; then echo "no SPARK unit yet: gnatprove not run"
else gnatprove -P ada/ricemath_beams.gpr --level=2 --mode=silver -j2; fi

step "Fortran: version equals Cargo.toml, build with warnings as errors, fixture replay, C results, example"
(
  cargo_version=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -n 1)
  grep -q "^version = \"$cargo_version\"" fortran/fpm.toml || fail "fortran/fpm.toml version differs from Cargo.toml"
  cargo build --offline --locked $J --release -p ricemath-beams-capi
  lib="$(realpath -m "${CARGO_TARGET_DIR:-target}")/release"
  export LD_LIBRARY_PATH="$lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
  flags=(--flag "-std=f2018 -Wall -Wextra -Werror"
    --c-flag "-std=c99 -Wall -Wextra -Werror -I$PWD/capi/include" --link-flag "-L$lib")
  cd fortran
  fpm test "${flags[@]}"
  out=$(fpm run --example beam_example "${flags[@]}")
  printf '%s\n' "$out"
  want='moment 45.0 kN m at 3.0 m
deflection -0.01004 m at 3.0 m
error: invalid_input: load_x: must be finite and inside the beam'
  [ "$(printf '%s\n' "$out" | tail -n 3)" = "$want" ] || fail "Fortran example output differs from the README"
)

step "COBOL: uncertain oracle replay, table-function replay and note-aware example"
mkdir -p target/cobol
for source in tests/uncertain_reference tests/functions_reference example/uncertain example/loaded; do
  name=$(basename "$source")
  cobc -x -free -Wall -Wextra -Werror -Wno-possible-truncate -I cobol/copy "cobol/$source.cob" cobol/tests/parse.c cobol/c/rm_cobol_f32.c -I capi/include \
    -L "$PWD/target/release" -lricemath_beams_capi -o "target/cobol/$name"
  LD_LIBRARY_PATH="$PWD/target/release${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}" "target/cobol/$name"
done
want='reaction at the left end:       6.67 kN
reaction at the right end:      3.33 kN
moment at 3 m:                 10.00 kN m
error: length: must be finite and greater than 0'
[ "$(LD_LIBRARY_PATH="$PWD/target/release${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}" target/cobol/loaded)" = "$want" ] || fail "COBOL example output differs from the README"

step "Python: ruff check and ruff format --check (python/)"
ruff check --config tools/lint/ruff.toml python
ruff format --config tools/lint/ruff.toml --check python

step "Python: package tests under pytest (ctypes over the C library)"
mkdir -p target/python
cargo run --offline --locked $J --quiet -p ricemath-beams-wasm --example fixture_results > target/python/fixture_results.tsv
cargo run --offline --locked $J --quiet -p ricemath-beams-wasm --example stiffness_results > target/python/stiffness_results.json
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_BEAMS_LIB="$PWD/target/release/libricemath_beams_capi.so" RICEMATH_BEAMS_RESULTS="$PWD/target/python/fixture_results.tsv" RICEMATH_BEAMS_STIFFNESS="$PWD/target/python/stiffness_results.json" python3 -m pytest -q -p no:cacheprovider python/tests

step "notebook: notebooks/first_steps.ipynb is the generated notebook; its outputs agree with the package"
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_BEAMS_LIB="$PWD/target/release/libricemath_beams_capi.so" python3 tools/gen_notebook.py --check
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_BEAMS_LIB="$PWD/target/release/libricemath_beams_capi.so" python3 tools/check_notebook.py

step "Python: pyo3 package build, clippy and tests (python/pyo3)"
python3 -I tools/gen_keep.py --check || fail "python/pyo3/src/keep.rs is not the output of tools/gen_keep.py"
PYO3_ARGS=(--offline --locked $J --manifest-path python/pyo3/Cargo.toml --target-dir target/pyo3-build)
cargo fmt --manifest-path python/pyo3/Cargo.toml --check
cargo build "${PYO3_ARGS[@]}"
cargo clippy "${PYO3_ARGS[@]}" --all-targets -- -D warnings
mkdir -p target/pyo3
cargo metadata --offline --locked --no-deps --format-version 1 > target/pyo3/metadata.json
cp target/pyo3-build/debug/lib_native_pyo3.so target/pyo3/_native_pyo3.abi3.so
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_BEAMS_LIB="$PWD/target/release/libricemath_beams_capi.so" RICEMATH_BEAMS_PYO3="$PWD/target/pyo3" python3 -m pytest -q -p no:cacheprovider python/pyo3/tests python/tests/test_uncertain.py

step "Python: wheel build with maturin (pyo3 module and ctypes layer), install and replay"
# Only repository-file guards may skip a gate step, so maturin is required here.
command -v maturin >/dev/null 2>&1 || fail "required tool maturin is missing"
mkdir -p target/wheels python/pyrmathbeams/_lib
find target/wheels -maxdepth 1 -name 'pyrmathbeams-*.whl' -delete
find python/pyrmathbeams/_lib -mindepth 1 -delete
# The wheel holds the C library of capi/ for the ctypes layer, and the root licence files
# (both as gitignored copies in python/).
cp target/release/libricemath_beams_capi.so python/pyrmathbeams/_lib/
cp LICENSE-MIT LICENSE-APACHE NOTICE python/
(cd python && maturin build --offline --locked --release --interpreter python3 --auditwheel skip \
  --target-dir ../target/pyo3-wheel --out ../target/wheels)
mapfile -t WHEELS < <(find target/wheels -maxdepth 1 -name 'pyrmathbeams-0.2.0-cp311-abi3-*.whl')
[ "${#WHEELS[@]}" -eq 1 ] || fail "expected exactly one pyrmathbeams-0.2.0-cp311-abi3-*.whl, found ${#WHEELS[@]}"
WHEEL="${WHEELS[0]}"
# Check the licence files inside the wheel, not the working copies, which can be stale.
for f in LICENSE-MIT LICENSE-APACHE NOTICE; do
  python3 - "$WHEEL" "$f" <<'PY' || fail "the wheel $WHEEL has no $f equal to the root $f"
import sys
import zipfile
from pathlib import Path

wheel, name = sys.argv[1], sys.argv[2]
want = Path(name).read_bytes()
with zipfile.ZipFile(wheel) as archive:
    found = [n for n in archive.namelist() if n.endswith(".dist-info/licenses/" + name)]
    sys.exit(0 if len(found) == 1 and archive.read(found[0]) == want else 1)
PY
done
case "$WHEEL" in *-any.whl) fail "the wheel $WHEEL is pure (-any): it must carry a platform tag" ;; esac
python3 -m venv --clear --system-site-packages target/wheel-venv
target/wheel-venv/bin/python -m pip install --no-deps --no-index --quiet "$WHEEL"
mkdir -p target/wheel-run
WHEEL_ROOT=$PWD
# The wheel tests check the file list, the module in use, the ctypes fallback, the workflow and
# the docs; then the replay runs through the installed wheel, so through pyrmathbeams._native_pyo3.
(cd target/wheel-run && env -u RICEMATH_BEAMS_LIB -u PYTHONPATH PYTHONDONTWRITEBYTECODE=1 \
  RICEMATH_BEAMS_RESULTS="$WHEEL_ROOT/target/python/fixture_results.tsv" \
  RICEMATH_BEAMS_WHEEL="$WHEEL_ROOT/$WHEEL" RICEMATH_BEAMS_ROOT="$WHEEL_ROOT" \
  "$WHEEL_ROOT/target/wheel-venv/bin/python" -m pytest -q -p no:cacheprovider --rootdir . \
  "$WHEEL_ROOT/python/wheel_tests/test_pyo3_wheel.py" "$WHEEL_ROOT/python/tests/test_replay.py" "$WHEEL_ROOT/python/tests/test_uncertain.py")


step "Python: source package built by tools/python/build_sdist.sh with the licence copies in python/"
python3 -I tools/check_sdist_core.py --self-test || fail "the source-package core check did not fail on a package that lacks vendor/generated/num-core"
cp LICENSE-MIT LICENSE-APACHE NOTICE python/
SDIST_OUT=target/sdist-gate
rm -rf "$SDIST_OUT"
MATURIN="${MATURIN:-maturin}" bash tools/python/build_sdist.sh "$SDIST_OUT" \
  || fail "tools/python/build_sdist.sh failed with the licence copies in python/"
for f in LICENSE-MIT LICENSE-APACHE NOTICE; do
  cmp -s "$f" "python/$f" || fail "python/$f was not put back after the source package build"
done
mapfile -t SDISTS < <(find "$SDIST_OUT" -maxdepth 1 -name 'pyrmathbeams-*.tar.gz')
[ "${#SDISTS[@]}" -eq 1 ] || fail "expected exactly one pyrmathbeams-*.tar.gz in $SDIST_OUT, found ${#SDISTS[@]}"
python3 -I - "${SDISTS[0]}" <<'PY_SDIST' || fail "the source package has no LICENSE-MIT, LICENSE-APACHE and NOTICE once each at its root"
import sys
import tarfile

names = ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE")
with tarfile.open(sys.argv[1]) as archive:
    roots = [m.name.split("/", 1)[1] for m in archive.getmembers() if m.isfile() and m.name.count("/") == 1]
sys.exit(0 if all(roots.count(n) == 1 for n in names) else 1)
PY_SDIST
python3 -I - <<'PY_NOSDIST' || fail "a workflow runs maturin sdist directly; use tools/python/build_sdist.sh"
import pathlib
import re

direct = re.compile(r"maturin\s+sdist\b")
found = [str(p) for p in sorted(pathlib.Path(".github/workflows").glob("*.yml"))
         if direct.search(p.read_text(encoding="utf-8"))]
# Self-check: the rule catches a direct call.
assert direct.search("(cd python && python -m maturin sdist --out ../sdist-out)")
raise SystemExit(1 if found else 0)
PY_NOSDIST
python3 -I tools/check_sdist_core.py "${SDISTS[0]}" \
  || fail "the source package lacks vendor/generated/num-core"

step "Python: source package installs outside the repository and replays with no _lib folder"
# Given an empty environment outside the repository, with no _lib/ folder and no
# RICEMATH_BEAMS_LIB, when the source package is installed, then python/tests/test_replay.py passes.
sdist_home=$(mktemp -d)
python3 -m venv --system-site-packages "$sdist_home/venv"
# The maturin on PATH builds the wheel from the unpacked source package; the venv has no maturin module.
mkdir "$sdist_home/src" "$sdist_home/wheel"
tar -xzf "${SDISTS[0]}" -C "$sdist_home/src"
SDIST_TREE=$(find "$sdist_home/src" -mindepth 1 -maxdepth 1 -type d | head -n 1)
(cd "$SDIST_TREE" && maturin build --offline --release --interpreter python3 --auditwheel skip \
  --out "$sdist_home/wheel" --target-dir "$sdist_home/target") \
  || { rm -rf "$sdist_home"; fail "build of the source package outside the repository failed"; }
"$sdist_home/venv/bin/python" -m pip install --no-index --no-deps "$sdist_home"/wheel/*.whl \
  || { rm -rf "$sdist_home"; fail "install of the source package outside the repository failed"; }
sdist_site=$("$sdist_home/venv/bin/python" -c 'import pathlib, pyrmathbeams; print(pathlib.Path(pyrmathbeams.__file__).resolve().parent)')
if [ -e "$sdist_site/_lib" ]; then
  rm -rf "$sdist_home"
  fail "the installed source package has an _lib folder"
fi
# The results file is the one the gate already wrote. The install tree is outside the repository.
(
  cd "$sdist_home"
  env -u RICEMATH_BEAMS_LIB -u PYTHONPATH PYTHONDONTWRITEBYTECODE=1 \
    RICEMATH_BEAMS_RESULTS="$OLDPWD/target/python/fixture_results.tsv" \
    "$sdist_home/venv/bin/python" -m pytest -q -p no:cacheprovider --rootdir "$sdist_home" \
    "$OLDPWD/python/tests/test_replay.py"
) || { rm -rf "$sdist_home"; fail "replay of the installed source package failed"; }
rm -rf "$sdist_home"

step "Perl: perl -c and podchecker (perl/)"
PERL_FILES=$(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) | sort)
for f in $PERL_FILES; do
  out=$(perl -Iperl/lib -c "$f" 2>&1) || { printf '%s\n' "$out"; exit 1; }
  printf '%s\n' "$out"
done
for f in $(find perl -type f -name '*.pm' | sort); do
  out=$(podchecker -warnings -warnings "$f" 2>&1) || { printf '%s\n' "$out"; exit 1; }
  printf '%s\n' "$out"
  if printf '%s\n' "$out" | grep -Eq '\*\*\* (ERROR|WARNING)'; then exit 1; fi
done

step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
perl -ne '
  if (/\#\# \s* no \s+ critic\b/x) {
    /\#\# \s* no \s+ critic \s+ \( [A-Za-z]\w*(?:::\w+)*(?:\s+[A-Za-z]\w*(?:::\w+)*)* \) \s+ -- \s+ \S/x
      or die "$ARGV:$.: no critic requires a named policy and -- reason\n";
  }
' $(find perl -type f | sort)
perlcritic --profile perl/.perlcriticrc $PERL_FILES

step "Perl: perltidy -st shows no change"
perltidy -v | head -n 1
for f in $PERL_FILES; do
  perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
done

step "Perl: tests under prove"
cargo build --offline --locked $J --release -p ricemath-beams-capi
mkdir -p target/perl
cargo run --offline --locked $J --quiet -p ricemath-beams-wasm --example fixture_results > target/perl/fixture_results.tsv
perl_log=$(RICEMATH_BEAMS_LIB="$PWD/target/release/libricemath_beams_capi.so" RICEMATH_BEAMS_RESULTS="$PWD/target/perl/fixture_results.tsv" prove -v -I perl/lib -r perl/t 2>&1) || { printf '%s\n' "$perl_log"; fail "Perl tests failed"; }
printf '%s\n' "$perl_log"
if printf '%s\n' "$perl_log" | grep -Eq '# skip|skipped:'; then
  fail "Perl tests were skipped although the C library is built: every test must run here"
fi

step "Perl: standalone CPAN tarball test outside the repository"
perl_src=$(mktemp -d)
perl_out=$(mktemp -d)
cp -R perl/. "$perl_src/"
(cd "$perl_src" && perl Makefile.PL && make distcheck && make dist) || fail "perl make dist failed"
tar -xzf "$perl_src/Math-RiceMath-Beams-v0.2.0.tar.gz" -C "$perl_out"
(cd "$perl_out/Math-RiceMath-Beams-v0.2.0" && perl Makefile.PL && RICEMATH_BEAMS_LIB="$OLDPWD/target/release/libricemath_beams_capi.so" make test) || fail "standalone tarball test failed"

step "Perl: standalone CPAN tarball test with no C library and no repository"
perl_bare=$(mktemp -d)
tar -xzf "$perl_src/Math-RiceMath-Beams-v0.2.0.tar.gz" -C "$perl_bare"
(cd "$perl_bare/Math-RiceMath-Beams-v0.2.0" && env -u RICEMATH_BEAMS_LIB -u RICEMATH_BEAMS_RESULTS perl Makefile.PL && env -u RICEMATH_BEAMS_LIB -u RICEMATH_BEAMS_RESULTS make test) || fail "tarball test without the C library failed"

step "Perl Alien dist (perl-alien/): perl -c, podchecker, perlcritic, perltidy, prove, make dist"
ALIEN_FILES=$(find perl-alien -type f \( -name '*.pm' -o -name '*.t' -o -name Makefile.PL \) | sort)
for f in $ALIEN_FILES; do
  out=$(perl -Iperl-alien/lib -c "$f" 2>&1) || { printf '%s\n' "$out"; exit 1; }
  printf '%s\n' "$out"
done
for f in $(find perl-alien -type f -name '*.pm' | sort); do
  out=$(podchecker -warnings -warnings "$f" 2>&1) || { printf '%s\n' "$out"; exit 1; }
  if printf '%s\n' "$out" | grep -Eq '\*\*\* (ERROR|WARNING)'; then printf '%s\n' "$out"; exit 1; fi
done
perl -ne '
  if (/\#\# \s* no \s+ critic\b/x) {
    /\#\# \s* no \s+ critic \s+ \( [A-Za-z]\w*(?:::\w+)*(?:\s+[A-Za-z]\w*(?:::\w+)*)* \) \s+ -- \s+ \S/x
      or die "$ARGV:$.: no critic requires a named policy and -- reason\n";
  }
' $(find perl-alien -type f | sort)
perlcritic --profile perl-alien/.perlcriticrc $ALIEN_FILES
for f in $ALIEN_FILES; do
  perltidy --profile=perl-alien/.perltidyrc -st "$f" | diff -u "$f" -
done
alien_log=$(env -u ALIEN_RICEMATH_ARCHIVES prove -v -I perl-alien/lib -r perl-alien/t 2>&1) || { printf '%s\n' "$alien_log"; fail "Alien::RiceMath tests failed"; }
printf '%s\n' "$alien_log"
if printf '%s\n' "$alien_log" | grep -Eq '# skip|skipped:'; then
  fail "Alien::RiceMath tests were skipped"
fi
alien_src=$(mktemp -d)
cp -R perl-alien/. "$alien_src/"
(cd "$alien_src" && perl Makefile.PL && make distcheck && make dist) || fail "Alien::RiceMath make dist failed"

step "R: build the package over the C library and run the testthat tests (r/)"
cargo build --offline --locked $J --release -p ricemath-beams-capi
r_lib=$(mktemp -d)
RICEMATH_BEAMS_LIB_DIR="$PWD/target/release" R CMD INSTALL --no-docs --library="$r_lib" r
(cd r/tests && R_LIBS="$r_lib" Rscript testthat.R) || fail "R tests failed"

step "MATLAB: generated files match the C header"
python3 -I tools/matlab/gen_mex.py --check
step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
bad_exceptions=$(grep -rEn 'mh:ignore_style' matlab --include='*.m' | grep -Ev 'mh:ignore_style -- [^ ]' || true)
bad_exceptions+=$(grep -rn 'pragma Justify' matlab --include='*.m' | grep -Ev 'pragma Justify\([a-z_]+, "[^"]+", "[^"]+"\)' || true)
if [ -n "$bad_exceptions" ]; then
  echo "A lint exception needs a reason:"; echo "$bad_exceptions"; exit 1
fi
for tool in mh_style mh_lint mh_metric; do
  if [ "$tool" = mh_metric ]; then "$tool" --ci matlab; else "$tool" matlab; fi
done
step "MATLAB: MEX gateway C lint"
OCT_INC="$(mkoctfile -p OCTINCLUDEDIR)"
M_INC="-Icapi/include -Imatlab/src -Imatlab/generated -isystem $OCT_INC"
gcc -std=c99 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $M_INC -c matlab/src/mex_core.c -o /dev/null
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 $M_INC
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet -I capi/include -I matlab/src -I matlab/generated matlab/src/mex_core.c
step "MATLAB: mkoctfile --mex build and Octave tests"
cargo build --offline --locked $J --release -p ricemath-beams-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_beams_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_beams_mex.mex
cargo run --offline --locked $J --quiet -p ricemath-beams-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_BEAMS_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"

step "uncertainty guide: every displayed program and output"
cargo build --offline --locked $J --release -p ricemath-beams
R_LIBS="$r_lib" node tools/run_uncertainty_docs.mjs

step "Excel: functions.json matches the JSDoc"
if [ ! -f excel/tools/addin.mjs ]; then echo "SKIPPED: excel/tools/addin.mjs is not present"
else node excel/tools/addin.mjs functions-json --check; fi

step "Excel: tsc --strict --noEmit"
tsc -p excel/tsconfig.json --noEmit
tsc --strict --noEmit --target ES2022 --module NodeNext --erasableSyntaxOnly --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts

step "Excel: eslint (typescript-eslint strict) and prettier --check"
python3 -I - <<'PY_EXCEL'
from pathlib import Path
import re
import sys
valid = re.compile(r"\s*// eslint-disable-next-line [\w@/-]+(?:,\s*[\w@/-]+)* -- \S.*")
failed = False
for path in sorted(Path("excel").rglob("*")):
    if path.suffix not in {".ts", ".js", ".mjs"}:
        continue
    for line, text in enumerate(path.read_text().splitlines(), 1):
        if "eslint-disable" in text and not valid.fullmatch(text):
            print(f"{path}:{line}: eslint-disable requires a named rule and -- reason")
            failed = True
sys.exit(1 if failed else 0)
PY_EXCEL
eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
prettier --config excel/package.json --check excel

step "Excel: manifest check"
if [ ! -f excel/manifest.xml ]; then echo "SKIPPED: excel/manifest.xml is not present"
elif [ ! -f excel/tools/addin.mjs ]; then echo "SKIPPED: excel/tools/addin.mjs is not present"
else node excel/tools/addin.mjs check-manifest; fi

step "Excel: custom functions under Node over the wasm module"
RICEMATH_BEAMS_WASM="$PWD/target/wasm/ricemath_beams_wasm.wasm" RICEMATH_BEAMS_RESULTS="$PWD/target/wasm/fixture_results.tsv" node --experimental-strip-types --test excel/tests/*.test.ts

step "Excel: add-in build"
if [ ! -f excel/tools/addin.mjs ]; then echo "SKIPPED: excel/tools/addin.mjs is not present"
else node excel/tools/addin.mjs build target/excel/dist; fi
XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Icapi/include -Iexcel-xll/src"
step "XLL: capi static library (windows-gnu)"
cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-beams-capi
step "XLL: cross build with -Werror"
mkdir -p target/xll
NATIVE=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-beams-capi --crate-type staticlib -- --print native-static-libs 2>&1 | sed -n 's/.*native-static-libs: //p')
NATIVE=${NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
"$XLL_CC" $XLL_FLAGS -static-libgcc -shared excel-xll/src/xll.c "target/$XLL_TARGET/release/libricemath_beams_capi.a" $NATIVE -o target/xll/ricemath_beams.xll
"$XLL_CC" $XLL_FLAGS -static-libgcc excel-xll/tests/harness.c "target/$XLL_TARGET/release/libricemath_beams_capi.a" $NATIVE -o target/xll/harness.exe
step "XLL: clang-tidy and cppcheck"
XLL_MINGW=$("$XLL_CC" -print-sysroot)
XLL_MINGW=${XLL_MINGW:-/usr/x86_64-w64-mingw32}
clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c -- --target=x86_64-w64-mingw32 -std=c11 -Icapi/include -Iexcel-xll/src -isystem "$XLL_MINGW/include"
cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -D_WIN64 -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c
step "XLL: UDF harness under wine"
cargo run --offline --locked $J --quiet -p ricemath-beams-wasm --example fixture_results > target/xll/fixture_results.tsv
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_beams.xll target/xll/fixture_results.tsv tests/fixtures
printf '\nGATE GREEN\n'
