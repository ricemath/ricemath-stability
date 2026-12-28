#!/usr/bin/env bash
# Gate of the Kotlin package: generator check, compile, tests and the example of the page.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

command -v kotlinc >/dev/null 2>&1 || { echo "SKIPPED: Kotlin: kotlinc is not installed, nothing was tested"; exit 0; }

fail() { echo "Kotlin gate: $*" >&2; exit 1; }

for tool in java javac python3 cargo; do
  command -v "$tool" >/dev/null 2>&1 || fail "$tool is not installed"
done
KOTLINC_REAL="$(readlink -f "$(command -v kotlinc)")"
STDLIB="$(dirname "$KOTLINC_REAL")/../lib/kotlin-stdlib.jar"
[ -f "$STDLIB" ] || fail "kotlin-stdlib.jar is not in ../lib beside $KOTLINC_REAL"

echo "== Kotlin: generator check"
python3 -I tools/gen_kotlin.py --check

echo "== Kotlin: C library"
cargo build --release --offline --locked -p ricemath-stability-capi
NATIVE="$PWD/target/release/libricemath_stability_capi.so"
case "$(uname -s)" in
  Darwin) NATIVE="$PWD/target/release/libricemath_stability_capi.dylib" ;;
  MINGW*|MSYS*|CYGWIN*) NATIVE="$PWD/target/release/ricemath_stability_capi.dll" ;;
esac
[ -f "$NATIVE" ] || fail "the C library is not built: $NATIVE"

echo "== Kotlin: compile"
mkdir -p target/kotlin/java target/kotlin/classes target/kotlin/example
javac --release 22 -d target/kotlin/java java/src/main/java/com/ricemath/stability/*.java
KOTLIN_SOURCES=()
while IFS= read -r source; do KOTLIN_SOURCES+=("$source"); done < <(
  find kotlin/src/main/kotlin kotlin/src/test/kotlin -name '*.kt' | sort)
kotlinc -Werror -jvm-target 22 -cp target/kotlin/java -d target/kotlin/classes "${KOTLIN_SOURCES[@]}"

run_java() {
  java --enable-native-access=ALL-UNNAMED -Dricemath.stability.lib="$NATIVE" "$@"
}
CLASSPATH_ALL="target/kotlin/classes:target/kotlin/java:$STDLIB"

for name in coverage replay errors page; do
  echo "== Kotlin: test $name"
  run_java -cp "$CLASSPATH_ALL" com.ricemath.stability.kotlin.TestMainKt "$name"
done

echo "== Kotlin: example of the page"
awk '/^## Example/{s=1;next} /^## /{s=0} s&&/^```kotlin/{k=1;next} s&&k&&/^```/{k=0;next} s&&k{print}' \
  kotlin/README.md > target/kotlin/example/Example.kt
awk '/^## Example/{s=1;next} /^## /{s=0} s&&/^```text/{k=1;next} s&&k&&/^```/{k=0;next} s&&k{print}' \
  kotlin/README.md > target/kotlin/example/expected.txt
[ -s target/kotlin/example/Example.kt ] || fail "no kotlin example on the page"
[ -s target/kotlin/example/expected.txt ] || fail "no output of the example on the page"
mkdir -p target/kotlin/example/classes
kotlinc -Werror -jvm-target 22 -cp target/kotlin/classes:target/kotlin/java \
  -d target/kotlin/example/classes target/kotlin/example/Example.kt
run_java -cp "target/kotlin/example/classes:$CLASSPATH_ALL" ExampleKt > target/kotlin/example/actual.txt
diff -u target/kotlin/example/expected.txt target/kotlin/example/actual.txt \
  || fail "the output of the example differs from the page"
echo "Kotlin gate: passed"
