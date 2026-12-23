#!/usr/bin/env bash
# Copyright (c) 2026 Kevin J. Rice. Run from the repository root, with the C library built.
set -euo pipefail
for tool in javac java javadoc cc; do
  command -v "$tool" >/dev/null 2>&1 || { printf 'Java: required tool %s is not installed\n' "$tool" >&2; exit 1; }
done
if [ "${1:-}" = "--check-tools" ]; then exit 0; fi
mkdir -p target/java target/java-example
javac -J-XX:ActiveProcessorCount=2 --release 22 -Xlint:all -Werror -d target/java java/src/main/java/com/ricemath/beams/*.java java/src/test/java/com/ricemath/beams/*.java
javadoc -J-XX:ActiveProcessorCount=2 --release 22 -Xdoclint:all -Werror -quiet -d target/java-doc java/src/main/java/com/ricemath/beams/*.java
cargo run --offline --locked -j 2 --quiet -p ricemath-beams-wasm --example fixture_results > target/java/fixture_results.tsv
cargo run --offline --locked -j 2 --quiet -p ricemath-beams-wasm --example stiffness_results > target/java/stiffness_results.json
cc -std=c99 -Wall -Wextra -Werror -pedantic -Icapi/include java/src/test/c/reference.c -Ltarget/release -lricemath_beams_capi -o target/java/reference
LD_LIBRARY_PATH="$PWD/target/release${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}" target/java/reference > target/java/reference.tsv
java_call() {
  java -XX:ActiveProcessorCount=2 --enable-native-access=ALL-UNNAMED "-Dricemath.beams.lib=$PWD/target/release/libricemath_beams_capi.so" -cp target/java "$@"
}
java_call com.ricemath.beams.CoverageTest
java_call com.ricemath.beams.ReplayTest target/java/fixture_results.tsv
java_call com.ricemath.beams.AdditionalTest target/java/reference.tsv target/java/stiffness_results.json
java_call com.ricemath.beams.RuntimeTest
java_call com.ricemath.beams.UncertainTest "$PWD/tests/data/uncertain_reference.tsv"
java_call com.ricemath.beams.LoaderTest "$PWD/target/release/libricemath_beams_capi.so"
awk '/^```java$/ {block=1; next} block && /^```$/ {exit} block {print}' java/README.md > target/java-example/Example.java
awk '/^```text$/ {block=1; next} block && /^```$/ {exit} block {print}' java/README.md > target/java-example/expected.txt
javac -J-XX:ActiveProcessorCount=2 --release 22 -Xlint:all -Werror -cp target/java -d target/java-example target/java-example/Example.java
java -XX:ActiveProcessorCount=2 --enable-native-access=ALL-UNNAMED "-Dricemath.beams.lib=$PWD/target/release/libricemath_beams_capi.so" -cp target/java:target/java-example Example > target/java-example/output.txt
diff -u target/java-example/expected.txt target/java-example/output.txt
printf 'Java page: complete example output agrees\n'
