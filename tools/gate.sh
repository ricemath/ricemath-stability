#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$PATH:$HOME/.local/go/bin:$HOME/go/bin:$HOME/perl5/bin:$HOME/.local/rlang/bin"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
export PATH="$JS_TOOLS/node_modules/.bin:$HOME/.local/opt/gnatcheck/gate-bin:$PATH"

# Collect every unavailable prerequisite before any build or generated-file write.
require_tools() {
  local missing=0 tool target installed="" module
  for tool in "$@"; do
    if ! command -v "$tool" >/dev/null 2>&1; then
      printf 'MISSING TOOL: %s\n' "$tool" >&2
      missing=1
    fi
  done
  if command -v rustup >/dev/null 2>&1; then
    if ! installed=$(rustup target list --installed); then
      printf 'MISSING TOOL: rustup target list --installed\n' >&2
      missing=1
    else
      installed=${installed//$'\n'/ }
      for target in thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu aarch64-unknown-linux-gnu; do
        case " $installed " in
          *" $target "*) ;;
          *) printf 'MISSING TOOL: Rust target %s\n' "$target" >&2; missing=1 ;;
        esac
      done
    fi
  fi
  if command -v perl >/dev/null 2>&1; then
    for module in FFI::Platypus Test2::V0; do
      if ! perl -M"$module" -e1 >/dev/null 2>&1; then
        printf 'MISSING TOOL: Perl module %s\n' "$module" >&2; missing=1
      fi
    done
  fi
  if command -v python3 >/dev/null 2>&1; then
    for module in pytest pip venv; do
      if ! python3 -c "import $module" >/dev/null 2>&1; then
        printf 'MISSING TOOL: Python module %s\n' "$module" >&2; missing=1
      fi
    done
  fi
  if command -v Rscript >/dev/null 2>&1; then
    for module in testthat codetools; do
      if ! Rscript -e "library($module)" >/dev/null 2>&1; then
        printf 'MISSING TOOL: R package %s\n' "$module" >&2; missing=1
      fi
    done
  fi
  if command -v cargo >/dev/null 2>&1; then
    for tool in fmt clippy; do
      if ! cargo "$tool" --version >/dev/null 2>&1; then
        printf 'MISSING TOOL: Rust component %s\n' "$tool" >&2; missing=1
      fi
    done
  fi
  if command -v php >/dev/null 2>&1 && ! php -r 'exit(extension_loaded("ffi") ? 0 : 1);' >/dev/null 2>&1; then
    printf 'MISSING TOOL: PHP extension ffi\n' >&2; missing=1
  fi
  for module in @types/node typescript-eslint; do
    if [ ! -d "$JS_TOOLS/node_modules/$module" ]; then
      printf 'MISSING TOOL: Node module %s\n' "$module" >&2; missing=1
    fi
  done
  if [ ! -f /usr/share/gpr/aunit.gpr ]; then
    printf 'MISSING TOOL: AUnit\n' >&2; missing=1
  fi
  [ "$missing" -eq 0 ] || exit 1
}

require_tools c++ cargo cc clang-tidy cppcheck g++ gcc go gofmt gofumpt goimports \
  golangci-lint mh_lint mh_metric mh_style mkoctfile node npm octave perl perlcritic \
  perltidy podchecker prove python3 R Rscript ruff rustup staticcheck tsc wine \
  x86_64-w64-mingw32-gcc gfortran fpm cobc gprbuild gnatformat gnatcheck gnatprove \
  qemu-aarch64 aarch64-linux-gnu-gcc java javac javadoc jar dotnet maturin \
  eslint prettier kotlinc php swift pkg-config

cd "$(dirname "$0")/.."
# A review names the base commit of the change: the steps of the languages that the change does not
# touch are left out first. When a step of this shorter gate fails, the whole gate decides.
if [ "$#" -eq 0 ] && [ -n "${SKYBUILD_REVIEW_BASE:-}" ]; then
  mkdir -p target
  if python3 -I tools/gate_scope.py target/gate-scoped.sh; then
    SCOPED=$(cat target/gate-scoped.sh)
    if env -u SKYBUILD_REVIEW_BASE bash -c "$SCOPED" "$PWD/tools/gate.sh"; then exit 0; fi
    printf '\n== A step of the shorter gate failed: the whole gate runs now\n'
  fi
  unset SKYBUILD_REVIEW_BASE
fi
export CARGO_NET_OFFLINE=true
J="-j 2"

step() { printf '\n== %s\n' "$*"; }

fail() { printf 'gate: ERROR: %s\n' "$*" >&2; exit 1; }
require_tool() {
  command -v "$1" >/dev/null 2>&1 || fail "MISSING TOOL: $1"
}
require_gprbuild() {
  command -v gprbuild >/dev/null 2>&1 || fail "MISSING TOOL: gprbuild"
}
require_target() {
  local installed
  installed=$(rustup target list --installed) || fail "cannot list installed Rust targets"
  installed=${installed//$'\n'/ }
  case " $installed " in
    *" $1 "*) ;;
    *) fail "required Rust target $1 is not installed (rustup target add $1)" ;;
  esac
}

python3 -I tools/parts.py --write
python3 -I tools/parts.py --check
python3 -I tools/bibliography.py --write
step "third-party compiled crate licence texts in NOTICE"
python3 -I tools/third_party_notices.py --check

step "vendored ricemath-core copy matches its SNAPSHOT (standard-library check)"
python3 -I tools/check_core_snapshot.py
python3 -I tools/check_core_snapshot.py --self-test

step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs

step "action pins: no known-bad publish pin, every uses: line has a full commit hash (standard-library check)"
python3 -I tools/check_action_pins.py --self-test
python3 -I tools/check_action_pins.py .github/workflows

step "cross settings: emulated job has CROSS_CONFIG, binfmt before cross test, native runners (standard-library check)"
python3 -I tools/check_cross_settings.py --self-test
python3 -I tools/check_cross_settings.py .github/workflows/release-ci.yml .github/cross.toml

step "install lines: no pip or npm install line names a version (standard-library check)"
python3 -I tools/check_install_versions.py --self-test
python3 -I tools/check_install_versions.py README.md python/README.md wasm/js/README.md go/README.md perl/README.md docs

step "workflow before-script-linux: no cd outside a subshell (standard-library check)"
python3 -I tools/check_workflow_cd.py --self-test
python3 -I tools/check_workflow_cd.py .github/workflows

step "npm workflow: publish only from tag npm-v* in environment npm (standard-library check)"
python3 -I tools/check_npm_workflow.py --self-test
python3 -I tools/check_npm_workflow.py .github/workflows/npm.yml

step "user text: no plan row, task name or task-row words in the pages and citations (standard-library check)"
python3 -I tools/check_user_text.py --self-test
python3 -I tools/check_user_text.py .

step "workflow actions are pinned by full commit hash"
node --input-type=module <<'JS'
import { existsSync, readdirSync, readFileSync } from 'node:fs';
const folder = '.github/workflows';
const pinned = /^\s*(?:-\s*)?uses:\s+[A-Za-z0-9_.-]+\/[A-Za-z0-9_.-]+(?:\/[A-Za-z0-9_.-]+)*@[0-9a-fA-F]{40} # \S.*$/;
if (existsSync(folder)) {
  for (const file of readdirSync(folder).filter((name) => name.endsWith('.yml'))) {
    for (const [index, line] of readFileSync(`${folder}/${file}`, 'utf8').split('\n').entries()) {
      if (/^\s*(?:-\s*)?uses:/.test(line) && !pinned.test(line)) {
        console.error(`gate: ERROR: ${folder}/${file}:${index + 1}: uses: requires a full commit hash and # TAG`);
        process.exitCode = 1;
      }
      // GitHub retired the macOS 13 and 14 runners: a job on them never runs.
      if (/\bmacos-1[34]\b/.test(line)) {
        console.error(`gate: ERROR: ${folder}/${file}:${index + 1}: retired macOS runner (use macos-15-intel or macos-15)`);
        process.exitCode = 1;
      }
    }
  }
}
JS

step "wheels.yml: py-v tag trigger, publish job with trusted publishing"
node --input-type=module <<'JS'
import { readFileSync } from 'node:fs';
const file = '.github/workflows/wheels.yml';
const text = readFileSync(file, 'utf8');
const lines = text.split('\n');
const fail = (message) => { console.error(`gate: ERROR: ${file}: ${message}`); process.exitCode = 1; };
const tagLines = lines.filter((line) => /^\s*tags:/.test(line));
if (tagLines.length !== 1 || !/^\s*tags:\s*\["py-v\*"\]\s*$/.test(tagLines[0])) fail('the only tag trigger must be ["py-v*"] (no v* tag)');
if (!lines.some((line) => /^  workflow_dispatch:\s*$/.test(line))) fail('workflow_dispatch trigger is missing');
const start = lines.findIndex((line) => /^  publish:\s*$/.test(line));
if (start < 0) {
  fail('job publish is missing');
} else {
  let end = lines.length;
  for (let i = start + 1; i < lines.length; i += 1) {
    if (/^  \S/.test(lines[i])) { end = i; break; }
  }
  const job = lines.slice(start, end).join('\n');
  if (!/^    needs: wheels\s*$/m.test(job)) fail('job publish must need the build job wheels');
  if (!/if: startsWith\(github\.ref, 'refs\/tags\/py-v'\)/.test(job)) fail('job publish must run only on refs/tags/py-v');
  if (!/^      name: pypi\s*$/m.test(job)) fail('job publish must use environment pypi');
  if (!/^      url: https:\/\/pypi\.org\/p\/pyrmathstability\s*$/m.test(job)) fail('environment url must be https://pypi.org/p/pyrmathstability');
  if (!/python\/pyproject\.toml/.test(job) || !/does not match tag/.test(job)) fail('job publish must check the version against the tag');
  if (!/^\s*-?\s*uses: pypa\/gh-action-pypi-publish@[0-9a-f]{40} # v\S+\s*$/m.test(job)) fail('job publish must publish with pinned pypa/gh-action-pypi-publish');
  if (!/^          packages-dir: dist\s*$/m.test(job)) fail('job publish must set packages-dir: dist');
  const idTokenLines = lines.map((line, i) => [line, i]).filter(([line]) => /id-token:\s*write/.test(line)).map(([, i]) => i);
  if (idTokenLines.length !== 1 || idTokenLines[0] < start || idTokenLines[0] >= end) fail('id-token: write must appear only in job publish');
}
JS
step "release files: CITATION.cff and .zenodo.json"
python3 -I - <<'PYRELEASE'
import json
import pathlib
import re


def require(condition, message):
    if not condition:
        raise SystemExit(f"release files: {message}")


citation = {}
for line in pathlib.Path("CITATION.cff").read_text(encoding="utf-8").splitlines():
    match = re.fullmatch(
        r"\s*(?:-\s+)?(cff-version|title|license|orcid|doi|date-released):\s*(.*?)\s*",
        line,
    )
    if match:
        key, value = match.groups()
        if key in {"orcid", "doi", "date-released"}:
            require(value == '""', f"CITATION.cff {key} must be absent or empty")
        else:
            require(key not in citation, f"CITATION.cff duplicate {key}")
            citation[key] = value
require(citation.get("cff-version") == "1.2.0", "CITATION.cff cff-version must be 1.2.0")
require(citation.get("license") == '"MIT OR Apache-2.0"', "CITATION.cff license must be MIT OR Apache-2.0")
title = citation.get("title", "")
if title.startswith('"'):
    title = json.loads(title)
require(isinstance(title, str) and bool(title.strip()), "CITATION.cff title is required")
zenodo = json.loads(pathlib.Path(".zenodo.json").read_text(encoding="utf-8"))
require(isinstance(zenodo, dict), ".zenodo.json must be an object")
require(zenodo.get("title") == title, ".zenodo.json title must match CITATION.cff")
require(zenodo.get("license") == "MIT OR Apache-2.0", ".zenodo.json license must be MIT OR Apache-2.0")
for key in ("doi", "publication_date"):
    require(zenodo.get(key) == "", f".zenodo.json {key} must be empty")
creators = zenodo.get("creators")
require(isinstance(creators, list) and bool(creators), ".zenodo.json creators must be a nonempty list")
for creator in creators:
    require(isinstance(creator, dict) and creator.get("orcid") == "", ".zenodo.json creator orcid must be empty")
PYRELEASE

step "crates.io package: file list and size"
python3 -I - <<'PYPACKAGE'
import os
import pathlib
import subprocess
import tarfile
import tempfile

ALLOWED = (
    "Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json", "README.md",
    "LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "PROVENANCE.md", "CHANGELOG.md", "CITATION.cff",
)
FOLDERS = ("src/", "tests/", "examples/")
# The extra paths of the `include` key of Cargo.toml; a path that ends in "/" is a folder.
EXTRA = (
    "docs/metadata.toml", "docs/guide/", "docs/validation-report.json", "PLAN.md",
    "docs/c-api.md", "docs/excel-xll.md", "docs/go.md", "docs/matlab.md", "docs/perl.md",
    "docs/python.md", "docs/wasm.md", "spec/alignment.yaml", "spec/beamcolumn.yaml",
    "spec/euler.yaml", "spec/johnson.yaml", "spec/ltb.yaml", "spec/plate.yaml",
    "spec/secant.yaml", "spec/torsional.yaml", "spec/uncertain.yaml", "spec/euler_uncertain.yaml",
)
REQUIRED = ("Cargo.toml", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs")
LIMIT = 5_000_000


def fail(message):
    raise SystemExit(f"crates.io package: {message}")


result = subprocess.run(
    ["cargo", "package", "--list", "--allow-dirty", "--offline"],
    capture_output=True, text=True, check=False,
)
if result.returncode != 0:
    fail(f"cargo package --list failed (exit {result.returncode}): {result.stderr.strip()}")
paths = [line.strip() for line in result.stdout.splitlines() if line.strip()]
for path in paths:
    allowed = path in ALLOWED or path.startswith(FOLDERS) or any(
        path.startswith(extra) if extra.endswith("/") else path == extra for extra in EXTRA
    )
    if not allowed:
        fail(f"path not allowed in the package: {path}")
for path in REQUIRED:
    if path not in paths:
        fail(f"required path missing from the package: {path}")
handle, archive = tempfile.mkstemp(suffix=".tar.gz")
os.close(handle)
try:
    with tarfile.open(archive, "w:gz") as tar:
        for path in paths:
            if pathlib.Path(path).is_file():
                tar.add(path)
    size = os.path.getsize(archive)
finally:
    os.remove(archive)
if size > LIMIT:
    fail(f"archive is {size} bytes, more than {LIMIT}")
print(f"crates.io package: {len(paths)} files, archive {size} bytes")
PYPACKAGE

step "crates.io package: unpack it and run its tests as a user does (no python3, node or git)"
# The core crate 0.1.3 is not on crates.io yet: the --config below points cargo at the vendored core.
# The copy of the core into the unpacked folder is only for this test.
PKG_CONFIG='patch.crates-io.ricemath-core.path="vendor/generated/num-core"'
cargo package --no-verify --allow-dirty --offline --config "$PKG_CONFIG"
PKG_FILES=(target/package/ricemath-stability-*.crate)
[ "${#PKG_FILES[@]}" -eq 1 ] && [ -f "${PKG_FILES[0]}" ] || fail "expected exactly one ricemath-stability .crate file in target/package"
PKG_TMP=$(mktemp -d "${TMPDIR:-/tmp}/ricemath-package-test.XXXXXX")
tar -xzf "${PKG_FILES[0]}" -C "$PKG_TMP"
PKG_DIR=("$PKG_TMP"/ricemath-stability-*/)
[ "${#PKG_DIR[@]}" -eq 1 ] || fail "the package did not unpack to one folder"
mkdir -p "${PKG_DIR[0]}vendor/generated"
cp -R vendor/generated/num-core "${PKG_DIR[0]}vendor/generated/num-core"
PKG_BIN="$PKG_TMP/bin"
mkdir -p "$PKG_BIN"
PKG_CARGO=$(command -v cargo)
for tool in cargo rustc cc gcc ld as ar; do
  ln -s "$(command -v "$tool")" "$PKG_BIN/$tool" || fail "cannot link $tool for the package test"
done
PKG_ROOT=$PWD
(
  cd "${PKG_DIR[0]}"
  PATH="$PKG_BIN" CARGO_TARGET_DIR="$PKG_ROOT/target/package-test" "$PKG_CARGO" test --offline --config "$PKG_CONFIG" 2>&1 | tee "$PKG_TMP/test.log"
  [ "${PIPESTATUS[0]}" -eq 0 ] || exit 1
)
PKG_RAN=$(grep -E '^test result: ok\. [0-9]+ passed' "$PKG_TMP/test.log" | awk '{n += $4} END {print n + 0}')
[ "$PKG_RAN" -gt 0 ] || fail "the package test ran 0 tests"
echo "crates.io package: $PKG_RAN tests passed in the unpacked package"

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "each public item is in a spec, each spec names a module (standard-library check)"
python3 -I tools/check_specs.py

step "source register: every public function has an entry, a method section and a true read state (standard-library check)"
python3 -I tests/bibliography/check_failures.py
python3 -I tools/bibliography.py --check

step "every public function has Usage, Examples, See also (and Errors) sections (standard-library check)"
python3 -I tools/lint/check_fn_docs.py

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "no C files: nothing to check"
else
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
  cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
fi
step "JavaScript lint v1"
JS_FILES=$(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true)
if [ -z "$JS_FILES" ]; then echo "no JavaScript files: nothing to check"
else
  for f in $JS_FILES; do node --check "$f"; done
fi
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null)" ]; then tsc -p tools/lint/tsconfig.lint.json; fi
step "Python lint v1"
ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort)
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

# A missing program makes a test fail here (tests/tool_present/mod.rs).
export RICEMATH_REPO_TESTS=1
step "cargo test"
cargo test --offline --locked $J --workspace

step "Excel XLL coverage: each function with a _u or _propagate form in the C header has a _U form in excel-xll/ (or a reason)"
cargo test --offline --locked $J --test excel_xll_uncertain_coverage

step "Ada coverage: each function with a _u or _propagate form in the C header has an uncertainty form in ada/ (or a reason); a copy with one form left out is reported"
cargo test --offline --locked $J --test ada_uncertain_coverage

step "benchmark document and README format (timings stay manual)"
cargo test --offline --locked $J --bench batch

step "cargo test --features simd (SIMD kernels, bits equal to the scalar kernels)"
cargo test --offline --locked $J --features simd --test batch --lib

step "cargo clippy --features simd -D warnings"
cargo clippy --offline --locked $J --all-targets --features simd -- -D warnings

step "ARM64 NEON: clippy and batch tests"
ARM64_TARGET=aarch64-unknown-linux-gnu
ARM64_INSTALLED=$(rustup target list --installed)
case " $ARM64_INSTALLED " in
  *"$ARM64_TARGET"*)
    cargo clippy --offline --locked $J --target "$ARM64_TARGET" --all-targets --features simd -- -D warnings
    cargo clippy --offline --locked $J --target "$ARM64_TARGET" --lib --no-default-features --features simd -- -D warnings
    if command -v qemu-aarch64 >/dev/null 2>&1 && command -v aarch64-linux-gnu-gcc >/dev/null 2>&1; then
      CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc \
      CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER=qemu-aarch64 \
      RUSTFLAGS="${RUSTFLAGS:-} -C target-feature=+crt-static" \
        cargo test --offline --locked $J --target "$ARM64_TARGET" --features simd --test batch -- --test-threads=1
      CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc \
      CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER=qemu-aarch64 \
      RUSTFLAGS="${RUSTFLAGS:-} -C target-feature=+crt-static" \
        cargo test --offline --locked $J --target "$ARM64_TARGET" --no-default-features --features simd --test batch -- --test-threads=1
    else
      fail "MISSING TOOL: qemu-aarch64 or aarch64-linux-gnu-gcc"
    fi
    ;;
  *) fail "MISSING TOOL: Rust target $ARM64_TARGET" ;;
esac

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf

step "C library: header is generated"
python3 -I tools/gen_capi.py --check
python3 -I tools/gen_capi_propagate.py --check
python3 -I tools/gen_csharp_uncertain.py --check
python3 -I tools/gen_keep.py --check
step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-stability-capi
mkdir -p target/capi
step "Java: compile for Java 22, replay, header coverage, errors, threads and user example"
for java_tool in java javac javadoc jar; do require_tool "$java_tool"; done
mkdir -p target/java/classes target/java/javadoc
javac --release 22 -Xlint:all -Werror -d target/java/classes java/src/main/java/com/ricemath/stability/*.java java/src/test/java/com/ricemath/stability/*.java
JAVA_NATIVE="$PWD/target/release/libricemath_stability_capi.so"
case "$(uname -s)" in
  Darwin) JAVA_NATIVE="$PWD/target/release/libricemath_stability_capi.dylib" ;;
  MINGW*|MSYS*|CYGWIN*) JAVA_NATIVE="$PWD/target/release/ricemath_stability_capi.dll" ;;
esac
java --enable-native-access=ALL-UNNAMED -Dricemath.stability.lib="$JAVA_NATIVE" -cp target/java/classes com.ricemath.stability.BindingTest
java --enable-native-access=ALL-UNNAMED -Dricemath.stability.lib="$JAVA_NATIVE" -cp target/java/classes com.ricemath.stability.InfrastructureTest
java --enable-native-access=ALL-UNNAMED -Dricemath.stability.lib="$JAVA_NATIVE" -cp target/java/classes com.ricemath.stability.UncertainTest
java --enable-native-access=ALL-UNNAMED -Dricemath.stability.lib="$JAVA_NATIVE" -cp target/java/classes com.ricemath.stability.MeasuredOverloadTest
java --enable-native-access=ALL-UNNAMED -Dricemath.stability.lib="$JAVA_NATIVE" -cp target/java/classes com.ricemath.stability.PlainCallTest
java --enable-native-access=ALL-UNNAMED -Dricemath.stability.lib="$JAVA_NATIVE" -cp target/java/classes com.ricemath.stability.ReferenceReplayTest
javadoc --release 22 -quiet -Xdoclint:all -Werror -d target/java/javadoc java/src/main/java/com/ricemath/stability/*.java

step "Java: jar for this platform, replay from the jar with no library property and no library path"
case "$(uname -s)" in
  Linux) JAVA_OS=linux ;;
  Darwin) JAVA_OS=macos ;;
  MINGW*|MSYS*|CYGWIN*) JAVA_OS=windows ;;
  *) fail "no Java platform name for $(uname -s)" ;;
esac
case "$(uname -m)" in
  x86_64|amd64) JAVA_ARCH=x86_64 ;;
  aarch64|arm64) JAVA_ARCH=aarch64 ;;
  *) fail "no Java platform name for $(uname -m)" ;;
esac
JAVA_PLATFORM="$JAVA_OS-$JAVA_ARCH"
JAVA_FILE="$(basename "$JAVA_NATIVE")"
JAVA_JAR="$PWD/target/java/ricemath-stability-gate.jar"
mkdir -p "target/java/jar-main" "target/java/jar-test" "target/java/jar-native/native/$JAVA_PLATFORM"
cp "$JAVA_NATIVE" "target/java/jar-native/native/$JAVA_PLATFORM/$JAVA_FILE"
javac --release 22 -Xlint:all -Werror -d target/java/jar-main java/src/main/java/com/ricemath/stability/*.java
jar --create --file "$JAVA_JAR" -C target/java/jar-main . -C target/java/jar-native native
jar --list --file "$JAVA_JAR" | grep -qx "native/$JAVA_PLATFORM/$JAVA_FILE"
javac --release 22 -Xlint:all -Werror -cp "$JAVA_JAR" -d target/java/jar-test java/src/test/java/com/ricemath/stability/BindingTest.java
JAVA_SEP=':'
case "$JAVA_OS" in windows) JAVA_SEP=';' ;; esac
env -u RICEMATH_STABILITY_LIB java --enable-native-access=ALL-UNNAMED -cp "$JAVA_JAR$JAVA_SEP""target/java/jar-test" com.ricemath.stability.BindingTest

step "C#: restore with no package source, build with warnings as errors, format check, replay, header coverage, errors and threads"
require_tool dotnet
dotnet restore csharp/tests/RiceMath.Stability.Tests.csproj --configfile csharp/nuget.config
dotnet build csharp/tests/RiceMath.Stability.Tests.csproj --no-restore -nologo -warnaserror
dotnet format csharp/src/RiceMath.Stability.csproj --verify-no-changes --no-restore
dotnet format csharp/tests/RiceMath.Stability.Tests.csproj --verify-no-changes --no-restore
RICEMATH_STABILITY_LIB="$JAVA_NATIVE" dotnet target/csharp/RiceMath.Stability.Tests/bin/Debug/net10.0/RiceMath.Stability.Tests.dll

step "C#: pack the NuGet package with the C library of this platform, then replay from the package with no library variable"
CS_VERSION=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)
CS_RID=linux-x64
case "$(uname -s)-$(uname -m)" in
  Darwin-arm64) CS_RID=osx-arm64 ;;
  Darwin-*) CS_RID=osx-x64 ;;
  Linux-aarch64) CS_RID=linux-arm64 ;;
  MINGW*|MSYS*|CYGWIN*) CS_RID=win-x64 ;;
esac
grep -q "<Version>$CS_VERSION</Version>" csharp/src/RiceMath.Stability.csproj || fail "csharp/src/RiceMath.Stability.csproj Version is not $CS_VERSION of Cargo.toml"
CS_STAGE="$PWD/target/csharp/native-stage"
CS_PKG="$PWD/target/nuget"
rm -rf "$CS_STAGE" "$CS_PKG" "$PWD/target/csharp/nuget-cache" "$PWD/target/csharp/RiceMath.Stability.Replay"
mkdir -p "$CS_STAGE/$CS_RID/native" "$CS_PKG"
cp "$JAVA_NATIVE" "$CS_STAGE/$CS_RID/native/"
dotnet pack csharp/src/RiceMath.Stability.csproj -nologo -warnaserror -c Release -p:NativeRoot="$CS_STAGE" -o "$CS_PKG"
CS_NUPKG="$CS_PKG/RiceMath.Stability.$CS_VERSION.nupkg"
test -f "$CS_NUPKG" || fail "the package $CS_NUPKG was not made: the version is not that of Cargo.toml"
python3 -I - "$CS_NUPKG" "$CS_VERSION" "$CS_RID/native/$(basename "$JAVA_NATIVE")" <<'PY'
import sys
import zipfile
import xml.etree.ElementTree as ET

path, version, native = sys.argv[1:4]
with zipfile.ZipFile(path) as package:
    names = package.namelist()
    spec = ET.fromstring(package.read([n for n in names if n.endswith(".nuspec")][0]))
ns = {"n": spec.tag.split("}")[0].strip("{")}
meta = spec.find("n:metadata", ns)


def field(name):
    node = meta.find("n:" + name, ns)
    return node.text if node is not None else None


assert field("id") == "RiceMath.Stability", field("id")
assert field("version") == version, (field("version"), version)
assert field("license") == "MIT OR Apache-2.0", field("license")
assert field("readme") == "README.md", field("readme")
assert field("projectUrl").rstrip("/") == "https://ricemath.com", field("projectUrl")
repo = meta.find("n:repository", ns)
assert repo is not None and repo.get("url"), "repository field is missing"
assert meta.find("n:dependencies/n:group/n:dependency", ns) is None, "the package has a dependency"
for need in ("README.md", "runtimes/" + native, "lib/net10.0/RiceMath.Stability.dll", "lib/net10.0/RiceMath.Stability.xml"):
    assert need in names, "missing in the package: " + need
PY
env -u RICEMATH_STABILITY_LIB dotnet restore csharp/replay/RiceMath.Stability.Replay.csproj --configfile csharp/nuget.config --source "$CS_PKG" --packages target/csharp/nuget-cache -p:PackageVersion="$CS_VERSION"
env -u RICEMATH_STABILITY_LIB dotnet build csharp/replay/RiceMath.Stability.Replay.csproj --no-restore -nologo -warnaserror -p:PackageVersion="$CS_VERSION"
env -u RICEMATH_STABILITY_LIB dotnet target/csharp/RiceMath.Stability.Replay/bin/Debug/net10.0/RiceMath.Stability.Replay.dll

step "C#: csharp/pack.sh builds the package, checks it and replays the fixtures from it"
bash csharp/pack.sh

step "Java: pom.xml is well formed, has the Maven Central fields and the version of Cargo.toml; maven.yml publishes only on a v* tag"
python3 -I - <<'PY'
import re
import sys
import xml.etree.ElementTree as ET

ns = {"m": "http://maven.apache.org/POM/4.0.0"}
root = ET.parse("java/pom.xml").getroot()
def text(path):
    node = root.find(path, ns)
    return node.text.strip() if node is not None and node.text else ""
cargo = re.search(r'^version = "([^"]*)"', open("Cargo.toml", encoding="utf-8").read(), re.M).group(1)
errors = []
for path in ("m:groupId", "m:artifactId", "m:version", "m:name", "m:description", "m:url",
             "m:scm/m:url", "m:scm/m:connection", "m:developers/m:developer/m:name"):
    if not text(path):
        errors.append("pom.xml misses " + path)
if text("m:groupId") != "com.ricemath" or text("m:artifactId") != "ricemath-stability":
    errors.append("pom.xml coordinates differ")
if text("m:version") != cargo:
    errors.append(f"pom.xml version {text('m:version')} differs from Cargo.toml {cargo}")
if root.find("m:dependencies", ns) is not None:
    errors.append("pom.xml has a dependency")
names = {n.text for n in root.findall("m:licenses/m:license/m:name", ns)}
if not any("MIT" in n for n in names) or not any("Apache" in n for n in names):
    errors.append("pom.xml misses a licence")
plugins = {n.text for n in root.iter("{%s}artifactId" % ns["m"])}
for plugin in ("maven-source-plugin", "maven-javadoc-plugin"):
    if plugin not in plugins:
        errors.append("pom.xml misses " + plugin)
flow = open(".github/workflows/maven.yml", encoding="utf-8").read()
if "tags: ['v*']" not in flow:
    errors.append("maven.yml: the push trigger is not the v* tag only")
if re.search(r"^\s*(?:-\s+)?uses:\s*ricemath/", flow, re.M):
    errors.append("maven.yml: a uses: line names a workflow of another repository")
if "environment: maven-central" not in flow:
    errors.append("maven.yml: the publish job has no environment maven-central")
if len(re.findall(r"^\s+if: github\.event_name == 'push' && startsWith\(github\.ref, 'refs/tags/v'\)$", flow, re.M)) != 1:
    errors.append("maven.yml: the publish job must be the only job with the v* tag condition")
for line in flow.splitlines():
    match = re.match(r"^\s*(?:-\s+)?uses:\s*(\S+)", line)
    if match and not re.fullmatch(r"[^@]+@[0-9a-f]{40}", match.group(1)):
        errors.append("maven.yml: no full commit id: " + line.strip())
for error in errors:
    print("ERROR: " + error, file=sys.stderr)
sys.exit(1 if errors else 0)
PY

step "C library: C99 smoke test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_stability_capi.a -ldl -lpthread -lm -o target/capi/smoke
target/capi/smoke
step "C library: no_std static library for thumbv7em-none-eabihf"
cargo rustc --offline --locked $J --release -p ricemath-stability-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings
test -s target/thumbv7em-none-eabihf/release/libricemath_stability_capi.a

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c target/release/libricemath_stability_capi.a -ldl -lpthread -lm -o target/capi/example
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c -L target/release -lricemath_stability_capi -lm -o target/capi/example-shared
awk '
  $0 == "<!-- expected output of capi/examples/example.c -->" { marked = 1; next }
  marked && $0 == "```text" { output = 1; marked = 0; next }
  output && $0 == "```" { exit }
  output { print }
' docs/c-api.md > target/capi/example.expected
test -s target/capi/example.expected
target/capi/example > target/capi/example.actual
diff -u target/capi/example.expected target/capi/example.actual
LD_LIBRARY_PATH=target/release target/capi/example-shared > target/capi/example-shared.actual
diff -u target/capi/example.expected target/capi/example-shared.actual

step "Fortran coverage: each function with a _u or _propagate form in the C header has an uncertainty form in fortran/ (or a reason); a copy with one form left out is reported"
cargo test --offline --locked $J --test fortran_uncertain_coverage

step "Fortran: module and test dispatch are generated from the C header (fortran/)"
python3 -I fortran/gen_fortran.py --check
step "Fortran: fpm tests (including test/uncertain.f90 against tests/data/uncertain_reference.tsv), and the example with the output of fortran/README.md"
bash fortran/run.sh test
bash fortran/run.sh run --example column | grep -E '^(Euler load|Error):' > target/capi/fortran.actual
awk '
  $0 == "<!-- expected output of fortran/example/column.f90 -->" { marked = 1; next }
  marked && $0 == "```text" { output = 1; marked = 0; next }
  output && $0 == "```" { exit }
  output { print }
' fortran/README.md > target/capi/fortran.expected
test -s target/capi/fortran.expected
diff -u target/capi/fortran.expected target/capi/fortran.actual

step "COBOL: copybooks and -U entries are generated from the C headers (cobol/)"
python3 -I cobol/gen_cobol.py --check
step "COBOL: uncertain calls against tests/data/uncertain_reference.tsv, and the example with a near_limit note"
bash cobol/run.sh test
bash cobol/run.sh uncertain-example | grep -qx 'Note: near_limit: e'
step "COBOL: error test and replay of tests/fixtures and tests/data (cobol/test/errors.cob, cobol/test/replay.cob)"
bash cobol/run.sh replay
step "COBOL: example with the output of cobol/README.md"
bash cobol/run.sh example > target/capi/cobol.actual
awk '
  $0 == "<!-- expected output of cobol/example/column.cob -->" { marked = 1; next }
  marked && $0 == "```text" { output = 1; marked = 0; next }
  output && $0 == "```" { exit }
  output { print }
' cobol/README.md > target/capi/cobol.expected
test -s target/capi/cobol.expected
diff -u target/capi/cobol.expected target/capi/cobol.actual

export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath

step "Go: build, vet, standard library only (go/)"
test ! -e go/go.sum
! grep -q '^require' go/go.mod
(cd go && go build ./... && go vet -tags ricemath_capi ./...)
for copy in go/testdata/fixtures/*; do
  original="tests/fixtures/$(basename "$copy")"
  cmp -s "$copy" "$original" || fail "$copy differs from $original"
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
require_tool go
{
  tmp=$(mktemp -d)
  git archive --format=tar --output="$tmp/go.tar" HEAD go
  tar -xf "$tmp/go.tar" -C "$tmp"
  (
    cd "$tmp/go"
    unset RICEMATH_REPO_TESTS
    export CGO_ENABLED=0
    test "$(go list -m)" = ricemath.com/stability
    go build ./...
    go vet ./...
    go test -count=1 ./...
    go mod tidy -diff
  )
  rm -rf "$tmp"
}

step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build"
cargo build --offline --locked $J --release -p ricemath-stability-wasm --target wasm32-unknown-unknown
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_stability_wasm.wasm target/wasm/
node wasm/tests/check-types.mjs target/wasm/ricemath_stability_wasm.wasm
cargo run --offline --locked $J --quiet -p ricemath-stability-wasm --example fixture_results > target/wasm/fixture_results.tsv
node wasm/tests/replay.mjs target/wasm/ricemath_stability_wasm.wasm target/wasm/fixture_results.tsv
node --test wasm/tests/readme.mjs
STABILITY_WASM=target/wasm/ricemath_stability_wasm.wasm node --test wasm/tests/uncertain.mjs

step "WebAssembly: example of docs/wasm.md, output as in the document"
node wasm/js/example.mjs target/wasm/ricemath_stability_wasm.wasm > target/wasm/example.actual
awk '
  $0 == "<!-- expected output of wasm/js/example.mjs -->" { marked = 1; next }
  marked && $0 == "```text" { output = 1; marked = 0; next }
  output && $0 == "```" { exit }
  output { print }
' docs/wasm.md > target/wasm/example.expected
test -s target/wasm/example.expected
diff -u target/wasm/example.expected target/wasm/example.actual

step "Python: package name prefix is pyrmath"
# The old prefix is written in two parts so this file does not name it; case-sensitive.
a='py''rm'
b='PY''RM'
if git grep -n -I -P "${a}(?!ath)|${b}(?!ATH)" -- . ':!.git-msg' ':!docs/planning/'; then
  fail "old Python name prefix: rename to pyrmath"
fi
step "Python: version of python/pyproject.toml equals the crate version of Cargo.toml"
node --test tools/version-check/python-version.test.mjs
node tools/version-check/python-version.mjs Cargo.toml python/pyproject.toml
step "Python: ruff check and ruff format --check (python/)"
ruff check --config tools/lint/ruff.toml --select ALL python && ruff format --config tools/lint/ruff.toml --check python
step "Python: pyo3 module pyrmathstability._native_pyo3 (python/pyo3): fmt, clippy, build"
PYO3_TOML=python/pyo3/Cargo.toml
# python/pyo3 is outside the root workspace and has its own Cargo.lock.
cargo fmt --manifest-path "$PYO3_TOML" --check
cargo clippy --offline --locked $J --manifest-path "$PYO3_TOML" --target-dir target/pyo3-build --all-targets -- -D warnings
cargo build --offline --locked $J --release --manifest-path "$PYO3_TOML" --target-dir target/pyo3-build
mkdir -p target/pyo3
cp target/pyo3-build/release/lib_native_pyo3.so target/pyo3/_native_pyo3.abi3.so

step "Python: package tests under pytest (ctypes over the C library; pyo3 error classes)"
mkdir -p target/python
cargo run --offline --locked $J --quiet -p ricemath-stability-wasm --example fixture_results > target/python/fixture_results.tsv
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_STABILITY_PYO3="$PWD/target/pyo3/_native_pyo3.abi3.so" RICEMATH_STABILITY_LIB="$PWD/target/release/libricemath_stability_capi.so" RICEMATH_STABILITY_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider python/tests tests/test_bdd_stability_python.py

step "R: uncertain S3 inputs (testthat scenarios run under pytest)"
RICEMATH_STABILITY_LIB="$PWD/target/release/libricemath_stability_capi.so" python3 -m pytest -q -p no:cacheprovider tests/test_bdd_stability_r.py

step "R: build and install the package into a temporary library, then run all testthat tests of r/ (r/check.sh)"
mkdir -p target/r
cargo run --offline --locked $J --quiet -p ricemath-stability-wasm --example fixture_results > target/r/fixture_results.tsv
RICEMATH_STABILITY_LIB="$PWD/target/release/libricemath_stability_capi.so" RICEMATH_STABILITY_RESULTS="$PWD/target/r/fixture_results.tsv" bash r/check.sh

step "Python: source package holds the Rust sources and no built library; install it without _lib/ and replay"
{
  python3 -c 'import shutil, sys; [shutil.rmtree(p, ignore_errors=True) for p in sys.argv[1:]]' \
    target/sdist-out python/pyrmathstability/_lib
  python3 -c 'import os, sys; [os.path.exists(p) and os.remove(p) for p in sys.argv[1:]]' \
    python/LICENSE-MIT python/LICENSE-APACHE python/NOTICE
  ( cd python && maturin sdist --out ../target/sdist-out )
  python3 -I - target/sdist-out <<'PYSDIST'
import glob
import sys
import tarfile

found = glob.glob(sys.argv[1] + "/pyrmathstability-*.tar.gz")
if len(found) != 1:
    sys.exit(f"gate: ERROR: expected one source package in {sys.argv[1]}")
with tarfile.open(found[0]) as archive:
    names = archive.getnames()
root = names[0].split("/")[0] + "/"
for need in ("Cargo.toml", "Cargo.lock", "src/lib.rs", "capi/Cargo.toml", "capi/src/lib.rs",
             "python/pyo3/Cargo.toml", "python/pyo3/Cargo.lock", "python/pyo3/src/lib.rs",
             "python/pyo3/src/keep.rs", "LICENSE-MIT", "LICENSE-APACHE"):
    if root + need not in names:
        sys.exit(f"gate: ERROR: the source package lacks {need}")
bad = [n for n in names if n.endswith((".so", ".dylib", ".dll", ".a", ".lib", ".pyd"))]
if bad:
    sys.exit(f"gate: ERROR: the source package holds built files: {bad}")
PYSDIST
  bash tools/python/sdist_install_check.sh target/sdist-out target/python/fixture_results.tsv
  cargo check --offline --locked --no-default-features --features free-threaded \
    --manifest-path "$PYO3_TOML" --target-dir target/pyo3-ft
}

step "Python: maturin wheel build (pyo3 module and ctypes layer), install and replay"
# A missing maturin fails the gate, as a missing tool does (no skip path).
require_tool maturin
{
  # Fresh output folders, so exactly one wheel of this build is found.
  python3 -c 'import shutil, sys; [shutil.rmtree(p, ignore_errors=True) for p in sys.argv[1:]]' \
    target/wheels target/wheel-venv target/wheel-run python/pyrmathstability/_lib
  # The ctypes layer: the C library of capi/ (built above) goes into pyrmathstability/_lib/.
  mkdir -p python/pyrmathstability/_lib
  cp target/release/libricemath_stability_capi.so python/pyrmathstability/_lib/
  for f in LICENSE-MIT LICENSE-APACHE NOTICE; do cp "$f" python/; done
  ( cd python && maturin build --quiet --release --offline --target-dir ../target/pyo3-build --out ../target/wheels )
  set -- target/wheels/pyrmathstability-0.1.2-cp311-abi3-*.whl
  [ "$#" -eq 1 ] && [ -f "$1" ] || fail "expected exactly one pyrmathstability-0.1.2-cp311-abi3-*.whl in target/wheels"
  WHEEL="$1"
  python3 -m zipfile -l "$WHEEL" > target/wheels/contents.txt
  python3 -I - "$WHEEL" <<'PYWHEELNOTICE'
import pathlib
import sys
import zipfile

with zipfile.ZipFile(sys.argv[1]) as wheel:
    names = set(wheel.namelist())
    for filename in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
        matches = [name for name in names if ".dist-info/" in name and name.rsplit("/", 1)[-1] == filename]
        if len(matches) != 1:
            raise SystemExit(f"wheel: expected one dist-info/{filename}, found {matches}")
        if wheel.read(matches[0]) != pathlib.Path(filename).read_bytes():
            raise SystemExit(f"wheel: {filename} differs from the root file")
PYWHEELNOTICE
  grep -q 'pyrmathstability/_native_pyo3\.abi3\.so' target/wheels/contents.txt \
    || fail "wheel $WHEEL holds no pyo3 module pyrmathstability/_native_pyo3.abi3.so"
  grep -q 'pyrmathstability/_lib/libricemath_stability_capi\.so' target/wheels/contents.txt \
    || fail "wheel $WHEEL holds no C library in pyrmathstability/_lib/"
  grep -q 'pyrmathstability/_native\.py' target/wheels/contents.txt \
    || fail "wheel $WHEEL holds no ctypes layer pyrmathstability/_native.py"
  python3 -m venv --system-site-packages target/wheel-venv
  target/wheel-venv/bin/python -m pip install -q --no-deps --no-index "$WHEEL"
  mkdir -p target/wheel-run
  (
    cd target/wheel-run
    unset RICEMATH_STABILITY_LIB RICEMATH_STABILITY_PYO3 PYTHONPATH
    VENV_PY="$OLDPWD/target/wheel-venv/bin/python"
    PYTHONDONTWRITEBYTECODE=1 RICEMATH_STABILITY_RESULTS="$OLDPWD/target/python/fixture_results.tsv" \
      RICEMATH_STABILITY_WHEEL="$OLDPWD/$WHEEL" \
      "$VENV_PY" -m pytest -q -p no:cacheprovider "$OLDPWD/python/tests/test_replay.py" "$OLDPWD/python/tests/test_pyo3_wheel.py"
  )
  echo "wheel: $(basename "$WHEEL") installed; pyo3 module in use; replayed"
}

step "Independent fresh oracle replay through C, Python, wasm, Go and cgo"
python3 -I tools/sverif/fresh_points.py --bindings

PERL_FILES=$(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name 'Makefile.PL' \) | sort)

step "Perl: perl -c and podchecker (perl/)"
for f in $PERL_FILES; do
  perl -Iperl/lib -c "$f"
done
for f in $(find perl -type f -name '*.pm' | sort); do
  if out=$(podchecker -warnings -warnings "$f" 2>&1); then
    if printf '%s\n' "$out" | grep -Eq '^\*\*\* (ERROR|WARNING)'; then
      printf '%s\n' "$out"; exit 1
    fi
  else
    printf '%s\n' "$out"; exit 1
  fi
done

step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
# Check lint exception syntax.
for f in $PERL_FILES; do
  perl -ne '
    if (/\#\#\s*no\s+critic\b/xms &&
        !/\#\#\s*no\s+critic\s+\([A-Za-z][A-Za-z0-9]*(?:::[A-Za-z][A-Za-z0-9]*)+\)\s+--\s+\S/xms) {
      print STDERR "$ARGV:$.: lint exception needs a named policy and reason\n";
      $bad = 1;
    }
    END { exit($bad ? 1 : 0) }
  ' "$f"
done
perlcritic --profile perl/.perlcriticrc $PERL_FILES

step "Perl: perltidy -st shows no change"
for f in $PERL_FILES; do
  perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
done

step "Perl: tests under prove"
cargo build --offline --locked $J --release -p ricemath-stability-capi
mkdir -p target/perl
cargo run --offline --locked $J --quiet -p ricemath-stability-wasm --example fixture_results > target/perl/fixture_results.tsv
RICEMATH_STABILITY_LIB="$PWD/target/release/libricemath_stability_capi.so" RICEMATH_STABILITY_RESULTS="$PWD/target/perl/fixture_results.tsv" prove -I perl/lib -r perl/t

step "Perl: standalone CPAN tarball outside the repository"
PERL_NATIVE="$PWD/target/release/libricemath_stability_capi.so"
case "$(uname -s)" in
  Darwin) PERL_NATIVE="$PWD/target/release/libricemath_stability_capi.dylib" ;;
  MINGW*|MSYS*|CYGWIN*) PERL_NATIVE="$PWD/target/release/ricemath_stability_capi.dll" ;;
esac
PERL_DIST_TMP=$(mktemp -d)
PERL_UNPACK_TMP=$(mktemp -d)
cp -R perl "$PERL_DIST_TMP/perl"
(
  cd "$PERL_DIST_TMP/perl"
  perl Makefile.PL
  make distcheck
  make dist
)
tar -xzf "$PERL_DIST_TMP/perl/Math-RiceMath-Stability-v0.1.2.tar.gz" -C "$PERL_UNPACK_TMP"
(
  cd "$PERL_UNPACK_TMP/Math-RiceMath-Stability-v0.1.2"
  unset RICEMATH_STABILITY_RESULTS
  export RICEMATH_STABILITY_LIB="$PERL_NATIVE"
  perl Makefile.PL
  make test
)

step "MATLAB: generated files match the C header"
python3 -I tools/matlab/gen_mex.py --check
step "MATLAB coverage: each function of the C header has a wrapper and an uncertain row in matlab/ (or a reason); a copy with one function left out is reported"
cargo test --offline --locked $J --test matlab_coverage
step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
python3 -I - <<'PYEX'
import pathlib
import re
for path in pathlib.Path('matlab').rglob('*.m'):
    for line in path.read_text().splitlines():
        if 'mh:ignore_style' in line and not re.search(r'mh:ignore_style\s+--\s+\S', line):
            raise SystemExit(f'{path}: style exception needs a reason')
        if re.search(r'pragma\s+Justify', line) and not re.search(
                r'Justify\(mh_metric,\s*"[^"]+",\s*"[^"\s][^"]*"\);', line):
            raise SystemExit(f'{path}: metric exception needs a reason')
PYEX
mh_style matlab/
mh_lint matlab/
mh_metric --ci matlab/
step "MATLAB: MEX gateway C lint"
M_INC=(-Icapi/include -Imatlab/src -Imatlab/generated -isystem "$(mkoctfile -p OCTINCLUDEDIR)")
gcc -std=c99 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer "${M_INC[@]}" -c matlab/src/mex_core.c -o /dev/null
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 "${M_INC[@]}"
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet -Icapi/include -Imatlab/src -Imatlab/generated -I"$(mkoctfile -p OCTINCLUDEDIR)" matlab/src/mex_core.c
step "MATLAB: mkoctfile --mex build and Octave tests"
cargo build --offline --locked $J --release -p ricemath-stability-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_stability_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_stability_mex.mex
cargo run --offline --locked $J --quiet -p ricemath-stability-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_STABILITY_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"

XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
# Keep the compiler runtime in the binaries rather than requiring a separate MinGW DLL.
XLL_FLAGS="-std=c11 -O2 -static-libgcc -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Icapi/include -Iexcel-xll/src"
step "XLL: capi static library (windows-gnu)"
cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-stability-capi
step "XLL: cross build with -Werror"
mkdir -p target/xll
NATIVE=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-stability-capi --lib --crate-type staticlib -- --print native-static-libs 2>&1)
NATIVE=$(printf '%s\n' "$NATIVE" | sed -n 's/.*native-static-libs: //p' | tail -n 1)
NATIVE=${NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
XLL_LIB="target/$XLL_TARGET/release/libricemath_stability_capi.a"
$XLL_CC $XLL_FLAGS -shared excel-xll/src/xll.c "$XLL_LIB" $NATIVE -o target/xll/ricemath_stability.xll
$XLL_CC $XLL_FLAGS excel-xll/tests/harness.c "$XLL_LIB" $NATIVE -o target/xll/harness.exe
step "XLL: clang-tidy and cppcheck"
# Search MinGW platform headers after Clang's standard and intrinsic headers.
XLL_SYSTEM="$(dirname "$($XLL_CC -print-file-name=libkernel32.a)")/../include"
clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c -- --target=x86_64-w64-mingw32 -std=c11 -Icapi/include -Iexcel-xll/src -idirafter "$XLL_SYSTEM"
cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -D_WIN64 -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c
step "XLL: UDF harness under wine"
cargo run --offline --locked $J --quiet -p ricemath-stability-wasm --example fixture_results > target/xll/fixture_results.tsv
# LoadLibraryW needs a Windows path, independent of the executable's search directory.
XLL_DLL="Z:$PWD/target/xll/ricemath_stability.xll"
XLL_DLL=${XLL_DLL//\//\\}
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe "$XLL_DLL" target/xll/fixture_results.tsv tests/fixtures

JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"; PATH="$JS_TOOLS/node_modules/.bin:$PATH"
excel_t0=$SECONDS
step "Excel: functions.json matches the JSDoc"
step "Ada: no Real'Epsilon attribute (use Real'Model_Epsilon)"
if hits=$(grep -rnE "'Epsilon([^A-Za-z0-9_]|$)" ada/ --include=*.ads --include=*.adb --include=*.gpr --include=*.ada 2>/dev/null); then
  printf "%s\n" "$hits" >&2
  fail "Ada source uses the attribute 'Epsilon; use 'Model_Epsilon (the machine epsilon)"
fi

step "Ada: build with warnings as errors (ada/)"
# The gnatcheck tool is in a folder that is not on the default PATH.
if [ -d "$HOME/.local/opt/gnatcheck/gate-bin" ]; then
  PATH="$HOME/.local/opt/gnatcheck/gate-bin:$PATH"
  export PATH
fi
ada_obj="$PWD/target/ada"
require_gprbuild
RICEMATH_ADA_OBJ="$ada_obj" gprbuild -q -p -P ada/ricemath_stability.gpr
step "Ada: gnatformat --check"
if command -v gnatformat >/dev/null 2>&1; then
  RICEMATH_ADA_OBJ="$ada_obj" gnatformat --check -P ada/ricemath_stability.gpr
else
  fail "MISSING TOOL: gnatformat"
fi
step "Ada: gnatcheck"
# gnatcheck writes its findings to gnatcheck.out in the object folder (Object_Dir of the project) and
# prints nothing with -q. Remove an old file first, so that no earlier finding is printed.
gc_out="$ada_obj/lib/gnatcheck.out"
rm -f "$gc_out"
if command -v gnatcheck >/dev/null 2>&1; then
  if ! RICEMATH_ADA_OBJ="$ada_obj" gnatcheck -q -P ada/ricemath_stability.gpr -rules -from="$PWD/ada/gnatcheck.rules"; then
    gc_findings=""
    if [ -f "$gc_out" ]; then
      gc_findings=$(grep -E '^[^[:space:]]+\.(ads|adb|ada):[0-9]+:[0-9]+:' "$gc_out" || true)
    fi
    if [ -n "$gc_findings" ]; then
      printf '%s\n' "$gc_findings" >&2
    else
      echo "gnatcheck: no finding with a file, line and column was found; the file looked for is $gc_out" >&2
      if [ -f "$gc_out" ]; then cat "$gc_out" >&2; else echo "gnatcheck: the file $gc_out does not exist" >&2; fi
    fi
    fail "gnatcheck reported rule violations (the findings are printed above)"
  fi
else
  fail "MISSING TOOL: gnatcheck"
fi
step "Ada: gnatprove level 2, silver (8 jobs)"
if command -v gnatprove >/dev/null 2>&1; then
  RICEMATH_ADA_OBJ="$ada_obj" gnatprove -P ada/ricemath_stability.gpr --level=2 --mode=silver --report=fail -j8
else
  fail "MISSING TOOL: gnatprove"
fi
step "Ada: AUnit tests for Float and Long_Float"
require_gprbuild
if [ ! -f /usr/share/gpr/aunit.gpr ]; then
  fail "MISSING TOOL: AUnit"
fi
GPR_PROJECT_PATH="/usr/share/gpr${GPR_PROJECT_PATH:+:$GPR_PROJECT_PATH}" RICEMATH_ADA_OBJ="$ada_obj" gprbuild -q -p -P ada/tests/ricemath_stability_tests.gpr
"$ada_obj/tests/run_tests" | tee "$ada_obj/tests/run.out"
grep -q 'Failed Assertions: 0' "$ada_obj/tests/run.out"
grep -q 'Unexpected Errors: 0' "$ada_obj/tests/run.out"
step "Ada: uncertain overloads against the reference table"
require_gprbuild
RICEMATH_ADA_OBJ="$ada_obj" gprbuild -q -p -P ada/tests/ricemath_stability_uncertain.gpr
"$ada_obj/uncertain/uncertain_check" tests/data/uncertain_reference.tsv | tee "$ada_obj/uncertain/run.out"
grep -q '^UNCERTAIN OK$' "$ada_obj/uncertain/run.out"
if [ -f excel/tools/addin.mjs ]; then node excel/tools/addin.mjs functions-json --check; else echo "no excel/tools/addin.mjs yet: nothing to check"; fi
step "Excel: tsc --strict --noEmit"
require_tool tsc
tsc -p excel/tsconfig.json --noEmit
[ -d "$JS_TOOLS/node_modules/@types/node" ] || fail "MISSING TOOL: Node module @types/node"
tsc --noEmit --strict --target es2023 --module nodenext --lib es2023 --erasableSyntaxOnly --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess --skipLibCheck --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts
step "Excel: eslint (typescript-eslint strict) and prettier --check"
require_tool eslint
require_tool prettier
[ -d "$JS_TOOLS/node_modules/typescript-eslint" ] || fail "MISSING TOOL: Node module typescript-eslint"
eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
prettier --config excel/package.json --check excel
if grep -rnE 'eslint-disable' excel --include='*.ts' --include='*.mjs' | grep -vE 'eslint-disable-next-line [@A-Za-z0-9/_-]+ -- .+'; then
  fail "eslint-disable without a rule and ' -- <reason>' in excel/"
fi
step "Excel: manifest check"
if [ -f excel/manifest.xml ]; then node excel/tools/addin.mjs check-manifest; else echo "no excel/manifest.xml yet: nothing to check"; fi
step "Excel: custom functions under Node over the wasm module"
require_tool node
RICEMATH_STABILITY_WASM="$PWD/target/wasm/ricemath_stability_wasm.wasm" RICEMATH_STABILITY_RESULTS="$PWD/target/wasm/fixture_results.tsv" node --experimental-strip-types --test excel/tests/*.test.ts
step "Excel: add-in build"
if [ -f excel/tools/addin.mjs ]; then node excel/tools/addin.mjs build target/excel/dist; else echo "no excel/tools/addin.mjs yet: nothing to build"; fi
printf 'Excel steps: %s s\n' "$((SECONDS - excel_t0))"
step "Kotlin package tests"
if [ -f kotlin/gate.sh ]; then bash kotlin/gate.sh; else echo "Kotlin: no kotlin/gate.sh, the package is in preparation"; fi
step "PHP package tests"
if [ -f php/gate.sh ]; then bash php/gate.sh; else echo "PHP: no php/gate.sh, the package is in preparation"; fi
step "Swift package tests"
if [ -f swift/gate.sh ]; then bash swift/gate.sh; else echo "Swift: no swift/gate.sh, the package is in preparation"; fi
step "Visual Basic package tests"
if [ -f vb/gate.sh ]; then bash vb/gate.sh; else echo "Visual Basic: no vb/gate.sh, the package is in preparation"; fi

# A step of a task is a file of its own: tools/gate.d/NN-WRITER.sh, in the order of the numbers. It runs in a shell of its own.
for part in tools/gate.d/[0-9][0-9]-*.sh; do
    [ -f "$part" ] || continue
    (. "./$part")
done
step "user pages: function sections, plain words, languages line, footer, banned text (standard-library check)"
python3 -I tools/check_pages.py --self-test
python3 -I tools/check_pages.py
step "worked examples: run Python blocks and compare printed results"
python3 -I tools/document_examples.py

printf '\nGATE GREEN\n'
