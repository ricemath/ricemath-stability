Fix the reported Python part 2 typing findings within the authorized binding files.
Read repository rules and inspect the affected test and public type declarations.
Run focused Python checks and the repository gate; record outcomes here.
Reproduced the nine Pyright findings; narrowed plate results with isinstance and test frozen fields through setattr.
All 130 Python tests passed; adjusted export inspection to vars(module) because the exports are generated dynamically.
Ruff check/format, Pyright and Refurb now pass; gate has passed Rust and C checks and is running Go checks.
Gate stopped at Go Staticcheck because its default cache is read-only; rerunning with tool caches under target/.
Complete: Pyright reports zero errors, Refurb exits zero, Ruff check/format pass, and all 130 Python tests pass.
Full gate exits zero and ends GATE GREEN with writable tool caches; optional uninstalled Rust targets report SKIPPED.
