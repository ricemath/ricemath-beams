package beams

import (
	"math"
	"testing"
)

func endCoupleOf[T Float](c []T) (CantileverEndCouple[T], error) {
	return NewCantileverEndCouple(c[0], c[1])
}

// Given generated fixtures, when replayed, then both precisions meet route O and equilibrium.
func TestCantileverEndCoupleReplay(t *testing.T) {
	rowReplay(t, "cantilever_end_couple", endCoupleOf[float64], [4][2]int{{6, 6}, {12, 0}, {141, 9}, {14, 2}})
	rowReplay(t, "cantilever_end_couple", endCoupleOf[float32], [4][2]int{{6, 6}, {12, 0}, {140, 9}, {14, 2}})
}

func rowDerivative(t *testing.T, b Beam[float64], xs []float64) {
	t.Helper()
	root, err := b.At(0, 3, 0.5)
	root = must(t, root, err)
	tip, err := b.At(8, 3, 0.5)
	tip = must(t, tip, err)
	scale, h := math.Max(math.Abs(root.Shear), math.Abs(tip.Shear)), 8.0/1024
	for _, x := range xs {
		lo, err := b.At(x-h, 3, 0.5)
		lo = must(t, lo, err)
		hi, err := b.At(x+h, 3, 0.5)
		hi = must(t, hi, err)
		mid, err := b.At(x, 3, 0.5)
		mid = must(t, mid, err)
		if math.Abs((hi.Moment-lo.Moment)/(2*h)-mid.Shear) > 1e-5*scale {
			t.Fatal("dM/dx", x)
		}
	}
}

func rowScaling[T Float](t *testing.T, b, twice Beam[T], fixed bool) {
	t.Helper()
	r, err := b.Reactions()
	if err != nil {
		t.Fatal(err)
	}
	s, err := twice.Reactions()
	if err != nil {
		t.Fatal(err)
	}
	if s != (Reactions[T]{2 * r.ForceA, 2 * r.ForceB, 2 * r.MomentA, 2 * r.MomentB}) {
		t.Fatal("reaction scaling")
	}
	for _, x := range []T{0, 0.5, 1, 1.5, 2, 3, 4, 5.25, 6, 7, 7.5, 8} {
		a, err := b.At(x, 3, 0.5)
		if err != nil {
			t.Fatal(err)
		}
		c, err := twice.At(x, 3, 0.5)
		if err != nil {
			t.Fatal(err)
		}
		if c != (Response[T]{2 * a.Shear, 2 * a.Moment, 2 * a.Slope, 2 * a.Deflection}) {
			t.Fatal("response scaling", x)
		}
		if (x == 0 || fixed && x == 8) && (a.Slope != 0 || a.Deflection != 0) {
			t.Fatal("fixed boundary", x, a)
		}
	}
}

// Given an end couple, when differentiated and doubled, then shear is zero and root is fixed.
func TestCantileverEndCoupleProperties(t *testing.T) {
	b, _ := NewCantileverEndCouple(8.0, 7)
	rowDerivative(t, b, []float64{0.5, 1.5, 3, 5.25, 7.5})
	coupleProperties[float64](t)
	coupleProperties[float32](t)
}

func coupleProperties[T Float](t *testing.T) {
	t.Helper()
	for _, m := range []T{0, 2.75, -2.75} {
		b, _ := NewCantileverEndCouple(T(8), m)
		c, _ := NewCantileverEndCouple(T(8), 2*m)
		rowScaling(t, b, c, false)
		r, err := b.Reactions()
		if err != nil || r != (Reactions[T]{MomentA: -m}) {
			t.Fatal(r, err)
		}
		for _, x := range []T{0, 0.5, 1.5, 3, 5.25, 7.5, 8} {
			a, err := b.At(x, 3, 0.5)
			if err != nil || a.Shear != 0 || a.Moment != -m {
				t.Fatal(a, err)
			}
		}
	}
}

func rowEquilibrium[T Float](t *testing.T, r replayReport, kind string) {
	t.Helper()
	for _, v := range r.values {
		c, y := v.ctor, v.y
		var load, arm float64
		switch kind {
		case "cantilever_end_couple":
			if y[0] != 0 || y[1] != 0 || y[2] != -c[1] || y[3] != 0 {
				t.Fatal(c, y)
			}
			continue
		case "cantilever_partial_uniform":
			load = c[3] * (c[2] - c[1])
			arm = (c[1] + c[2]) / 2
		case "cantilever_triangular":
			load = c[1] * c[0] / 2
			arm = c[0] / 3
		case "fixed_point":
			load = c[2]
			arm = c[1]
		case "fixed_uniform":
			load = c[1] * c[0]
			arm = c[0] / 2
		}
		tol := 16 * float64(epsilon[T]())
		force := y[0] + y[1] - load
		moment := y[2] + y[0]*c[0] - load*(c[0]-arm) - y[3]
		if math.Abs(force) > tol*(math.Abs(y[0])+math.Abs(y[1])+math.Abs(load)) || math.Abs(moment) > tol*(math.Abs(y[2])+math.Abs(y[0]*c[0])+math.Abs(load*(c[0]-arm))+math.Abs(y[3])) {
			t.Fatal("equilibrium", c, y)
		}
		if kind == "fixed_uniform" {
			fixedZero(t, y[0]-y[1], math.Abs(y[0])+math.Abs(y[1]))
			fixedZero(t, y[2]-y[3], math.Abs(y[2])+math.Abs(y[3]))
		}
		if kind == "cantilever_partial_uniform" || kind == "cantilever_triangular" {
			if y[1] != 0 || y[3] != 0 {
				t.Fatal(c, y)
			}
		}
	}
}

func rowReplay[T Float, B ClosedFormExtremes[T]](t *testing.T, name string, build func([]T) (B, error), counts [4][2]int) {
	t.Helper()
	r := replayBeam(t, name, build)
	replayCounts(t, r, counts)
	rowEquilibrium[T](t, r.reactions, name)
}

// Given several invalid inputs, when constructed or evaluated, then the first argument error wins.
func TestCantileverEndCoupleAndFixedPartialUniformValidationOrder(t *testing.T) {
	nan := math.NaN()
	_, e1 := NewCantileverEndCouple(0.0, nan)
	_, e2 := NewCantileverPartialUniform(8.0, 9, 0, nan)
	_, e3 := NewFixedPartialUniform(8.0, 2, 2, nan)
	_, e4 := NewFixedPoint(0.0, nan, nan)
	_, e5 := NewFixedUniform(0.0, nan)
	_, e6 := NewCantileverTriangular(0.0, nan)
	for j, err := range []error{e1, e2, e3, e4, e5, e6} {
		in, ok := err.(*InvalidInputError)
		if !ok || in.Name != []string{"length", "a1", "a2", "span", "span", "length"}[j] {
			t.Fatal(j, err)
		}
	}
	b, _ := NewCantileverEndCouple(8.0, 1)
	for j, args := range [][3]float64{{-1, 0, 0}, {0, 0, 0}, {0, 1, 0}} {
		_, err := b.At(args[0], args[1], args[2])
		in, ok := err.(*InvalidInputError)
		if !ok || in.Name != []string{"x", "e", "i"}[j] {
			t.Fatal(j, err)
		}
	}
}
