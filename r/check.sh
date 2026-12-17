#!/usr/bin/env bash
# Build, install and test the R package. Needs the C library built (cargo build --release -p
# ricemath-stability-capi) and, for the replay, RICEMATH_STABILITY_RESULTS (see tools/gate.sh).
set -euo pipefail
export PATH="$HOME/.local/rlang/bin:$PATH"
cd "$(dirname "$0")/.."
LIB="$PWD/target/r/lib"
mkdir -p "$LIB"
R CMD INSTALL --no-docs --library="$LIB" r
export R_LIBS="$LIB"
export RICEMATH_STABILITY_LIB="${RICEMATH_STABILITY_LIB:-$PWD/target/release/libricemath_stability_capi.so}"
(cd r/tests && Rscript testthat.R)
Rscript -e 'for (f in list.files("r/man", full.names = TRUE)) if (length(tools::checkRd(f))) stop(paste("Rd problem", f))'
