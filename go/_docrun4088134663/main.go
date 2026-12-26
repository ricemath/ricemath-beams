package main

import (
	"fmt"

	beams "ricemath.com/beams"
)

func main() {
	b, err := beams.NewSimpleUniform[float64](4, 5)
	if err != nil {
		panic(err)
	}
	fmt.Println(b.At(2, 210e6, 8e-5))
}
