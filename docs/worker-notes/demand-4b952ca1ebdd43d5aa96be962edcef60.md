Start: read AGENTS.md, check wasm/ for existing uncertain exports and JS bindings; then add overloads/docs.
Plan: wasm export rm_stability_wasm_propagate calls capi *_propagate fns via pointers; JS wrapper detects records after numeric path; d.ts overloads; docs.
done: wasm propagate export, stability.js propagate path, d.ts overloads. next: build, JS test, docs
added wasm/tests/uncertain.mjs + gate line; next docs then gate
- 2026-12-24T12:30:41Z launcher: no commit for 60 s; 253 s elapsed. Files changed so far: docs/wasm.md, docs/worker-notes/demand-4b952ca1ebdd43d5aa96be962edcef60.md, tools/gate.sh, wasm/js/README.md, wasm/js/stability.d.ts, wasm/js/stability.js, wasm/src/lib.rs, wasm/tests/readme.mjs, wasm/tests/uncertain.mjs.
docs written; gate running (bg) after clippy fix
- 2026-12-24T12:32:43Z launcher: no commit for 60 s; 375 s elapsed. Files changed so far: docs/wasm.md, docs/worker-notes/demand-4b952ca1ebdd43d5aa96be962edcef60.md, tools/gate.sh, wasm/js/README.md, wasm/js/stability.d.ts, wasm/js/stability.js, wasm/src/lib.rs, wasm/tests/readme.mjs, wasm/tests/uncertain.mjs.
- 2026-12-24T12:33:45Z launcher: no commit for 60 s; 437 s elapsed. Files changed so far: docs/wasm.md, docs/worker-notes/demand-4b952ca1ebdd43d5aa96be962edcef60.md, tools/gate.sh, wasm/js/README.md, wasm/js/stability.d.ts, wasm/js/stability.js, wasm/src/lib.rs, wasm/tests/readme.mjs, wasm/tests/uncertain.mjs.
