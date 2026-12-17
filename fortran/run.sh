#!/usr/bin/env bash
# Build the C library, then run fpm with it: fortran/run.sh test
# or: fortran/run.sh run --example column
set -euo pipefail
export PATH="$PATH:$HOME/.local/rlang/bin"
cd "$(dirname "$0")"
cargo build --offline --locked --release -p ricemath-stability-capi
lib="$PWD/../target/release"
export LD_LIBRARY_PATH="$lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
fpm "$@" --flag "-std=f2018 -Wall -Wextra -Wno-compare-reals -Werror" --link-flag "-L$lib"
