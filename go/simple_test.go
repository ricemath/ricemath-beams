package beams

import (
	"errors"
	"math"
	"testing"
)

func simplePointOf[T Float](c []T) (SimplePoint[T], error) { return NewSimplePoint(c[0], c[1], c[2]) }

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

func simpleNear(t *testing.T, a, b, tol float64) {
	t.Helper()
	if math.Abs(a-b) > tol {
		t.Fatalf("%g != %g (tol %g)", a, b, tol)
	}
}

// Given simple beams, when sampled, then equilibrium, derivatives, symmetry and linear superposition hold.
func TestSimplePointUniformProperties(t *testing.T) {
	p, _ := NewSimplePoint(8.0, 3, 7)
	u, _ := NewSimpleUniform(8.0, 2.5)
	mirror, _ := NewSimplePoint(8.0, 5, 7)
	p2, _ := NewSimplePoint(8.0, 3, 14)
	u2, _ := NewSimpleUniform(8.0, 5)
	for j, b := range []Beam[float64]{p, u} {
		r, err := b.Reactions()
		if err != nil {
			t.Fatal(err)
		}
		simpleNear(t, r.ForceA+r.ForceB, []float64{7, 20}[j], 1e-13)
		simpleNear(t, r.ForceB*8, []float64{21, 80}[j], 1e-13)
		for _, x := range []float64{0.5, 1, 2.5, 3.5, 4, 5.25, 7.5} {
			h := 8.0 / 1024
			a, err := b.At(x-h, 3, 0.5)
			a = must(t, a, err)
			z, err := b.At(x+h, 3, 0.5)
			z = must(t, z, err)
			m, err := b.At(x, 3, 0.5)
			m = must(t, m, err)
			scale := []float64{21, 80}[j]
			simpleNear(t, (z.Moment-a.Moment)/(2*h), m.Shear, 1e-10*scale)
			simpleNear(t, (z.Slope-a.Slope)/(2*h), m.Moment/1.5, 1e-5*scale/1.5)
			simpleNear(t, (z.Deflection-a.Deflection)/(2*h), m.Slope, 1e-5*scale*8/1.5)
			other := []Beam[float64]{mirror, u}[j]
			reflected, err := other.At(8-x, 3, 0.5)
			reflected = must(t, reflected, err)
			for k, v := range []float64{m.Shear, m.Moment, m.Slope, m.Deflection} {
				w := []float64{-reflected.Shear, reflected.Moment, -reflected.Slope, reflected.Deflection}[k]
				simpleNear(t, v, w, 1e-12)
			}
			doubled, err := []Beam[float64]{p2, u2}[j].At(x, 3, 0.5)
			doubled = must(t, doubled, err)
			if doubled != (Response[float64]{2 * m.Shear, 2 * m.Moment, 2 * m.Slope, 2 * m.Deflection}) {
				t.Fatal(m, doubled)
			}
		}
	}
}

// Given unit loads and closed forms, when evaluated, then reciprocity and largest-value properties hold.
func TestSimplePointUniformReciprocityAndExtremes(t *testing.T) {
	for _, ab := range [][2]float64{{1, 7.5}, {3, 4}, {0.25, 11.5}, {6, 2}, {5, 5}} {
		a, _ := NewSimplePoint(12.0, ab[0], 1)
		b, _ := NewSimplePoint(12.0, ab[1], 1)
		x, err := a.At(ab[1], 29000, 428)
		x = must(t, x, err)
		y, err := b.At(ab[0], 29000, 428)
		y = must(t, y, err)
		simpleNear(t, x.Deflection, y.Deflection, 64*0x1p-52*math.Abs(x.Deflection))
	}
	u, _ := NewSimpleUniform(10.0, 4)
	beams := make([]ClosedFormExtremes[float64], 1, 7)
	beams[0] = u
	for _, a := range []float64{0.0625, 1, 2.9, 5, 6.1, 9.99} {
		b, _ := NewSimplePoint(10.0, a, -3)
		beams = append(beams, b)
	}
	for _, b := range beams {
		ext, err := b.Extremes(2e5, 31)
		if err != nil {
			t.Fatal(err)
		}
		m, err := b.At(ext.Moment.X, 2e5, 31)
		m = must(t, m, err)
		d, err := b.At(ext.Deflection.X, 2e5, 31)
		d = must(t, d, err)
		simpleNear(t, m.Moment, ext.Moment.Value, 1e-13*math.Abs(ext.Moment.Value))
		simpleNear(t, d.Deflection, ext.Deflection.Value, 1e-13*math.Abs(ext.Deflection.Value))
		for j := 0; j <= 1000; j++ {
			r, err := b.At(b.Length()*float64(j)/1000, 2e5, 31)
			r = must(t, r, err)
			if math.Abs(r.Moment) > math.Abs(ext.Moment.Value)*(1+1e-13) || math.Abs(r.Deflection) > math.Abs(ext.Deflection.Value)*(1+1e-13) {
				t.Fatal(j, r, ext)
			}
		}
	}
}
