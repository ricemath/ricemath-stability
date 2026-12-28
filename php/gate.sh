#!/usr/bin/env bash
# Gate of the PHP package: generated files, syntax, tests and the example of the page.
set -euo pipefail
cd "${BASH_SOURCE[0]%/*}/.."

command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }
php -r 'exit(PHP_VERSION_ID >= 80200 ? 0 : 1);' || { echo "PHP: PHP 8.2 or later is needed, found $(php -r 'echo PHP_VERSION;')" >&2; exit 1; }
php -r 'exit(extension_loaded("ffi") ? 0 : 1);' || { echo 'PHP: extension_loaded("ffi") is false' >&2; exit 1; }

python3 -I tools/gen_php.py --check
cargo build --release --offline --locked -p ricemath-stability-capi
LIB="$PWD/target/release/libricemath_stability_capi.so"
case "$(uname -s)" in
  Darwin) LIB="$PWD/target/release/libricemath_stability_capi.dylib" ;;
  MINGW*|MSYS*|CYGWIN*) LIB="$PWD/target/release/ricemath_stability_capi.dll" ;;
esac
[ -f "$LIB" ] || { echo "PHP: the C library is not built: $LIB" >&2; exit 1; }
mkdir -p target/php

# The replay data is in the repository (tests/fixtures and tests/data): no step writes it.
find php -name '*.php' -print0 | xargs -0 -n1 php -l >/dev/null
for test in coverage errors loader replay page; do
  echo "PHP test: $test"
  RICEMATH_STABILITY_LIB="$LIB" php -d ffi.enable=1 -d error_reporting=-1 "php/tests/$test.php"
done
echo "PHP: all tests passed"
