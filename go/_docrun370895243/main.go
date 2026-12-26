package main

import (
	"fmt"

	beams "ricemath.com/beams"
)

func main() {
	b, err := beams.NewCantileverPoint[float64](3, 3, 10)
	if err != nil {
		panic(err)
	}
	fmt.Println(b.Reactions())
}
