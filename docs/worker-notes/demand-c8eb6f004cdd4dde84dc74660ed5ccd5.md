Review the reported FURB109 finding in the existing WASM forms generator.
Replace the membership list with a tuple without changing generated behavior.
Run focused generator, lint and WASM checks through the available test runner; leave the full gate to merge tests.
Changed the generator membership list to a tuple; generated-file check, Ruff, Refurb, rustfmt, lint standard check, workspace Clippy and all three mw-test number-form tests passed.
The argument-taking replay/type-check scripts could not run through mw-test: it routed their arguments to cargo test, which rejected them. Full gate remains assigned to merge tests.
Finished the requested post-check fix; no generated binding or fixture behavior changed.
