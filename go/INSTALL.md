# Install

## Requirements

- Go 1.24 or later (the `go` line of [go.mod](go.mod)).
- No C compiler.

## Install the module

```sh
go get ricemath.com/stability@latest
```

To fix a version, use `@v0.1.1`.

Import the package:

```go
import "ricemath.com/stability"
```

## Check

```go
package main

import (
	"fmt"

	"ricemath.com/stability"
)

func main() {
	load, _ := stability.EulerLoad(200e9, 8e-6, 4.0)
	fmt.Println(load)
}
```

## Direct proxy

With `GOPROXY=direct`, use Go 1.25 or later. The ricemath.com go-import page names the go/ folder of the repository. Go reads this from version 1.25.

## Offline builds

Run `go mod vendor` while you have network access. Then build with `-mod=vendor`.

## Work from a clone

```sh
git clone https://github.com/ricemath/ricemath-stability
cd ricemath-stability/go
go test ./...
```

Some tests read files of the repository. They run only in a clone.

## For maintainers

The folder `cgo` holds the optional cgo package. It needs a C compiler and the build tag `ricemath_capi`. See https://github.com/ricemath/ricemath-stability/blob/HEAD/docs/go.md.
