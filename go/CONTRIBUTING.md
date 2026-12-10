# Contributing

The Go code is a port. Behaviour comes from the Rust crate and from `spec/` of this repository. Start a change there.

## Test

- Run `go test ./...` in this folder.
- Run `tools/gate.sh` in the repository root to check everything.

## Format and lint

The gate runs `gofumpt`, `goimports`, `go vet`, `staticcheck` and `golangci-lint`. The settings of `golangci-lint` are in [.golangci.yml](.golangci.yml).

## Fixtures

The files in `testdata/fixtures` are copies of `tests/fixtures`. The gate checks this. Do not edit them by hand.

## Problems

Report problems at https://github.com/ricemath/ricemath-stability/issues.
