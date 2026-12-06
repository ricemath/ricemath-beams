package beams

import (
	"errors"
	"math"
	"testing"
)

// Given invalid inputs, when searched, then errors.As identifies the first invalid argument.
func TestSearchExtremesRejectsBadInputs(t *testing.T) {
	b, err := NewSimplePoint(10.0, 4, 3)
	if err != nil {
		t.Fatal(err)
	}
	for _, c := range [][4]float64{{0, 0, -1, 0}, {1, math.NaN(), -1, 1}, {1, 1, math.NaN(), 2}, {1, 1, -0.5, 2}, {1, 1, 10.5, 2}} {
		_, err := SearchExtremes[float64](b, c[0], c[1], []float64{c[2]})
		var input *InvalidInputError
		if !errors.As(err, &input) || input.Name != []string{"e", "i", "couples"}[int(c[3])] {
			t.Fatal(err, c)
		}
	}
}
