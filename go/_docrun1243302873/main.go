package main

import (
	"fmt"

	beams "ricemath.com/beams"
)

func main() {
	b, err := beams.NewSimpleTriangular[float64](6, 5)
	if err != nil {
		panic(err)
	}
	fmt.Println(b.Reactions())
}
