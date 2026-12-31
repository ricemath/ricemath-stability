# Lint of the languages other than Rust and Python, with one script (missing tool is an error).
step "lint: sh tools/lint.sh --all"
sh tools/lint.sh --all
step "lint: script test with a temporary git repository"
cargo test --test lint_script
