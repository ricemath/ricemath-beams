package beams

import (
	"math"
	"testing"
)

func equilibrium[T Float](t *testing.T, rep replayReport, point bool) {
	t.Helper()
	for _, v := range rep.values {
		c, y := v.ctor, v.y
		var force, moment float64
		if point {
			force, moment = c[2], -(c[2] * c[1])
		} else {
			f := c[1] * c[0]
			force, moment = f, -(f*c[0])/2
		}
		for i, want := range []float64{force, 0, moment, 0} {
			tol := 16 * toF64(epsilon[T]()) * (math.Abs(y[i]) + math.Abs(want))
			if math.Abs(y[i]-want) > tol {
				t.Fatalf("equilibrium %v %v", c, y)
			}
		}
	}
}

func replayCounts(t *testing.T, r *beamReports, want [4][2]int) {
	t.Helper()
	for i, rep := range []replayReport{r.new, r.reactions, r.at, r.extremes} {
		if rep.rows != want[i][0] || rep.errors != want[i][1] {
			t.Fatalf("counts %d: %d/%d, want %v", i, rep.rows, rep.errors, want[i])
		}
	}
}

func cantileverPointOf[T Float](c []T) (CantileverPoint[T], error) {
	return NewCantileverPoint(c[0], c[1], c[2])
}

func cantileverUniformOf[T Float](c []T) (CantileverUniform[T], error) {
	return NewCantileverUniform(c[0], c[1])
}

// Given the point fixtures, when replayed, then route O and equilibrium hold.
func TestCantileverPointF64(t *testing.T) {
	r := replayBeam(t, "cantilever_point", cantileverPointOf[float64])
	replayCounts(t, r, [4][2]int{{9, 9}, {23, 0}, {318, 9}, {25, 2}})
	equilibrium[float64](t, r.reactions, true)
}

func TestCantileverPointF32(t *testing.T) {
	r := replayBeam(t, "cantilever_point", cantileverPointOf[float32])
	replayCounts(t, r, [4][2]int{{9, 9}, {23, 0}, {303, 9}, {24, 2}})
	equilibrium[float32](t, r.reactions, true)
}

func TestCantileverUniformF64(t *testing.T) {
	r := replayBeam(t, "cantilever_uniform", cantileverUniformOf[float64])
	replayCounts(t, r, [4][2]int{{6, 6}, {12, 0}, {141, 9}, {14, 2}})
	equilibrium[float64](t, r.reactions, false)
}

func TestCantileverUniformF32(t *testing.T) {
	r := replayBeam(t, "cantilever_uniform", cantileverUniformOf[float32])
	replayCounts(t, r, [4][2]int{{6, 6}, {12, 0}, {140, 9}, {14, 2}})
	equilibrium[float32](t, r.reactions, false)
}

func mustBeams(t *testing.T, a, p, w float64) (point, uniform Beam[float64]) {
	t.Helper()
	pt, err := NewCantileverPoint(8, a, p)
	if err != nil {
		t.Fatal(err)
	}
	un, err := NewCantileverUniform(8, w)
	if err != nil {
		t.Fatal(err)
	}
	return pt, un
}

func must(t *testing.T, r Response[float64], err error) Response[float64] {
	t.Helper()
	if err != nil {
		t.Fatal(err)
	}
	return r
}

// Given a beam, when central differences of M are taken, then dM/dx equals V.
func TestBeamPDerivatives(t *testing.T) {
	pt, un := mustBeams(t, 3, 7, 2.5)
	h := 8.0 / 1024
	for n, b := range []Beam[float64]{pt, un} {
		scale := []float64{7, 20}[n]
		for _, x := range []float64{0.5, 1.5, 2.5, 4.5, 7.5} {
			lo, err := b.At(x-h, 3, 0.5)
			lo = must(t, lo, err)
			hi, err := b.At(x+h, 3, 0.5)
			hi = must(t, hi, err)
			mid, err := b.At(x, 3, 0.5)
			mid = must(t, mid, err)
			if math.Abs((hi.Moment-lo.Moment)/(2*h)-mid.Shear) > 1e-5*scale {
				t.Fatal("derivative", n, x)
			}
		}
	}
}

// Given doubled loads, when evaluated, then every field doubles exactly.
func TestBeamPLoadDoubling(t *testing.T) {
	p1, u1 := mustBeams(t, 3, 2.75, 0.375)
	p2, u2 := mustBeams(t, 3, 5.5, 0.75)
	for _, pair := range [][2]Beam[float64]{{p1, p2}, {u1, u2}} {
		r, err := pair[0].Reactions()
		if err != nil {
			t.Fatal(err)
		}
		s, err := pair[1].Reactions()
		if err != nil {
			t.Fatal(err)
		}
		if s != (Reactions[float64]{2 * r.ForceA, 2 * r.ForceB, 2 * r.MomentA, 2 * r.MomentB}) {
			t.Fatal(r, s)
		}
		for _, x := range []float64{0, 0.5, 2.5, 3, 4.5, 8} {
			a, err := pair[0].At(x, 3, 0.5)
			a = must(t, a, err)
			b, err := pair[1].At(x, 3, 0.5)
			b = must(t, b, err)
			if b != (Response[float64]{2 * a.Shear, 2 * a.Moment, 2 * a.Slope, 2 * a.Deflection}) {
				t.Fatal(x, a, b)
			}
		}
	}
}

// Given a cantilever, when its ends are evaluated, then fixed-end and free-end values vanish.
func TestBeamPBoundaries(t *testing.T) {
	tol := 64 * 0x1p-52
	for _, a := range []float64{0, 3, 8} {
		b, _ := mustBeams(t, a, 7, 1)
		fixed, err := b.At(0, 3, 0.5)
		fixed = must(t, fixed, err)
		tip, err := b.At(8, 3, 0.5)
		tip = must(t, tip, err)
		if math.Abs(fixed.Slope) > tol*math.Abs(tip.Slope) || math.Abs(fixed.Deflection) > tol*math.Abs(tip.Deflection) {
			t.Fatal("fixed end", a)
		}
		for _, x := range []float64{a, (a + 8) / 2, 8} {
			r, err := b.At(x, 3, 0.5)
			r = must(t, r, err)
			if math.Abs(r.Shear) > tol*7 || math.Abs(r.Moment) > tol*7*a {
				t.Fatal("free end", a, x, r)
			}
		}
	}
	_, u := mustBeams(t, 0, 0, 2.5)
	fixed, err := u.At(0, 3, 0.5)
	fixed = must(t, fixed, err)
	tip, err := u.At(8, 3, 0.5)
	tip = must(t, tip, err)
	if math.Abs(fixed.Slope) > tol*math.Abs(tip.Slope) || math.Abs(fixed.Deflection) > tol*math.Abs(tip.Deflection) {
		t.Fatal("uniform fixed end", fixed)
	}
	if math.Abs(tip.Shear) > tol*math.Abs(fixed.Shear) || math.Abs(tip.Moment) > tol*math.Abs(fixed.Moment) {
		t.Fatal("uniform tip", tip)
	}
}

// Given two unit forces, when deflections are swapped, then Maxwell-Betti reciprocity holds.
func TestBeamPMaxwellBetti(t *testing.T) {
	for _, ab := range [][2]float64{{0, 8}, {0.25, 7.5}, {3, 4}, {6, 2}, {5, 5}} {
		pa, err := NewCantileverPoint(8.0, ab[0], 1)
		if err != nil {
			t.Fatal(err)
		}
		pb, err := NewCantileverPoint(8.0, ab[1], 1)
		if err != nil {
			t.Fatal(err)
		}
		atB, err := pa.At(ab[1], 3, 0.5)
		atB = must(t, atB, err)
		atA, err := pb.At(ab[0], 3, 0.5)
		atA = must(t, atA, err)
		if math.Abs(atB.Deflection-atA.Deflection) > 64*0x1p-52*max(math.Abs(atB.Deflection), math.Abs(atA.Deflection)) {
			t.Fatal(ab, atB, atA)
		}
	}
}
