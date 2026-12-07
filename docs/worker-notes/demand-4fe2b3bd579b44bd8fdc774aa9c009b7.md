# Worker notes demand-4fe2b3bd579b44bd8fdc774aa9c009b7

Plan: make wasm/js an npm package @ricemath/stability: package.json (files, version, publishConfig),
load() with no argument reads the packaged stability.wasm, wasm/build-npm.sh builds and copies the
module and the licence files, .gitignore entries, README, npm.yml trusted publishing workflow, and the
test wasm/tests/package.mjs. Why: owner order 2026-12-07 (low priority row).
