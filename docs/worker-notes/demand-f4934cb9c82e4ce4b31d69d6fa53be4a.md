Implement the second Python binding group using the existing ctypes table and factory.
Keep changes to the four task files, plus this required worker record.
Start with failing parameterized tests, verify Rust core bit patterns, and run the Python checks and full gate.
Keep the library API, fixtures, and shared tooling unchanged.
The native table already declares all 16 functions; wrappers currently filter them out. Plate pairs need a dedicated immutable k/m result type. Building the C library and native Rust reference runner before writing the failing tests.
