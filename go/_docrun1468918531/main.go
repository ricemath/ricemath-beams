package main

import (
	"fmt"

	beams "ricemath.com/beams"
)

func main() {
	b, err := beams.NewOverhangUniform[float64](4, 1, 5)
	if err != nil {
		panic(err)
	}
	fmt.Println(b.Reactions())
}
