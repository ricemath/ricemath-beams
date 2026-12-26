package main

import (
	"fmt"

	beams "ricemath.com/beams"
)

func main() {
	b, err := beams.NewSimpleCouple[float64](4, 1, 8)
	if err != nil {
		panic(err)
	}
	fmt.Println(b.Reactions())
}
