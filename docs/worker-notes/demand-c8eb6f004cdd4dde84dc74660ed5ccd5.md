Implement STAB-NUMBER-FORMS-WASM using the existing binding generator and number-form registry.
Preserve plain APIs and fixtures; generate f32 and bigint/ratio forms with declarations.
Add focused coverage and boundary tests, document number types, and run permitted focused checks.
The whole gate is reserved for merge tests by the run instructions.

Initial test exposed missing WASM build; added the shared runtime and registry generator, building the module for focused tests.

All 40 binding example/coverage and bigint boundary tests pass; fixing declaration-check inheritance and running native fixture replay and lints.

Native replay passes all 3119 fixture rows bit-for-bit; clippy, TypeScript, ruff and lint-baseline checks pass. Package tests need a writable temporary npm cache; corrected the README declaration parser for inherited forms.

Packaged npm and README tests pass (13 tests); 120 precision members match declarations, and generated-file drift and diff-whitespace checks pass. Whole gate remains reserved for merge tests.

Complete: generated 80 forms, declarations, package inclusion, documentation and focused tests. All 21 focused Node tests pass, 3119 fixture rows match bits, all requested lint commands pass; whole gate is left to merge tests as required.
