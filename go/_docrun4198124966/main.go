package main

import (
	"fmt"

	beams "ricemath.com/beams"
)

func main() {
	b, err := beams.NewProppedPoint[float64](4, 2, 10)
	if err != nil {
		panic(err)
	}
	fmt.Println(b.Reactions())
}
