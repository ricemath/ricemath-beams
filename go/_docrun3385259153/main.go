package main

import (
	"fmt"

	beams "ricemath.com/beams"
)

func main() {
	fmt.Println(beams.MovingMaxMoment[float64](20, []float64{10, 10}, []float64{2}))
}
