#!/usr/bin/env bash
# Gate of the Swift package: generator check, build, tests and the example of the page.
set -euo pipefail
HERE="${BASH_SOURCE[0]}"
case "$HERE" in */*) ;; *) HERE="./$HERE" ;; esac
cd "${HERE%/*}/.."

command -v swift >/dev/null 2>&1 || { echo "SKIPPED: Swift: swift is not installed, nothing was tested"; exit 0; }

fail() { echo "Swift gate: $*" >&2; exit 1; }

for tool in python3 cargo; do
  command -v "$tool" >/dev/null 2>&1 || fail "$tool is not installed"
done

echo "== Swift: generator check"
python3 -I tools/gen_swift.py --check

echo "== Swift: C library"
cargo build --release --offline --locked -p ricemath-stability-capi
LIBDIR="$PWD/target/release"
[ -f "$LIBDIR/libricemath_stability_capi.so" ] || fail "the C library is not built: $LIBDIR"

mkdir -p target/swift
FLAGS=(--package-path swift --scratch-path "$PWD/target/swift"
  -Xswiftc -warnings-as-errors -Xlinker -L -Xlinker "$LIBDIR" -Xlinker -rpath -Xlinker "$LIBDIR")

echo "== Swift: tests"
swift test "${FLAGS[@]}" 2>&1 | tee target/swift/test.log
grep -Eq 'Executed [1-9][0-9]* tests?, with 0 failures' target/swift/test.log \
  || fail "no executed test, or a test failed"
if grep -Eqi 'skipped' target/swift/test.log; then fail "a test was skipped"; fi
grep -q 'reference replay: [1-9]' target/swift/test.log || fail "the replay ran no row"

echo "== Swift: example of the page"
mkdir -p target/swift/example
awk '/^## Example/{s=1;next} /^## /{s=0} s&&/^```swift/{k=1;next} s&&k&&/^```/{k=0;next} s&&k{print}' \
  swift/README.md > target/swift/example/main.swift
awk '/^## Example/{s=1;next} /^## /{s=0} s&&/^```text/{k=1;next} s&&k&&/^```/{k=0;next} s&&k{print}' \
  swift/README.md > target/swift/example/expected.txt
[ -s target/swift/example/main.swift ] || fail "no swift example on the page"
[ -s target/swift/example/expected.txt ] || fail "no output of the example on the page"
diff -u target/swift/example/main.swift swift/Sources/RiceMathStabilityExample/main.swift \
  || fail "the example of the page differs from the example program"
swift build "${FLAGS[@]}" --product RiceMathStabilityExample
"$(swift build "${FLAGS[@]}" --show-bin-path)/RiceMathStabilityExample" > target/swift/example/actual.txt
diff -u target/swift/example/expected.txt target/swift/example/actual.txt \
  || fail "the output of the example differs from the page"
echo "Swift gate: passed"
