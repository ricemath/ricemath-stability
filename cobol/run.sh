#!/usr/bin/env bash
# Build the C library, then build and run the COBOL tests: cobol/run.sh test
# or the example: cobol/run.sh example. cobc is GnuCOBOL 3 or later.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --offline --locked --release -p ricemath-stability-capi
lib="$PWD/target/release"
out="$PWD/target/cobol"
mkdir -p "$out"
export LD_LIBRARY_PATH="$lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
# The libcob call resolver finds the C functions in the shared library, so the
# library stays on the link line even though no symbol of it is named.
build() {
  local name=$1
  shift
  cobc -x -free -I cobol/copy -o "$out/$name" "$@" \
    -L "$lib" -l ricemath_stability_capi -Q "-Wl,--no-as-needed" 2> "$out/$name.log" \
    || { cat "$out/$name.log" >&2; exit 1; }
}
case "${1:-test}" in
  test)
    build uncertain cobol/test/uncertain.cob cobol/src/uncertain.cob cobol/test/dispatch.cob
    "$out/uncertain" tests/data/uncertain_reference.tsv
    ;;
  replay)
    build errors cobol/test/errors.cob
    "$out/errors"
    build replay cobol/test/replay.cob cobol/test/dispatch.cob
    "$out/replay"
    ;;
  uncertain-example)
    build uncertain_example cobol/example/uncertain.cob cobol/src/uncertain.cob
    "$out/uncertain_example"
    ;;
  example)
    build column cobol/example/column.cob
    "$out/column"
    ;;
  *) echo "usage: cobol/run.sh test|replay|example|uncertain-example" >&2; exit 2 ;;
esac
