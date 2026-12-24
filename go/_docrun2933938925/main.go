package main

import (
	"fmt"

	beams "ricemath.com/beams"
)

func main() {
	b, err := beams.NewSimplePartialUniform[float64](6, 1, 4, 5)
	if err != nil {
		panic(err)
	}
	fmt.Println(b.Reactions())
}
