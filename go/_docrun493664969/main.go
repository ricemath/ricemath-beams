package main

import (
	"fmt"

	beams "ricemath.com/beams"
)

func main() {
	loads := []beams.Load[float64]{beams.NewPointLoad[float64](2, 10)}
	b, err := beams.NewLoadedBeam[float64](4, beams.SupportsSimpleSimple, loads)
	if err != nil {
		panic(err)
	}
	fmt.Println(b.Reactions())
}
