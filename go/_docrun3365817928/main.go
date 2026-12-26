package main

import (
	"fmt"

	beams "ricemath.com/beams"
)

func main() {
	b, err := beams.NewFixedPoint[float64](4, 2, 10)
	if err != nil {
		panic(err)
	}
	fmt.Println(b.Reactions())
}
