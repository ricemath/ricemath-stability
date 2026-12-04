Implement the second Python binding group using the existing ctypes table and factory.
Keep changes to the four task files, plus this required worker record.
Start with failing parameterized tests, verify Rust core bit patterns, and run the Python checks and full gate.
Keep the library API, fixtures, and shared tooling unchanged.
The native table already declares all 16 functions; wrappers currently filter them out. Plate pairs need a dedicated immutable k/m result type. Building the C library and native Rust reference runner before writing the failing tests.
- 2026-12-04T06:16:29Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/worker-notes/demand-f4934cb9c82e4ce4b31d69d6fa53be4a.md.
