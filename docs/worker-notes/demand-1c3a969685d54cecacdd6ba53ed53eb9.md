This attempt fixes post-check findings in the fixed-ended beam-column oracle generator.
Read repository scope and provenance before editing; preserve the established implementation and data.
Check Python diagnostics, run focused Rust tests, and finish with the declared project gate.
Focused Rust tests pass. Replaced unavailable static oracle imports using the adjacent generator pattern, resolved finfo typing, and scoped precision with workdps; checking static tools and regeneration next.
Pyright reports zero diagnostics; Vulture and Ruff pass. Both generated datasets reproduce byte-for-byte with independent O/S agreement checks; focused Rust tests pass and the full gate ends GATE GREEN. Work is complete.
