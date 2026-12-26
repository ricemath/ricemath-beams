package main

import (
	"fmt"

	beams "ricemath.com/beams"
)

func main() {
	reaction, err := beams.InfluenceReactionA[float64](1, 0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("reaction A %.10g\n", reaction)
}