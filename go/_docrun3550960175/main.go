package main

import (
	"fmt"

	beams "ricemath.com/beams"
)

func main() {
	fmt.Println(beams.ContinuousSpanEnds([]beams.SpanLoad[float64]{{Length: 3, W: 2}, {Length: 3, W: 2}}))
}
