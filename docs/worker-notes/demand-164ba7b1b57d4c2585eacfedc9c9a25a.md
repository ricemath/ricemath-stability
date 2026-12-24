Plan: check review findings (ruff baseline D401 for tools/gen_capi_propagate.py; C lint null-deref in capi/tests/c/propagate.c), fix, commit.
Found: gcc null-deref fixed via find() that exits; clang-tidy/cppcheck still flag propagate.c (braces, isolate decl, complexity, memcmp double). Rewriting propagate.c.
