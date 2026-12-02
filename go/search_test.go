package beams

import (
	"math"
	"testing"
)

// Given invalid search inputs, when searched, then errors.As identifies Rust's first invalid argument.
func TestSearchExtremesRejectsBadInputs(t *testing.T) {
	b, _ := NewSimplePoint(10.0, 4, 3)
	for _, tc := range []struct {
		e, i    float64
		couples []float64
		name    string
	}{
		{0, 0, []float64{-1}, "e"}, {1, math.NaN(), []float64{-1}, "i"},
		{1, 1, []float64{math.NaN()}, "couples"}, {1, 1, []float64{-0.5}, "couples"}, {1, 1, []float64{10.5}, "couples"},
	} {
		_, err := SearchExtremes[float64](b, tc.e, tc.i, tc.couples)
		requireInput(t, err, tc.name)
	}
}
