package beams

import (
	"errors"
	"math"
	"strings"
	"testing"
)

func TestUncertainCorrelationValidation(t *testing.T) {
	for _, matrix := range [][][]float64{
		{{1, .1}, {.2, 1}}, {{.9, 0}, {0, 1}}, {{1, 1.1}, {1.1, 1}}, {{1, math.NaN()}, {math.NaN(), 1}}, {{1}}, {{1, 0}, {0}},
	} {
		_, err := InfluenceReactionAPropagate([]float64{4, 1}, []float64{.1, .1}, matrix)
		var correlation *CorrelationError
		if !errors.As(err, &correlation) {
			t.Fatal(err)
		}
	}
	_, err := InfluenceMomentPropagate([]float64{4, 1, 2}, []float64{.01, .01, .01}, [][]float64{{1, -.9, -.9}, {-.9, 1, -.9}, {-.9, -.9, 1}})
	var correlation *CorrelationError
	if !errors.As(err, &correlation) {
		t.Fatal(err)
	}
	r, err := InfluenceReactionAPropagate([]float64{4, 1}, []float64{.4, .1}, [][]float64{{1, 1}, {1, 1}})
	if err != nil || r.StdDev != 0 {
		t.Fatal(r, err)
	}
}

func TestUncertainLimitsAndNominalErrors(t *testing.T) {
	for index, name := range []string{"span", "section", "load_x", "e", "i"} {
		u := make([]float64, 5)
		u[index] = 3
		r, err := InfluenceDeflectionPropagate([]float64{4, 1, 2, 2, 3}, u, nil)
		if err != nil || r.Warning == nil || !r.Warning.Contains(name) || !strings.Contains(r.String(), name) {
			t.Fatal(name, r, err)
		}
	}
	for _, v := range [][]float64{{4, -.1, 2, 2, 3}, {4, 1, 4.1, 2, 3}, {4, 1, 2, 0, 3}} {
		_, err := InfluenceDeflectionPropagate(v, []float64{.1, .1, .1, .1, .1}, nil)
		var invalid *InvalidInputError
		if !errors.As(err, &invalid) {
			t.Fatal(err)
		}
	}
	for _, index := range []int{1, 2} {
		v := []float64{4, 1, 2, 2, 3}
		v[index] = 3.99
		u := make([]float64, 5)
		u[index] = .01
		r, err := InfluenceDeflectionPropagate(v, u, nil)
		if err != nil || r.Warning == nil {
			t.Fatal(r, err)
		}
	}
	for _, bad := range []float64{-1, math.Inf(1), math.Inf(-1), math.NaN()} {
		_, err := NewMeasured(1.0, bad)
		var invalid *InvalidInputError
		if !errors.As(err, &invalid) || invalid.Name != "std_dev" {
			t.Fatal(err)
		}
	}
	_, err := NewMeasured(math.NaN(), 0.0)
	var invalid *InvalidInputError
	if !errors.As(err, &invalid) || invalid.Name != "value" {
		t.Fatal(err)
	}
	_, err = InfluenceReactionAPropagate([]float64{4}, []float64{0}, nil)
	var mismatch *LengthMismatchError
	if !errors.As(err, &mismatch) {
		t.Fatal(err)
	}
	_, err = InfluenceReactionAPropagate([]float64{4, 1}, []float64{0}, nil)
	if !errors.As(err, &mismatch) {
		t.Fatal(err)
	}
}

func TestUncertainSeamCorrelations(t *testing.T) {
	for _, a := range []float64{1.999, 2.001} {
		for _, u := range [][]float64{{0, 0, .01}, {.001, .002, .01}} {
			_, err := InfluenceShearPropagate([]float64{4, 2, a}, u, nil)
			var jump *JumpError
			if !errors.As(err, &jump) || jump.Input != "load_x - section" {
				t.Fatal(err)
			}
			r, err := InfluenceMomentPropagate([]float64{4, 2, a}, u, nil)
			if err != nil || r.Warning == nil || !r.Warning.Contains("load_x - section") {
				t.Fatal(r, err)
			}
			variance := 0.0
			for k, g := range r.Gradient {
				variance += float64((g * u[k]) * (g * u[k]))
			}
			if math.Abs(r.StdDev-math.Sqrt(variance)) > 1e-15 {
				t.Fatal(r)
			}
		}
	}
	linked := [][]float64{{1, 0, 0}, {0, 1, 1}, {0, 1, 1}}
	r, err := InfluenceShearPropagate([]float64{4, 2, 2.001}, []float64{0, .01, .01}, linked)
	if err != nil || r.Warning != nil {
		t.Fatal(r, err)
	}
	linked = [][]float64{{1, .7, .2}, {.7, 1, .6}, {.2, .6, 1}}
	for _, a := range []float64{1.999, 2.001} {
		u := []float64{.004, .01, .02}
		r, err := InfluenceMomentPropagate([]float64{4, 2, a}, u, linked)
		if err != nil || r.Warning == nil {
			t.Fatal(r, err)
		}
		variance := 0.0
		for k, g := range r.Gradient {
			for j, h := range r.Gradient {
				variance += float64(g * h * u[k] * u[j] * linked[k][j])
			}
		}
		if math.Abs(r.StdDev-math.Sqrt(variance)) > 1e-15 {
			t.Fatal(r)
		}
	}
}

func TestUncertainPointSeams(t *testing.T) {
	for _, at := range []func([]float64, []float64, [][]float64) (UncertainResponse[float64], error){SimplePointAtPropagate[float64], CantileverPointAtPropagate[float64]} {
		r, err := at([]float64{4, 2, 8, 2.001, 2, 3}, []float64{0, .01, 0, 0, 0, 0}, nil)
		var jump *JumpError
		if err != nil || !errors.As(r.Shear.Err, &jump) || !math.IsNaN(r.Shear.Value) || r.Moment.Warning == nil || r.Slope.Err != nil || r.Deflection.Err != nil {
			t.Fatal(r, err)
		}
	}
	r, err := SimplePointExtremesPropagate([]float64{4, 2, 8, 2, 3}, []float64{0, .01, 0, 0, 0}, nil)
	if err != nil || r.Deflection.Value.Warning == nil || !r.Deflection.X.Warning.Contains("span - 2 a") {
		t.Fatal(r, err)
	}
	// A zero load has no jump, and still reports the nearby corner.
	zero, err := SimplePointAtPropagate([]float64{4, 2, 0, 2, 2, 3}, []float64{0, .01, 0, 0, 0, 0}, nil)
	if err != nil || zero.Shear.Err != nil || zero.Shear.Warning == nil {
		t.Fatal(zero, err)
	}
}

func TestUncertainNonFinite(t *testing.T) {
	_, err := InfluenceReactionAPropagate([]float64{4, 1}, []float64{0, math.MaxFloat64}, nil)
	// A derivative smaller than one remains representable at a large uncertainty.
	if err != nil {
		t.Fatal(err)
	}
	_, err = InfluenceReactionBPropagate([]float64{1e-308, 0}, []float64{0, 10}, nil)
	var overflow *NonFiniteUncertaintyError
	if !errors.As(err, &overflow) {
		t.Fatal(err)
	}
	_, err = InfluenceReactionBPropagate([]float32{1e-38, 0}, []float32{0, 10}, nil)
	if !errors.As(err, &overflow) {
		t.Fatal(err)
	}
}

func compareUncertainNominal[T Float](t *testing.T, plain []T, uncertain []Uncertain[T]) {
	t.Helper()
	for k, p := range plain {
		u := uncertain[k]
		if math.Float64bits(float64(p)) != math.Float64bits(float64(u.Value)) || u.StdDev != 0 || u.Warning != nil || u.Err != nil {
			t.Fatal(p, u)
		}
	}
}

func TestUncertainCornerStepAndCompleteGradient(t *testing.T) {
	c, err := newUncertaintyContext([]float64{1, 1}, []float64{.1, .2}, [][]float64{{1, .8}, {.8, 1}})
	if err != nil {
		t.Fatal(err)
	}
	a, b := c.jets[0], c.jets[1].neg()
	r, err := seamUncertain(c, 1.0, a, b, .001, "branch")
	if err != nil || r.Err != nil || r.Gradient[0] != 0 || r.Gradient[1] != -1.005 || math.Abs(r.StdDev-.201) > 1e-15 {
		t.Fatal(r, err)
	}
	variance := float64(r.Gradient[1]*.2) * float64(r.Gradient[1]*.2)
	if math.Abs(r.StdDev-math.Sqrt(variance)) > 1e-15 {
		t.Fatal(r)
	}
}

func TestUncertainInfluenceExactBits(t *testing.T) {
	influenceExactBits[float32](t)
	influenceExactBits[float64](t)
}

func influenceExactBits[T Float](t *testing.T) {
	t.Helper()
	for _, a := range []T{0, .1, 2, 3.9, 4} {
		p, err := InfluenceReactionA(T(4), a)
		if err != nil {
			t.Fatal(err)
		}
		r, err := InfluenceReactionAU(Exact(T(4)), Exact(a))
		if err != nil {
			t.Fatal(err)
		}
		compareUncertainNominal(t, []T{p}, []Uncertain[T]{r})
		p, err = InfluenceReactionB(T(4), a)
		if err != nil {
			t.Fatal(err)
		}
		r, err = InfluenceReactionBU(Exact(T(4)), Exact(a))
		if err != nil {
			t.Fatal(err)
		}
		compareUncertainNominal(t, []T{p}, []Uncertain[T]{r})
		for _, x := range []T{0, 1, 2, 3, 4} {
			plain := []func(T, T, T) (T, error){InfluenceShear[T], InfluenceMoment[T]}
			uncertain := []func(Measured[T], Measured[T], Measured[T]) (Uncertain[T], error){InfluenceShearU[T], InfluenceMomentU[T]}
			for k, f := range plain {
				p, err := f(4, x, a)
				if err != nil {
					t.Fatal(err)
				}
				r, err := uncertain[k](Exact(T(4)), Exact(x), Exact(a))
				if err != nil {
					t.Fatal(err)
				}
				compareUncertainNominal(t, []T{p}, []Uncertain[T]{r})
			}
			plainFlex := []func(T, T, T, T, T) (T, error){InfluenceDeflection[T], InfluenceSlope[T]}
			uncertainFlex := []func(Measured[T], Measured[T], Measured[T], Measured[T], Measured[T]) (Uncertain[T], error){InfluenceDeflectionU[T], InfluenceSlopeU[T]}
			for k, f := range plainFlex {
				p, err := f(4, x, a, 2, 3)
				if err != nil {
					t.Fatal(err)
				}
				r, err := uncertainFlex[k](Exact(T(4)), Exact(x), Exact(a), Exact(T(2)), Exact(T(3)))
				if err != nil {
					t.Fatal(err)
				}
				compareUncertainNominal(t, []T{p}, []Uncertain[T]{r})
			}
		}
	}
}

func TestUncertainEndMomentsGradient(t *testing.T) {
	b, err := NewSimpleEndMomentsU(Measured[float64]{8, .1}, Measured[float64]{-4, .2}, Exact(12.0))
	if err != nil {
		t.Fatal(err)
	}
	r, err := b.ReactionsU()
	if err != nil {
		t.Fatal(err)
	}
	expected := math.Sqrt(float64((.2/8)*(.2/8)) + float64((.1*.25)*(.1*.25)))
	if math.Abs(r.ForceA.StdDev-expected) > 1e-12 || r.ForceA.Gradient[0] != -.25 || r.ForceA.Gradient[1] != -.125 {
		t.Fatal(r)
	}
	at, err := b.AtU(Exact(2.0), Exact(2.0), Exact(3.0))
	if err != nil || at.Deflection.Err != nil || at.Moment.Err != nil {
		t.Fatal(at, err)
	}
}
