Implement STAB-NUMBER-FORMS-WASM using the existing binding generator and number-form registry.
Preserve plain APIs and fixtures; generate f32 and bigint/ratio forms with declarations.
Add focused coverage and boundary tests, document number types, and run permitted focused checks.
The whole gate is reserved for merge tests by the run instructions.

Initial test exposed missing WASM build; added the shared runtime and registry generator, building the module for focused tests.

All 40 binding example/coverage and bigint boundary tests pass; fixing declaration-check inheritance and running native fixture replay and lints.

Native replay passes all 3119 fixture rows bit-for-bit; clippy, TypeScript, ruff and lint-baseline checks pass. Package tests need a writable temporary npm cache; corrected the README declaration parser for inherited forms.
