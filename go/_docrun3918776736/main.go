package main

import (
	"fmt"

	beams "ricemath.com/beams"
)

func main() {
	fmt.Println(beams.InfluenceMoment[float64](6, 3, 2))
}
