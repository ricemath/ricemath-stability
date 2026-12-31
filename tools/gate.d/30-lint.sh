# Lint of the languages other than Rust and Python, with one script (a missing tool is an error).
step "lint: sh tools/lint.sh --all"
sh tools/lint.sh --all
