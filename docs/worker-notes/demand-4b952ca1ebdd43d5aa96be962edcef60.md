Start: read AGENTS.md, check wasm/ for existing uncertain exports and JS bindings; then add overloads/docs.
Plan: wasm export rm_stability_wasm_propagate calls capi *_propagate fns via pointers; JS wrapper detects records after numeric path; d.ts overloads; docs.
done: wasm propagate export, stability.js propagate path, d.ts overloads. next: build, JS test, docs
added wasm/tests/uncertain.mjs + gate line; next docs then gate
