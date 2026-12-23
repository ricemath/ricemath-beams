package beams

import (
	"errors"
	"math"
	"strings"
	"testing"
)

func TestUncertainReaction(t *testing.T) {
	r, err := InfluenceReactionAPropagate([]float64{4, 1}, []float64{0.1, 0.2}, nil)
	if err != nil {
		t.Fatal(err)
	}
	if r.Gradient[0] != 0.0625 || r.Gradient[1] != -0.25 {
		t.Fatal(r)
	}
	p, perr := InfluenceReactionA(4.0, 1.0)
	if perr != nil {
		t.Fatal(perr)
	}
	if math.Float64bits(r.Value) != math.Float64bits(p) {
		t.Fatal(r)
	}
	r, err = InfluenceReactionAU(Measured[float64]{4, 0}, Measured[float64]{0.1, 0.1})
	if err != nil || r.Warning == nil || !r.Warning.Contains("load_x") || !strings.Contains(r.String(), "near_limit") {
		t.Fatal(r, err)
	}
	for _, bad := range []float64{-1, math.NaN(), math.Inf(1)} {
		_, err = InfluenceReactionAU(Measured[float64]{4, bad}, Measured[float64]{1, 0})
		var invalid *InvalidInputError
		if !errors.As(err, &invalid) || invalid.Name != "std_dev" {
			t.Fatal(err)
		}
	}
}
