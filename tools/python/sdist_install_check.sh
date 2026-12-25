#!/usr/bin/env bash
# Install the pyrmathstability source package in a new virtual environment and replay the fixtures.
# Usage: tools/python/sdist_install_check.sh <folder with the .tar.gz> <results file>
# The source package holds no built C library: the pyo3 module file keeps the C exports.
set -euo pipefail
[ "$#" -eq 2 ] || { echo "usage: $0 <folder with the .tar.gz> <results file>" >&2; exit 2; }
repo=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)
folder=$(cd "$1" && pwd)
results=$(cd "$(dirname "$2")" && pwd)/$(basename "$2")
set -- "$folder"/pyrmathstability-*.tar.gz
[ "$#" -eq 1 ] && [ -f "$1" ] || { echo "expected one pyrmathstability-*.tar.gz in $folder" >&2; exit 1; }
sdist=$1
work=$(mktemp -d)
trap 'python3 -c "import shutil, sys; shutil.rmtree(sys.argv[1], ignore_errors=True)" "$work"' EXIT
unset RICEMATH_STABILITY_LIB RICEMATH_STABILITY_PYO3 PYTHONPATH
python3 -m venv --system-site-packages "$work/venv"
py="$work/venv/bin/python"
[ -x "$py" ] || py="$work/venv/Scripts/python"
if "$py" -c 'import maturin' >/dev/null 2>&1; then
  "$py" -m pip install --quiet --no-deps --no-build-isolation "$sdist"
else
  # maturin is a program only: build the wheel from the unpacked archive and install it.
  mkdir "$work/src" "$work/wheels"
  python3 -I -c 'import sys, tarfile; tarfile.open(sys.argv[1]).extractall(sys.argv[2], filter="data")' "$sdist" "$work/src"
  set -- "$work"/src/*/
  (cd "$1" && maturin build --quiet --release --offline --out "$work/wheels")
  "$py" -m pip install --quiet --no-deps --no-index "$work"/wheels/pyrmathstability-*.whl
fi
cd "$work"
PYTHONDONTWRITEBYTECODE=1 "$py" -I - <<'PY'
import importlib.util
import pathlib
import sys

spec = importlib.util.find_spec("pyrmathstability")
package = pathlib.Path(spec.origin).parent
if (package / "_lib").exists():
    sys.exit(f"sdist_install_check: {package / '_lib'} exists in the install")
import pyrmathstability._native as native

module = pathlib.Path(importlib.util.find_spec("pyrmathstability._native_pyo3").origin).resolve()
loaded = pathlib.Path(native.LIB._name).resolve()
if loaded != module:
    sys.exit(f"sdist_install_check: the ctypes layer loaded {loaded}, not the module file {module}")
print(f"sdist_install_check: ctypes layer uses {module.name}")
PY
PYTHONDONTWRITEBYTECODE=1 RICEMATH_STABILITY_RESULTS="$results" \
  "$py" -m pytest -q -p no:cacheprovider "$repo/python/tests/test_replay.py"
