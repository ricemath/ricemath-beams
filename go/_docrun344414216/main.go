package main

import (
	"fmt"

	beams "ricemath.com/beams"
)

func main() {
	b, err := beams.NewCantileverEndCouple[float64](3, 6)
	if err != nil {
		panic(err)
	}
	fmt.Println(b.Reactions())
}
