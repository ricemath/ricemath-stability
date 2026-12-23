Fix the reported uncertainty-scope generator type and style findings.
Preserve the plain API pins and generated numerical scope content.
Run focused API tests, regenerate the scope page, and run the repository gate.
Reproduced all reported failures; corrected callback types, dynamic numeric annotations, nested names, tuple iteration and scoped precision. Focused Rust tests pass (5 tests, 0.08 s); checking regeneration and gate next.
All reported tools now pass: pyright, vulture, refurb and repository-configured ruff check/format. Regenerated uncertainty page is unchanged; full gate is running.
