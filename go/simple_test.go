package beams

import (
	"errors"
	"math"
	"testing"
)

func simplePointOf[T Float](c []T) (SimplePoint[T], error)     { return NewSimplePoint(c[0], c[1], c[2]) }
func simpleUniformOf[T Float](c []T) (SimpleUniform[T], error) { return NewSimpleUniform(c[0], c[1]) }

// Given generated fixtures, when simple beams are replayed, then values and errors match in both precisions.
func TestSimplePointReplay(t *testing.T) {
	replayCounts(t, replayBeam(t, "simple_point", simplePointOf[float64]), [4][2]int{{9, 9}, {23, 0}, {318, 9}, {25, 2}})
	replayCounts(t, replayBeam(t, "simple_point", simplePointOf[float32]), [4][2]int{{9, 9}, {23, 0}, {313, 9}, {25, 2}})
}
func TestSimpleUniformReplay(t *testing.T) {
	replayCounts(t, replayBeam(t, "simple_uniform", simpleUniformOf[float64]), [4][2]int{{6, 6}, {12, 0}, {141, 9}, {14, 2}})
	replayCounts(t, replayBeam(t, "simple_uniform", simpleUniformOf[float32]), [4][2]int{{6, 6}, {12, 0}, {140, 9}, {14, 2}})
}

func requireInput(t *testing.T, err error, name string) {
	t.Helper()
	var input *InvalidInputError
	if !errors.As(err, &input) || input.Name != name {
		t.Fatalf("want InvalidInput %s, got %v", name, err)
	}
}

// Given point and uniform loads, when evaluated at supports and load points, then seed values and errors match Rust.
func TestSimplePointUniformValuesAndErrors(t *testing.T) {
	b, _ := NewSimplePoint(4.0, 1, 8)
	r, err := b.Reactions()
	if err != nil || r != (Reactions[float64]{6, 2, 0, 0}) || b.Length() != 4 {
		t.Fatal(r, err)
	}
	for _, tc := range [][3]float64{{1, -2, 6}, {0.5, 6, 3}} {
		v, err := b.At(tc[0], 1, 1)
		if err != nil || v.Shear != tc[1] || v.Moment != tc[2] {
			t.Fatal(v, err)
		}
	}
	_, err = NewSimplePoint(0.0, 0, 1)
	requireInput(t, err, "span")
	_, err = NewSimplePoint(float32(4), 4.5, 1)
	requireInput(t, err, "a")
	_, err = NewSimplePoint(4.0, 1, math.NaN())
	requireInput(t, err, "p")
	_, err = b.At(4.5, 1, 1)
	requireInput(t, err, "x")
	_, err = b.Extremes(1, 0)
	requireInput(t, err, "i")
	big, _ := NewSimplePoint(float32(1e20), 5e19, 1e30)
	_, err = big.At(5e19, 1e-30, 1e-30)
	var no *NoValueError
	if !errors.As(err, &no) {
		t.Fatal(err)
	}
	u, _ := NewSimpleUniform(4.0, 2)
	ur, err := u.Reactions()
	if err != nil || ur.ForceA != 4 || ur.ForceB != 4 || u.Length() != 4 {
		t.Fatal(ur, err)
	}
	mid, err := u.At(2, 1, 1)
	if err != nil || mid.Shear != 0 || mid.Moment != 4 || mid.Slope != 0 {
		t.Fatal(mid, err)
	}
	_, err = NewSimpleUniform(-1.0, 1)
	requireInput(t, err, "span")
	_, err = NewSimpleUniform(1.0, math.Inf(1))
	requireInput(t, err, "w")
	_, err = u.At(1, math.NaN(), 1)
	requireInput(t, err, "e")
}
