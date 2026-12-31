# Lint script

- tools/lint.sh lints the languages other than Rust and Python; with no argument it takes only the languages that the branch changed, and the gate runs it with `--all`. tests/lint_script.rs tests it with a false linter.
