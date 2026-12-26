package main

import (
	"fmt"

	beams "ricemath.com/beams"
)

func main() {
	b, err := beams.NewCantileverPartialUniform[float64](4, 1, 3, 5)
	if err != nil {
		panic(err)
	}
	fmt.Println(b.Reactions())
}
