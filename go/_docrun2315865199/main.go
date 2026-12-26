package main

import (
	"errors"
	"fmt"

	beams "ricemath.com/beams"
)

func main() {
	_, err := beams.InfluenceReactionA[float64](0, 0)
	fmt.Println(errors.Is(err, beams.ErrInvalidInput))
	var bad *beams.InvalidInputError
	if errors.As(err, &bad) {
		fmt.Println(bad.Name, "-", bad.Reason)
	}
	fmt.Println(err)
}