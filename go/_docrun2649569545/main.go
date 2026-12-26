package main

import (
	"fmt"

	beams "ricemath.com/beams"
)

func main() {
	b, err := beams.NewOverhangPoint[float64](4, 1, 10)
	if err != nil {
		panic(err)
	}
	fmt.Println(b.Reactions())
}
