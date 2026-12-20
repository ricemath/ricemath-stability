Read PLAN.md, AGENTS.md, and provenance rules before checking release metadata.
The base still has 0.1.1 and the root publish guard, so the requested work is needed.
Apply only the enumerated release edits, preserving historical versions and other publish guards.
Run focused release checks and the declared gate; record results here as required by the session.
Applied all 33 version edits and removed only the root guard; focused metadata/scope assertions and git diff --check pass. The declared gate is running.
Reviewed the release diff against original base b33dfd2f; automated reverse-diff audit needs narrower replacements because it also rewrites an unchanged version substring. Gate remains in progress.
