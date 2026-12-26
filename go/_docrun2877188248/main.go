package main

import (
	"fmt"

	beams "ricemath.com/beams"
)

func main() {
	b, err := beams.NewCantileverUniform[float64](3, 5)
	if err != nil {
		panic(err)
	}
	fmt.Println(b.Reactions())
}
