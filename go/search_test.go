package beams

import (
	"errors"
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
		{0, 0, []float64{-1}, "e"},
		{1, math.NaN(), []float64{-1}, "i"},
		{1, 1, []float64{math.NaN()}, "couples"},
		{1, 1, []float64{-0.5}, "couples"},
		{1, 1, []float64{10.5}, "couples"},
	} {
		_, err := SearchExtremes[float64](b, tc.e, tc.i, tc.couples)
		requireInput(t, err, tc.name)
	}
}

func searchReplay[T Float, B Beam[T]](t *testing.T, name string, makeBeam func([]T) (B, error), rows int) {
	t.Helper()
	r := replay[T](t, name, "extremes", func(c, a []T) ([]T, error) {
		b, err := makeBeam(c)
		if err != nil {
			return nil, err
		}
		x, err := SearchExtremes[T](b, a[0], a[1], nil)
		return []T{x.Moment.Value, x.Moment.X, x.Deflection.Value, x.Deflection.X}, err
	})
	if r.rows != rows || r.errors != 2 {
		t.Fatal(r)
	}
}

// Given simple-beam fixtures, when searched, then extrema meet oracle tolerances in both precisions.
func TestSearchExtremesReplay(t *testing.T) {
	searchReplay(t, "simple_point", simplePointOf[float64], 25)
	searchReplay(t, "simple_point", simplePointOf[float32], 25)
	searchReplay(t, "simple_uniform", simpleUniformOf[float64], 14)
	searchReplay(t, "simple_uniform", simpleUniformOf[float32], 14)
}

type searchTestBeam struct{ fail error }

func (searchTestBeam) Length() float64                        { return 4 }
func (searchTestBeam) Reactions() (Reactions[float64], error) { return Reactions[float64]{}, nil }
func (b searchTestBeam) At(x, _, _ float64) (Response[float64], error) {
	m := x
	if x >= 2.5 {
		m -= 2
	}
	return Response[float64]{Shear: 1, Moment: m}, b.fail
}

// Given a couple jump or a failing beam, when searched, then both sides count and At errors propagate.
func TestSearchExtremesCouplesAndErrors(t *testing.T) {
	with, err := SearchExtremes[float64](searchTestBeam{}, 1, 1, []float64{2.5})
	if err != nil || math.Abs(with.Moment.Value-2.5) > 1e-12 || with.Moment.X >= 2.5 {
		t.Fatal(with, err)
	}
	bare, err := SearchExtremes[float64](searchTestBeam{}, 1, 1, nil)
	if err != nil || bare.Moment.Value != 4.0*39/64 || bare.Moment.X != bare.Moment.Value || bare.Deflection.X != 0 {
		t.Fatal(bare, err)
	}
	fail := &NoValueError{Reason: "at failed"}
	_, err = SearchExtremes[float64](searchTestBeam{fail}, 1, 1, nil)
	if !errors.Is(err, fail) {
		t.Fatal(err)
	}
}

// Given mirrored point loads, when searched, then deflections agree at mirrored positions.
func TestSearchExtremesMirrorDeflection(t *testing.T) {
	for _, a := range []float64{1, 2.5, 4} {
		l, _ := NewSimplePoint(10.0, a, 3)
		r, _ := NewSimplePoint(10.0, 10-a, 3)
		x, err := SearchExtremes[float64](l, 1, 1, nil)
		if err != nil {
			t.Fatal(err)
		}
		y, err := SearchExtremes[float64](r, 1, 1, nil)
		if err != nil || math.Abs(x.Deflection.X+y.Deflection.X-10) > 1e-6 || math.Abs(x.Deflection.Value-y.Deflection.Value) > 1e-12*math.Abs(x.Deflection.Value) {
			t.Fatal(x, y, err)
		}
	}
}
