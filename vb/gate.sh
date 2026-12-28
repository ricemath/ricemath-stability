#!/usr/bin/env bash
# Gate of the Visual Basic package: build the C library, build and run the tests and the page example.
set -euo pipefail
command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }
cd "$(dirname "${BASH_SOURCE[0]}")/.."

echo "Visual Basic: build the C library"
cargo build --release --offline --locked -p ricemath-stability-capi
LIB="$PWD/target/release/libricemath_stability_capi.so"
case "$(uname -s)" in
  Darwin) LIB="$PWD/target/release/libricemath_stability_capi.dylib" ;;
  MINGW*|MSYS*|CYGWIN*) LIB="$PWD/target/release/ricemath_stability_capi.dll" ;;
esac
test -f "$LIB"

# The replay data is committed (tests/fixtures and tests/data); no step writes it.
mkdir -p target/vb/nosrc
SRC="$PWD/target/vb/nosrc"

echo "Visual Basic: restore with no package source"
dotnet restore vb/tests/RiceMath.Stability.Vb.Tests.vbproj -p:RestoreSources="$SRC"
dotnet restore vb/example/Example.vbproj -p:RestoreSources="$SRC"

echo "Visual Basic: build with warnings as errors"
dotnet build vb/tests/RiceMath.Stability.Vb.Tests.vbproj -c Release --no-restore -nologo -warnaserror
dotnet build vb/example/Example.vbproj -c Release --no-restore -nologo -warnaserror

echo "Visual Basic: run the tests"
RICEMATH_STABILITY_LIB="$LIB" dotnet target/vb/RiceMath.Stability.Vb.Tests/bin/Release/net10.0/RiceMath.Stability.Vb.Tests.dll

echo "Visual Basic: the example on the page"
python3 -I - "$PWD" <<'PY'
import re
import sys
from pathlib import Path

root = Path(sys.argv[1])
page = (root / "vb/README.md").read_text(encoding="utf-8")
code = re.search(r"## Example.*?```vb\n(.*?)```", page, re.DOTALL)
out = re.search(r"<!-- expected output of the example -->\n```text\n(.*?)```", page, re.DOTALL)
if not code or not out:
    sys.exit("vb/README.md: the example or its output is missing")
if code.group(1) != (root / "vb/example/Program.vb").read_text(encoding="utf-8"):
    sys.exit("vb/README.md: the example differs from vb/example/Program.vb")
(root / "target/vb/expected.txt").write_text(out.group(1), encoding="utf-8")
PY
RICEMATH_STABILITY_LIB="$LIB" dotnet target/vb/Example/bin/Release/net10.0/Example.dll > target/vb/actual.txt
diff -u target/vb/expected.txt target/vb/actual.txt
echo "Visual Basic: ok"
