package main

import (
	"fmt"

	beams "ricemath.com/beams"
)

func main() {
	b, err := beams.NewSimpleEndMoments[float64](4, 3, 1)
	if err != nil {
		panic(err)
	}
	fmt.Println(b.Reactions())
}
