# Source register

Every public function shows where its method comes from and how it works inside. The register is
checked by `python3 -I tools/bibliography.py --check` (in `tools/gate.sh`); `--write` makes the
generated files. Never edit a generated file by hand.

Files written by hand:

- `works.toml`: one table for each work, `[brent1973]` (first author and year). Keys: `kind` (paper,
  book, standard, report, dataset, web, code), `authors`, `title`, `year`, and when they exist
  `container`, `volume`, `issue`, `pages`, `publisher`, `edition`, `doi`, `url`; `checked` = where the
  data were checked and the date, or `"no"`. A year that no source gives is `"missing"`.
- `functions.toml`: one table for each public function, `["name"]` or `["Type::method"]`;
  `["Type::*"]` covers the plain accessors of a type. Keys: `kind`, `method` =
  `docs/methods/<module>.md#<heading>`, `refs` = list of `{work, locator, read, via, role}`, `note`.
  `read` is `direct`, `via` (then `via` is the key of the work that was read) or `none`. `role` is
  formula, algorithm, constants, range or see-also. `kind` is published, textbook, derived, definition,
  algorithm, constants or same-as (a bulk, `_u`, `_propagate` or typed form; `of` is the plain
  function; no refs).
- `docs/methods/<module>.md`: one section for each function that is not same-as: what it calculates,
  the equation, the steps that the code does, the valid range and errors, and the derivation or source.
  The heading is the function name; the anchor drops `:` and `*`.
- `docs/missing-citations.txt`: `name<TAB>reason`, one line for each function that is not complete.
  `first-gaps.txt` holds the names at the start; it only gets shorter.

A function is complete when it is: `definition` (a section line that starts with `**Definition.**`) or
`derived` (a line that starts with `**Derivation.**`, a full derivation from stated starting
equations); or another kind with a ref that has a locator and `read` direct or via; or same-as a
complete function. Fitted coefficients cannot be derived.

Rules: write what the code does. Never invent a reference, page or equation. A work that nobody read has
`read: none` and `locator: "missing"`; its function stays in the gap list unless a full derivation makes
it `derived` (then the work is see-also). A spec citation of a publication has `work: <key>`, and its
`read` may not say more than the register. Owner decision of 2026-12-25 (AGENTS.md section 1): only open
sources are read; a function whose only source is a paid standard stays a gap with the reason "only a
paid standard; closed by the owner's decision of 2026-12-25" (none in the first modules).

Written by `--write`: `works.bib`, `docs/pages/bibliography.md`, the `# References` part of each
rustdoc, the Sources line of each function in `docs/pages/functions.md`, and the count line in
`README.md`. The scope (the modules) is the list `MODULES` in `tools/bibliography.py`; add a module
there with its entries.
