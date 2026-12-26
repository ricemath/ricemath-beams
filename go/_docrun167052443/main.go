package main

import (
	"fmt"

	beams "ricemath.com/beams"
)

func main() {
	fmt.Println(beams.ContinuousAt([]beams.SpanLoad[float64]{{Length: 3, W: 2}, {Length: 3, W: 2}}, 0, 1.5, 210e6, 8e-5))
}
