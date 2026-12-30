# Install

## Requirements

- Go 1.24 or later (the `go` line of go.mod).
- No C compiler.

## Install

```sh
go get ricemath.com/beams@latest
```

To use a fixed version, write `@v0.1.1`:

```sh
go get ricemath.com/beams@v0.1.1
```

Import the package:

```go
import "ricemath.com/beams"
```

## Check

```go
package main

import (
	"fmt"

	"ricemath.com/beams"
)

func main() {
	r, _ := beams.InfluenceReactionA[float64](1, 0)
	fmt.Println(r, beams.Version)
}
```

Run `go run .`. The first number is 1.

## GOPROXY=direct

With `GOPROXY=direct`, use Go 1.25 or later. The go-import page of ricemath.com names the go/ folder of the repository. Go reads that from version 1.25.

## Offline builds

Run `go mod vendor` in your module. Then build with `go build -mod=vendor`.

## Work from a clone

```sh
git clone https://github.com/ricemath/ricemath-beams
cd ricemath-beams/go
go test ./...
```

The tests of the repository run only in a clone.

## For maintainers

The folder cgo holds the optional package `ricemath.com/beams/cgo`. It needs cgo and the C library of the repository. Build it with the tag `ricemath_capi`.
