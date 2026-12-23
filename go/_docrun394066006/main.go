package main

import (
	"fmt"

	beams "ricemath.com/beams"
)

func main() {
	fmt.Println(beams.MovingMaxMomentAt[float64](20, 5, []float64{10, 10}, []float64{2}))
}
