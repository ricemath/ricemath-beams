package main

import (
	"fmt"

	beams "ricemath.com/beams"
)

func main() {
	b, err := beams.NewSimpleUniform[float64](6, 10)
	if err != nil {
		panic(err)
	}
	fmt.Println(beams.SearchExtremes[float64](b, 210e6, 8e-5, nil))
}
