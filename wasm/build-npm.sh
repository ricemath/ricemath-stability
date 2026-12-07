#!/usr/bin/env bash
# Build the npm package folder wasm/js/: the wasm32-unknown-unknown module as stability.wasm and the
# licence files of the repository root. The copied files are git-ignored. Nothing is published here.
# Extra arguments go to cargo build (for example --offline --locked).
set -euo pipefail
ROOT=$(cd "$(dirname "$0")/.." && pwd)
cd "$ROOT"
cargo build --release --target wasm32-unknown-unknown --manifest-path wasm/Cargo.toml "$@"
TARGET_DIR=${CARGO_TARGET_DIR:-$ROOT/target}
cp "$TARGET_DIR/wasm32-unknown-unknown/release/ricemath_stability_wasm.wasm" wasm/js/stability.wasm
for f in LICENSE-MIT LICENSE-APACHE NOTICE; do
  cp "$f" "wasm/js/$f"
done
echo "build-npm: wasm/js/stability.wasm ($(wc -c < wasm/js/stability.wasm) bytes) and licence files ready"
